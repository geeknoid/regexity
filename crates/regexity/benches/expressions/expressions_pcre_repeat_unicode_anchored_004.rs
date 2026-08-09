//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_004";
regexity::regex!(Native0, "^(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^(\\S+) - (\\S+)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^(\\S+) - (\\S+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^([^=]+)=(.+)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^([^=]+)=(.+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^(.+)@([^@]+)$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(.+)@([^@]+)$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\A([^@]+)@(.+)\\z", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\A([^@]+)@(.+)\\z", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(.+)-(\\d+)$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(.+)-(\\d+)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(\\d+)\\.(.+)$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(\\d+)\\.(.+)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^(\\S+)\\t(\\S+)$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(\\S+)\\t(\\S+)$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\A(\\w+)=(\\S+)\\z", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\A(\\w+)=(\\S+)\\z", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^([\\d\\.:\\-\\s]+),([\\d\\.:\\-\\s]+)$",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^([\\d\\.:\\-\\s]+),([\\d\\.:\\-\\s]+)$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^(.+):(\\d+)$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^(.+):(\\d+)$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(\\S+) ftp server \\[(\\d+)\\] (\\d+\\.\\d+\\.\\d+\\.\\d+) ",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(\\S+) ftp server \\[(\\d+)\\] (\\d+\\.\\d+\\.\\d+\\.\\d+) ",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^(\\S+)\\/(\\d+)-(\\d+)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(\\S+)\\/(\\d+)-(\\d+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^([\\w-]+)/([\\w-]+)/([\\w+-.@]+)$",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^([\\w-]+)/([\\w-]+)/([\\w+-.@]+)$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(\\S+)-([^-\\s]+):(\\S+)$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(\\S+)-([^-\\s]+):(\\S+)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^(\\S+)-Changed-(\\S+):(.*)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(\\S+)-Changed-(\\S+):(.*)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(\\w+):(\\w+):(.*)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(\\w+):(\\w+):(.*)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^([^(]+)\\((.*?)\\)/?(.*?)$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^([^(]+)\\((.*?)\\)/?(.*?)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\A([^:/?#]+)://([^/?#]*)([^#]*)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\A([^:/?#]+)://([^/?#]*)([^#]*)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^([^=]+)=(.*)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^([^=]+)=(.*)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^([^:]+): (.*)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^([^:]+): (.*)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^([^<]+) <([^>]*)>", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^([^<]+) <([^>]*)>", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^([\\w-]+)\\((.*)\\)$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^([\\w-]+)\\((.*)\\)$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(.+)\\\\Command\\\\", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(.+)\\\\Command\\\\", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(.+)_field$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(.+)_field$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^([\\w\\\\]+)\\[\\]$", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^([\\w\\\\]+)\\[\\]$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^([\\w-]+)/(homebrew-)?([\\w-]+)$",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^([\\w-]+)/(homebrew-)?([\\w-]+)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(.+):(?:[ ]?)(\\w+)$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(.+):(?:[ ]?)(\\w+)$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^(.+):(?:[ ]?)\\w+$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(.+):(?:[ ]?)\\w+$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\A(?<indicators>>+)\\s?(?<text>.*)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\A(?<indicators>>+)\\s?(?<text>.*)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^([[:xdigit:]]{40})\\s\\d+\\s\\d+",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^([[:xdigit:]]{40})\\s\\d+\\s\\d+", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^([0-9a-f]{40}) commit (\\d+)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^([0-9a-f]{40}) commit (\\d+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9968usize,
        id: "814634d4772d818b",
        pattern: "^(\\d+)\\.(\\d+)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Plugin/Dependency.php",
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
        index: 9918usize,
        id: "968383b0a547dfc8",
        pattern: "^(\\S+) - (\\S+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/provider/package/opkg.rb",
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
        index: 9797usize,
        id: "eb03e9609a81e7bd",
        pattern: "^([^=]+)=(.+)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/contrib/credential/netrc/git-credential-netrc.perl",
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
        index: 8917usize,
        id: "055623467333ab8f",
        pattern: "^(.+)@([^@]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/EmailAddress.php",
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
        index: 7036usize,
        id: "2648a15e81a40e54",
        pattern: "\\A([^@]+)@(.+)\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Email.php",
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
        index: 8909usize,
        id: "3ef3f091d5ae6df6",
        pattern: "^(.+)-(\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/widgets.php",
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
        index: 9967usize,
        id: "63811d5dadeee819",
        pattern: "^(\\d+)\\.(.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Page/PageOrdering.php",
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
        index: 9929usize,
        id: "8bdf4298d8fec33d",
        pattern: "^(\\S+)\\t(\\S+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/provider/package/dpkg.rb",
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
        index: 7041usize,
        id: "928ce1ad840e60dd",
        pattern: "\\A(\\w+)=(\\S+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/col_tag.rb",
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
        index: 9725usize,
        id: "a1b4dc2899b501dd",
        pattern: "^([\\d\\.:\\-\\s]+),([\\d\\.:\\-\\s]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/webservice/SQLUtils.php",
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
        index: 8915usize,
        id: "dc3814a7b4de3c1f",
        pattern: "^(.+):(\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/src/TextUI/Output/TestDox/ResultPrinter.php",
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
        index: 9919usize,
        id: "0034937e8954fb30",
        pattern: "^(\\S+) ftp server \\[(\\d+)\\] (\\d+\\.\\d+\\.\\d+\\.\\d+) ",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_proftpd.c",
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
        index: 9924usize,
        id: "69c33a9cd6cfc130",
        pattern: "^(\\S+)\\/(\\d+)-(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/mase.pm",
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
        index: 9737usize,
        id: "34aea0bf9bce6cd0",
        pattern: "^([\\w-]+)/([\\w-]+)/([\\w+-.@]+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/dsl.rb",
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
        index: 9921usize,
        id: "c61ffe1ea4cedbcc",
        pattern: "^(\\S+)-([^-\\s]+):(\\S+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/provider/package/portupgrade.rb",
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
        index: 9922usize,
        id: "d309e13ba5ee69ac",
        pattern: "^(\\S+)-Changed-(\\S+):(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Migrate/Gnats.pm",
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
        index: 10076usize,
        id: "e25f172d0b2dd316",
        pattern: "^(\\w+):(\\w+):(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/beyondgrep/ack3/blob/48528db42f9b73f61b829842c4d6d0cb8fc54ced/lib/App/Ack/ConfigLoader.pm",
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
        index: 9767usize,
        id: "6c51f80db676580e",
        pattern: "^([^(]+)\\((.*?)\\)/?(.*?)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_db.php",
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
        index: 7034usize,
        id: "4a816c3a3d20fde1",
        pattern: "\\A([^:/?#]+)://([^/?#]*)([^#]*)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/HTTP/Tiny.pm",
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
        index: 9796usize,
        id: "eb077d609a851910",
        pattern: "^([^=]+)=(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Getopt/Long.pm",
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
        index: 9786usize,
        id: "ffe00b938ebb179e",
        pattern: "^([^:]+): (.*)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/WebService/Server/XMLRPC.pm",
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
        index: 9794usize,
        id: "55a54cac5282e5d4",
        pattern: "^([^<]+) <([^>]*)>",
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
        index: 9739usize,
        id: "8fb4fe08484e8e31",
        pattern: "^([\\w-]+)\\((.*)\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/IdentifierQuoter.php",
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
        index: 8921usize,
        id: "bef82a7993a2eb84",
        pattern: "^(.+)\\\\Command\\\\",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Console/Command/HelpCommand.php",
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
        index: 8924usize,
        id: "769c473bfb3fb6e8",
        pattern: "^(.+)_field$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_ldap.php",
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
        index: 9751usize,
        id: "fb93ef293cd5bdc6",
        pattern: "^([\\w\\\\]+)\\[\\]$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Console/Input/File/InputFileType.php",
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
        index: 9738usize,
        id: "ec796eaa586a4d20",
        pattern: "^([\\w-]+)/(homebrew-)?([\\w-]+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/dsl.rb",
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
        index: 8912usize,
        id: "2ebaf20542936c71",
        pattern: "^(.+):(?:[ ]?)(\\w+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Config/FormDisplay.php",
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
        index: 8913usize,
        id: "11f4d409281b2d8c",
        pattern: "^(.+):(?:[ ]?)\\w+$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Config/Validator.php",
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
        index: 7016usize,
        id: "b8049d9d90019a2c",
        pattern: "\\A(?<indicators>>+)\\s?(?<text>.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/plain_text_to_markdown.rb",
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
        index: 9717usize,
        id: "b02dbda566df8b13",
        pattern: "^([[:xdigit:]]{40})\\s\\d+\\s\\d+",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN/Log.pm",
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
        index: 9686usize,
        id: "5b53f1c94a9c15d5",
        pattern: "^([0-9a-f]{40}) commit (\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/contrib/contacts/git-contacts",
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
    fn setup_native_814634d4772d818b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_814634D4772D818B, GROUP_NAME, "count_pcre_d_d_814634d4772d818b")]
    #[bench::empty(args = (0usize), setup = setup_native_814634d4772d818b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_814634d4772d818b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_814634d4772d818b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_814634d4772d818b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_814634d4772d818b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_814634d4772d818b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_814634d4772d818b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_814634d4772d818b)]
    #[bench::space_run(args = (8usize), setup = setup_native_814634d4772d818b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_814634d4772d818b)]
    #[bench::alternating(args = (10usize), setup = setup_native_814634d4772d818b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_814634d4772d818b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_814634d4772d818b)]
    fn native_814634d4772d818b(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_814634d4772d818b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_814634d4772d818b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_814634D4772D818B, GROUP_NAME, "count_rust_d_d_814634d4772d818b")]
    #[bench::empty(args = (0usize), setup = setup_rust_814634d4772d818b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_814634d4772d818b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_814634d4772d818b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_814634d4772d818b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_814634d4772d818b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_814634d4772d818b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_814634d4772d818b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_814634d4772d818b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_814634d4772d818b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_814634d4772d818b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_814634d4772d818b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_814634d4772d818b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_814634d4772d818b)]
    fn rust_814634d4772d818b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_814634d4772d818b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_814634d4772d818b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_814634D4772D818B,
        GROUP_NAME,
        "count_rust_d_d_814634d4772d818b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_814634d4772d818b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_814634d4772d818b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_814634d4772d818b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_814634d4772d818b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_814634d4772d818b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_814634d4772d818b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_814634d4772d818b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_814634d4772d818b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_814634d4772d818b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_814634d4772d818b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_814634d4772d818b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_814634d4772d818b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_814634d4772d818b)]
    fn reference_814634d4772d818b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_814634d4772d818b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_968383b0a547dfc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_968383B0A547DFC8, GROUP_NAME, "count_pcre_s_s_968383b0a547dfc8")]
    #[bench::empty(args = (0usize), setup = setup_native_968383b0a547dfc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_968383b0a547dfc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_968383b0a547dfc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_968383b0a547dfc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_968383b0a547dfc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_968383b0a547dfc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_968383b0a547dfc8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_968383b0a547dfc8)]
    #[bench::space_run(args = (8usize), setup = setup_native_968383b0a547dfc8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_968383b0a547dfc8)]
    #[bench::alternating(args = (10usize), setup = setup_native_968383b0a547dfc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_968383b0a547dfc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_968383b0a547dfc8)]
    fn native_968383b0a547dfc8(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_968383b0a547dfc8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_968383b0a547dfc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_968383B0A547DFC8, GROUP_NAME, "count_rust_s_s_968383b0a547dfc8")]
    #[bench::empty(args = (0usize), setup = setup_rust_968383b0a547dfc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_968383b0a547dfc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_968383b0a547dfc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_968383b0a547dfc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_968383b0a547dfc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_968383b0a547dfc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_968383b0a547dfc8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_968383b0a547dfc8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_968383b0a547dfc8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_968383b0a547dfc8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_968383b0a547dfc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_968383b0a547dfc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_968383b0a547dfc8)]
    fn rust_968383b0a547dfc8(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_968383b0a547dfc8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_968383b0a547dfc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_968383B0A547DFC8,
        GROUP_NAME,
        "count_rust_s_s_968383b0a547dfc8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_968383b0a547dfc8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_968383b0a547dfc8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_968383b0a547dfc8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_968383b0a547dfc8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_968383b0a547dfc8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_968383b0a547dfc8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_968383b0a547dfc8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_968383b0a547dfc8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_968383b0a547dfc8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_968383b0a547dfc8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_968383b0a547dfc8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_968383b0a547dfc8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_968383b0a547dfc8)]
    fn reference_968383b0a547dfc8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_968383b0a547dfc8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb03e9609a81e7bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB03E9609A81E7BD,
        GROUP_NAME,
        "count_pcre_pattern_eb03e9609a81e7bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb03e9609a81e7bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb03e9609a81e7bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb03e9609a81e7bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb03e9609a81e7bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb03e9609a81e7bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb03e9609a81e7bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb03e9609a81e7bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb03e9609a81e7bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb03e9609a81e7bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb03e9609a81e7bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb03e9609a81e7bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb03e9609a81e7bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb03e9609a81e7bd)]
    fn native_eb03e9609a81e7bd(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb03e9609a81e7bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb03e9609a81e7bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB03E9609A81E7BD,
        GROUP_NAME,
        "count_rust_pattern_eb03e9609a81e7bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb03e9609a81e7bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb03e9609a81e7bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb03e9609a81e7bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb03e9609a81e7bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb03e9609a81e7bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb03e9609a81e7bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb03e9609a81e7bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb03e9609a81e7bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb03e9609a81e7bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb03e9609a81e7bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb03e9609a81e7bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb03e9609a81e7bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb03e9609a81e7bd)]
    fn rust_eb03e9609a81e7bd(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb03e9609a81e7bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb03e9609a81e7bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB03E9609A81E7BD,
        GROUP_NAME,
        "count_rust_pattern_eb03e9609a81e7bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb03e9609a81e7bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb03e9609a81e7bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb03e9609a81e7bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb03e9609a81e7bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb03e9609a81e7bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb03e9609a81e7bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb03e9609a81e7bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb03e9609a81e7bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb03e9609a81e7bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb03e9609a81e7bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb03e9609a81e7bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb03e9609a81e7bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb03e9609a81e7bd)]
    fn reference_eb03e9609a81e7bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb03e9609a81e7bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_055623467333ab8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_055623467333AB8F,
        GROUP_NAME,
        "count_pcre_pattern_055623467333ab8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_055623467333ab8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_055623467333ab8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_055623467333ab8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_055623467333ab8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_055623467333ab8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_055623467333ab8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_055623467333ab8f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_055623467333ab8f)]
    #[bench::space_run(args = (8usize), setup = setup_native_055623467333ab8f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_055623467333ab8f)]
    #[bench::alternating(args = (10usize), setup = setup_native_055623467333ab8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_055623467333ab8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_055623467333ab8f)]
    fn native_055623467333ab8f(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_055623467333ab8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_055623467333ab8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_055623467333AB8F,
        GROUP_NAME,
        "count_rust_pattern_055623467333ab8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_055623467333ab8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_055623467333ab8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_055623467333ab8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_055623467333ab8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_055623467333ab8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_055623467333ab8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_055623467333ab8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_055623467333ab8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_055623467333ab8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_055623467333ab8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_055623467333ab8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_055623467333ab8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_055623467333ab8f)]
    fn rust_055623467333ab8f(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_055623467333ab8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_055623467333ab8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_055623467333AB8F,
        GROUP_NAME,
        "count_rust_pattern_055623467333ab8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_055623467333ab8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_055623467333ab8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_055623467333ab8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_055623467333ab8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_055623467333ab8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_055623467333ab8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_055623467333ab8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_055623467333ab8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_055623467333ab8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_055623467333ab8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_055623467333ab8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_055623467333ab8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_055623467333ab8f)]
    fn reference_055623467333ab8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_055623467333ab8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2648a15e81a40e54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2648A15E81A40E54, GROUP_NAME, "count_rust_a_z_2648a15e81a40e54")]
    #[bench::empty(args = (0usize), setup = setup_rust_2648a15e81a40e54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2648a15e81a40e54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2648a15e81a40e54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2648a15e81a40e54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2648a15e81a40e54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2648a15e81a40e54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2648a15e81a40e54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2648a15e81a40e54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2648a15e81a40e54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2648a15e81a40e54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2648a15e81a40e54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2648a15e81a40e54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2648a15e81a40e54)]
    fn rust_2648a15e81a40e54(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2648a15e81a40e54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2648a15e81a40e54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2648A15E81A40E54,
        GROUP_NAME,
        "count_rust_a_z_2648a15e81a40e54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2648a15e81a40e54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2648a15e81a40e54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2648a15e81a40e54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2648a15e81a40e54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2648a15e81a40e54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2648a15e81a40e54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2648a15e81a40e54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2648a15e81a40e54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2648a15e81a40e54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2648a15e81a40e54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2648a15e81a40e54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2648a15e81a40e54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2648a15e81a40e54)]
    fn reference_2648a15e81a40e54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2648a15e81a40e54"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ef3f091d5ae6df6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3EF3F091D5AE6DF6, GROUP_NAME, "count_pcre_d_3ef3f091d5ae6df6")]
    #[bench::empty(args = (0usize), setup = setup_native_3ef3f091d5ae6df6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ef3f091d5ae6df6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ef3f091d5ae6df6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ef3f091d5ae6df6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ef3f091d5ae6df6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ef3f091d5ae6df6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ef3f091d5ae6df6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ef3f091d5ae6df6)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ef3f091d5ae6df6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ef3f091d5ae6df6)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ef3f091d5ae6df6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ef3f091d5ae6df6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ef3f091d5ae6df6)]
    fn native_3ef3f091d5ae6df6(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ef3f091d5ae6df6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ef3f091d5ae6df6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3EF3F091D5AE6DF6, GROUP_NAME, "count_rust_d_3ef3f091d5ae6df6")]
    #[bench::empty(args = (0usize), setup = setup_rust_3ef3f091d5ae6df6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ef3f091d5ae6df6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ef3f091d5ae6df6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ef3f091d5ae6df6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ef3f091d5ae6df6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ef3f091d5ae6df6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ef3f091d5ae6df6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ef3f091d5ae6df6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ef3f091d5ae6df6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ef3f091d5ae6df6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ef3f091d5ae6df6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ef3f091d5ae6df6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ef3f091d5ae6df6)]
    fn rust_3ef3f091d5ae6df6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ef3f091d5ae6df6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ef3f091d5ae6df6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3EF3F091D5AE6DF6,
        GROUP_NAME,
        "count_rust_d_3ef3f091d5ae6df6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ef3f091d5ae6df6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ef3f091d5ae6df6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ef3f091d5ae6df6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ef3f091d5ae6df6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ef3f091d5ae6df6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ef3f091d5ae6df6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ef3f091d5ae6df6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ef3f091d5ae6df6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ef3f091d5ae6df6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ef3f091d5ae6df6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ef3f091d5ae6df6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ef3f091d5ae6df6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ef3f091d5ae6df6)]
    fn reference_3ef3f091d5ae6df6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ef3f091d5ae6df6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63811d5dadeee819(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_63811D5DADEEE819, GROUP_NAME, "count_pcre_d_63811d5dadeee819")]
    #[bench::empty(args = (0usize), setup = setup_native_63811d5dadeee819)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63811d5dadeee819)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63811d5dadeee819)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63811d5dadeee819)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63811d5dadeee819)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63811d5dadeee819)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63811d5dadeee819)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63811d5dadeee819)]
    #[bench::space_run(args = (8usize), setup = setup_native_63811d5dadeee819)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63811d5dadeee819)]
    #[bench::alternating(args = (10usize), setup = setup_native_63811d5dadeee819)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63811d5dadeee819)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63811d5dadeee819)]
    fn native_63811d5dadeee819(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63811d5dadeee819"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63811d5dadeee819(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_63811D5DADEEE819, GROUP_NAME, "count_rust_d_63811d5dadeee819")]
    #[bench::empty(args = (0usize), setup = setup_rust_63811d5dadeee819)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63811d5dadeee819)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63811d5dadeee819)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63811d5dadeee819)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63811d5dadeee819)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63811d5dadeee819)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63811d5dadeee819)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63811d5dadeee819)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63811d5dadeee819)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63811d5dadeee819)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63811d5dadeee819)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63811d5dadeee819)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63811d5dadeee819)]
    fn rust_63811d5dadeee819(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63811d5dadeee819"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63811d5dadeee819(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63811D5DADEEE819,
        GROUP_NAME,
        "count_rust_d_63811d5dadeee819"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63811d5dadeee819)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63811d5dadeee819)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63811d5dadeee819)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63811d5dadeee819)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63811d5dadeee819)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63811d5dadeee819)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63811d5dadeee819)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63811d5dadeee819)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63811d5dadeee819)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63811d5dadeee819)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63811d5dadeee819)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63811d5dadeee819)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63811d5dadeee819)]
    fn reference_63811d5dadeee819(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63811d5dadeee819"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8bdf4298d8fec33d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8BDF4298D8FEC33D,
        GROUP_NAME,
        "count_pcre_s_t_s_8bdf4298d8fec33d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8bdf4298d8fec33d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8bdf4298d8fec33d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8bdf4298d8fec33d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8bdf4298d8fec33d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8bdf4298d8fec33d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8bdf4298d8fec33d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8bdf4298d8fec33d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8bdf4298d8fec33d)]
    #[bench::space_run(args = (8usize), setup = setup_native_8bdf4298d8fec33d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8bdf4298d8fec33d)]
    #[bench::alternating(args = (10usize), setup = setup_native_8bdf4298d8fec33d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8bdf4298d8fec33d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8bdf4298d8fec33d)]
    fn native_8bdf4298d8fec33d(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8bdf4298d8fec33d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8bdf4298d8fec33d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8BDF4298D8FEC33D, GROUP_NAME, "count_rust_s_t_s_8bdf4298d8fec33d")]
    #[bench::empty(args = (0usize), setup = setup_rust_8bdf4298d8fec33d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8bdf4298d8fec33d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8bdf4298d8fec33d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8bdf4298d8fec33d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8bdf4298d8fec33d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8bdf4298d8fec33d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8bdf4298d8fec33d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8bdf4298d8fec33d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8bdf4298d8fec33d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8bdf4298d8fec33d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8bdf4298d8fec33d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8bdf4298d8fec33d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8bdf4298d8fec33d)]
    fn rust_8bdf4298d8fec33d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8bdf4298d8fec33d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8bdf4298d8fec33d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BDF4298D8FEC33D,
        GROUP_NAME,
        "count_rust_s_t_s_8bdf4298d8fec33d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8bdf4298d8fec33d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8bdf4298d8fec33d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8bdf4298d8fec33d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8bdf4298d8fec33d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8bdf4298d8fec33d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8bdf4298d8fec33d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8bdf4298d8fec33d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8bdf4298d8fec33d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8bdf4298d8fec33d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8bdf4298d8fec33d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8bdf4298d8fec33d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8bdf4298d8fec33d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8bdf4298d8fec33d)]
    fn reference_8bdf4298d8fec33d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8bdf4298d8fec33d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_928ce1ad840e60dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_928CE1AD840E60DD,
        GROUP_NAME,
        "count_pcre_a_w_s_z_928ce1ad840e60dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_928ce1ad840e60dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_928ce1ad840e60dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_928ce1ad840e60dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_928ce1ad840e60dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_928ce1ad840e60dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_928ce1ad840e60dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_928ce1ad840e60dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_928ce1ad840e60dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_928ce1ad840e60dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_928ce1ad840e60dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_928ce1ad840e60dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_928ce1ad840e60dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_928ce1ad840e60dd)]
    fn native_928ce1ad840e60dd(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_928ce1ad840e60dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_928ce1ad840e60dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_928CE1AD840E60DD,
        GROUP_NAME,
        "count_rust_a_w_s_z_928ce1ad840e60dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_928ce1ad840e60dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_928ce1ad840e60dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_928ce1ad840e60dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_928ce1ad840e60dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_928ce1ad840e60dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_928ce1ad840e60dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_928ce1ad840e60dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_928ce1ad840e60dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_928ce1ad840e60dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_928ce1ad840e60dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_928ce1ad840e60dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_928ce1ad840e60dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_928ce1ad840e60dd)]
    fn rust_928ce1ad840e60dd(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_928ce1ad840e60dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_928ce1ad840e60dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_928CE1AD840E60DD,
        GROUP_NAME,
        "count_rust_a_w_s_z_928ce1ad840e60dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_928ce1ad840e60dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_928ce1ad840e60dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_928ce1ad840e60dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_928ce1ad840e60dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_928ce1ad840e60dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_928ce1ad840e60dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_928ce1ad840e60dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_928ce1ad840e60dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_928ce1ad840e60dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_928ce1ad840e60dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_928ce1ad840e60dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_928ce1ad840e60dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_928ce1ad840e60dd)]
    fn reference_928ce1ad840e60dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_928ce1ad840e60dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1b4dc2899b501dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1B4DC2899B501DD,
        GROUP_NAME,
        "count_pcre_d_s_d_s_a1b4dc2899b501dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1b4dc2899b501dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1b4dc2899b501dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1b4dc2899b501dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1b4dc2899b501dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1b4dc2899b501dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1b4dc2899b501dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1b4dc2899b501dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1b4dc2899b501dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1b4dc2899b501dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1b4dc2899b501dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1b4dc2899b501dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1b4dc2899b501dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1b4dc2899b501dd)]
    fn native_a1b4dc2899b501dd(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1b4dc2899b501dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1b4dc2899b501dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1B4DC2899B501DD,
        GROUP_NAME,
        "count_rust_d_s_d_s_a1b4dc2899b501dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1b4dc2899b501dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1b4dc2899b501dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1b4dc2899b501dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1b4dc2899b501dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1b4dc2899b501dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1b4dc2899b501dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1b4dc2899b501dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1b4dc2899b501dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1b4dc2899b501dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1b4dc2899b501dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1b4dc2899b501dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1b4dc2899b501dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1b4dc2899b501dd)]
    fn rust_a1b4dc2899b501dd(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1b4dc2899b501dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1b4dc2899b501dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1B4DC2899B501DD,
        GROUP_NAME,
        "count_rust_d_s_d_s_a1b4dc2899b501dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1b4dc2899b501dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1b4dc2899b501dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1b4dc2899b501dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1b4dc2899b501dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1b4dc2899b501dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1b4dc2899b501dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1b4dc2899b501dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1b4dc2899b501dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1b4dc2899b501dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1b4dc2899b501dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1b4dc2899b501dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1b4dc2899b501dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1b4dc2899b501dd)]
    fn reference_a1b4dc2899b501dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1b4dc2899b501dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc3814a7b4de3c1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_DC3814A7B4DE3C1F, GROUP_NAME, "count_pcre_d_dc3814a7b4de3c1f")]
    #[bench::empty(args = (0usize), setup = setup_native_dc3814a7b4de3c1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc3814a7b4de3c1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc3814a7b4de3c1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc3814a7b4de3c1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc3814a7b4de3c1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc3814a7b4de3c1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc3814a7b4de3c1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc3814a7b4de3c1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc3814a7b4de3c1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc3814a7b4de3c1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc3814a7b4de3c1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc3814a7b4de3c1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc3814a7b4de3c1f)]
    fn native_dc3814a7b4de3c1f(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc3814a7b4de3c1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc3814a7b4de3c1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DC3814A7B4DE3C1F, GROUP_NAME, "count_rust_d_dc3814a7b4de3c1f")]
    #[bench::empty(args = (0usize), setup = setup_rust_dc3814a7b4de3c1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc3814a7b4de3c1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc3814a7b4de3c1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc3814a7b4de3c1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc3814a7b4de3c1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc3814a7b4de3c1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc3814a7b4de3c1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc3814a7b4de3c1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc3814a7b4de3c1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc3814a7b4de3c1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc3814a7b4de3c1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc3814a7b4de3c1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc3814a7b4de3c1f)]
    fn rust_dc3814a7b4de3c1f(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc3814a7b4de3c1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc3814a7b4de3c1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC3814A7B4DE3C1F,
        GROUP_NAME,
        "count_rust_d_dc3814a7b4de3c1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc3814a7b4de3c1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc3814a7b4de3c1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc3814a7b4de3c1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc3814a7b4de3c1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc3814a7b4de3c1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc3814a7b4de3c1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc3814a7b4de3c1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc3814a7b4de3c1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc3814a7b4de3c1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc3814a7b4de3c1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc3814a7b4de3c1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc3814a7b4de3c1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc3814a7b4de3c1f)]
    fn reference_dc3814a7b4de3c1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc3814a7b4de3c1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0034937e8954fb30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0034937E8954FB30,
        GROUP_NAME,
        "count_pcre_s_ftp_server_d_0034937e8954fb30"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0034937e8954fb30)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0034937e8954fb30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0034937e8954fb30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0034937e8954fb30)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0034937e8954fb30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0034937e8954fb30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0034937e8954fb30)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0034937e8954fb30)]
    #[bench::space_run(args = (8usize), setup = setup_native_0034937e8954fb30)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0034937e8954fb30)]
    #[bench::alternating(args = (10usize), setup = setup_native_0034937e8954fb30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0034937e8954fb30)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0034937e8954fb30)]
    fn native_0034937e8954fb30(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0034937e8954fb30"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0034937e8954fb30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0034937E8954FB30,
        GROUP_NAME,
        "count_rust_s_ftp_server_d_0034937e8954fb30"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0034937e8954fb30)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0034937e8954fb30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0034937e8954fb30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0034937e8954fb30)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0034937e8954fb30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0034937e8954fb30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0034937e8954fb30)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0034937e8954fb30)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0034937e8954fb30)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0034937e8954fb30)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0034937e8954fb30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0034937e8954fb30)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0034937e8954fb30)]
    fn rust_0034937e8954fb30(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0034937e8954fb30"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0034937e8954fb30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0034937E8954FB30,
        GROUP_NAME,
        "count_rust_s_ftp_server_d_0034937e8954fb30"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0034937e8954fb30)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0034937e8954fb30)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0034937e8954fb30)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0034937e8954fb30)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0034937e8954fb30)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0034937e8954fb30)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0034937e8954fb30)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0034937e8954fb30)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0034937e8954fb30)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0034937e8954fb30)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0034937e8954fb30)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0034937e8954fb30)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0034937e8954fb30)]
    fn reference_0034937e8954fb30(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0034937e8954fb30"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69c33a9cd6cfc130(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69C33A9CD6CFC130,
        GROUP_NAME,
        "count_pcre_s_d_d_69c33a9cd6cfc130"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69c33a9cd6cfc130)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69c33a9cd6cfc130)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69c33a9cd6cfc130)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69c33a9cd6cfc130)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69c33a9cd6cfc130)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69c33a9cd6cfc130)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69c33a9cd6cfc130)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69c33a9cd6cfc130)]
    #[bench::space_run(args = (8usize), setup = setup_native_69c33a9cd6cfc130)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69c33a9cd6cfc130)]
    #[bench::alternating(args = (10usize), setup = setup_native_69c33a9cd6cfc130)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69c33a9cd6cfc130)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69c33a9cd6cfc130)]
    fn native_69c33a9cd6cfc130(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69c33a9cd6cfc130"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69c33a9cd6cfc130(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_69C33A9CD6CFC130, GROUP_NAME, "count_rust_s_d_d_69c33a9cd6cfc130")]
    #[bench::empty(args = (0usize), setup = setup_rust_69c33a9cd6cfc130)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69c33a9cd6cfc130)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69c33a9cd6cfc130)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69c33a9cd6cfc130)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69c33a9cd6cfc130)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69c33a9cd6cfc130)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69c33a9cd6cfc130)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69c33a9cd6cfc130)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69c33a9cd6cfc130)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69c33a9cd6cfc130)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69c33a9cd6cfc130)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69c33a9cd6cfc130)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69c33a9cd6cfc130)]
    fn rust_69c33a9cd6cfc130(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69c33a9cd6cfc130"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69c33a9cd6cfc130(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69C33A9CD6CFC130,
        GROUP_NAME,
        "count_rust_s_d_d_69c33a9cd6cfc130"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69c33a9cd6cfc130)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69c33a9cd6cfc130)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69c33a9cd6cfc130)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69c33a9cd6cfc130)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69c33a9cd6cfc130)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69c33a9cd6cfc130)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69c33a9cd6cfc130)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69c33a9cd6cfc130)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69c33a9cd6cfc130)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69c33a9cd6cfc130)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69c33a9cd6cfc130)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69c33a9cd6cfc130)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69c33a9cd6cfc130)]
    fn reference_69c33a9cd6cfc130(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69c33a9cd6cfc130"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34aea0bf9bce6cd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34AEA0BF9BCE6CD0,
        GROUP_NAME,
        "count_pcre_w_w_w_34aea0bf9bce6cd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34aea0bf9bce6cd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34aea0bf9bce6cd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34aea0bf9bce6cd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34aea0bf9bce6cd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34aea0bf9bce6cd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34aea0bf9bce6cd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34aea0bf9bce6cd0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34aea0bf9bce6cd0)]
    #[bench::space_run(args = (8usize), setup = setup_native_34aea0bf9bce6cd0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34aea0bf9bce6cd0)]
    #[bench::alternating(args = (10usize), setup = setup_native_34aea0bf9bce6cd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34aea0bf9bce6cd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34aea0bf9bce6cd0)]
    fn native_34aea0bf9bce6cd0(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34aea0bf9bce6cd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34aea0bf9bce6cd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_34AEA0BF9BCE6CD0, GROUP_NAME, "count_rust_w_w_w_34aea0bf9bce6cd0")]
    #[bench::empty(args = (0usize), setup = setup_rust_34aea0bf9bce6cd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34aea0bf9bce6cd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34aea0bf9bce6cd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34aea0bf9bce6cd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34aea0bf9bce6cd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34aea0bf9bce6cd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34aea0bf9bce6cd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34aea0bf9bce6cd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34aea0bf9bce6cd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34aea0bf9bce6cd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34aea0bf9bce6cd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34aea0bf9bce6cd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34aea0bf9bce6cd0)]
    fn rust_34aea0bf9bce6cd0(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34aea0bf9bce6cd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34aea0bf9bce6cd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34AEA0BF9BCE6CD0,
        GROUP_NAME,
        "count_rust_w_w_w_34aea0bf9bce6cd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34aea0bf9bce6cd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34aea0bf9bce6cd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34aea0bf9bce6cd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34aea0bf9bce6cd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34aea0bf9bce6cd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34aea0bf9bce6cd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34aea0bf9bce6cd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34aea0bf9bce6cd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34aea0bf9bce6cd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34aea0bf9bce6cd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34aea0bf9bce6cd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34aea0bf9bce6cd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34aea0bf9bce6cd0)]
    fn reference_34aea0bf9bce6cd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34aea0bf9bce6cd0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c61ffe1ea4cedbcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C61FFE1EA4CEDBCC,
        GROUP_NAME,
        "count_pcre_s_s_s_c61ffe1ea4cedbcc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c61ffe1ea4cedbcc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c61ffe1ea4cedbcc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c61ffe1ea4cedbcc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c61ffe1ea4cedbcc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c61ffe1ea4cedbcc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c61ffe1ea4cedbcc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c61ffe1ea4cedbcc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c61ffe1ea4cedbcc)]
    #[bench::space_run(args = (8usize), setup = setup_native_c61ffe1ea4cedbcc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c61ffe1ea4cedbcc)]
    #[bench::alternating(args = (10usize), setup = setup_native_c61ffe1ea4cedbcc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c61ffe1ea4cedbcc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c61ffe1ea4cedbcc)]
    fn native_c61ffe1ea4cedbcc(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c61ffe1ea4cedbcc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c61ffe1ea4cedbcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C61FFE1EA4CEDBCC, GROUP_NAME, "count_rust_s_s_s_c61ffe1ea4cedbcc")]
    #[bench::empty(args = (0usize), setup = setup_rust_c61ffe1ea4cedbcc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c61ffe1ea4cedbcc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c61ffe1ea4cedbcc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c61ffe1ea4cedbcc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c61ffe1ea4cedbcc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c61ffe1ea4cedbcc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c61ffe1ea4cedbcc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c61ffe1ea4cedbcc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c61ffe1ea4cedbcc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c61ffe1ea4cedbcc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c61ffe1ea4cedbcc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c61ffe1ea4cedbcc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c61ffe1ea4cedbcc)]
    fn rust_c61ffe1ea4cedbcc(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c61ffe1ea4cedbcc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c61ffe1ea4cedbcc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C61FFE1EA4CEDBCC,
        GROUP_NAME,
        "count_rust_s_s_s_c61ffe1ea4cedbcc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c61ffe1ea4cedbcc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c61ffe1ea4cedbcc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c61ffe1ea4cedbcc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c61ffe1ea4cedbcc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c61ffe1ea4cedbcc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c61ffe1ea4cedbcc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c61ffe1ea4cedbcc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c61ffe1ea4cedbcc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c61ffe1ea4cedbcc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c61ffe1ea4cedbcc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c61ffe1ea4cedbcc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c61ffe1ea4cedbcc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c61ffe1ea4cedbcc)]
    fn reference_c61ffe1ea4cedbcc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c61ffe1ea4cedbcc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d309e13ba5ee69ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D309E13BA5EE69AC,
        GROUP_NAME,
        "count_pcre_s_changed_s_d309e13ba5ee69ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d309e13ba5ee69ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d309e13ba5ee69ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d309e13ba5ee69ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d309e13ba5ee69ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d309e13ba5ee69ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d309e13ba5ee69ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d309e13ba5ee69ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d309e13ba5ee69ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_d309e13ba5ee69ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d309e13ba5ee69ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_d309e13ba5ee69ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d309e13ba5ee69ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d309e13ba5ee69ac)]
    fn native_d309e13ba5ee69ac(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d309e13ba5ee69ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d309e13ba5ee69ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D309E13BA5EE69AC,
        GROUP_NAME,
        "count_rust_s_changed_s_d309e13ba5ee69ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d309e13ba5ee69ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d309e13ba5ee69ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d309e13ba5ee69ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d309e13ba5ee69ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d309e13ba5ee69ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d309e13ba5ee69ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d309e13ba5ee69ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d309e13ba5ee69ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d309e13ba5ee69ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d309e13ba5ee69ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d309e13ba5ee69ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d309e13ba5ee69ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d309e13ba5ee69ac)]
    fn rust_d309e13ba5ee69ac(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d309e13ba5ee69ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d309e13ba5ee69ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D309E13BA5EE69AC,
        GROUP_NAME,
        "count_rust_s_changed_s_d309e13ba5ee69ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d309e13ba5ee69ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d309e13ba5ee69ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d309e13ba5ee69ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d309e13ba5ee69ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d309e13ba5ee69ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d309e13ba5ee69ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d309e13ba5ee69ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d309e13ba5ee69ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d309e13ba5ee69ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d309e13ba5ee69ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d309e13ba5ee69ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d309e13ba5ee69ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d309e13ba5ee69ac)]
    fn reference_d309e13ba5ee69ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d309e13ba5ee69ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e25f172d0b2dd316(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E25F172D0B2DD316, GROUP_NAME, "count_pcre_w_w_e25f172d0b2dd316")]
    #[bench::empty(args = (0usize), setup = setup_native_e25f172d0b2dd316)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e25f172d0b2dd316)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e25f172d0b2dd316)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e25f172d0b2dd316)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e25f172d0b2dd316)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e25f172d0b2dd316)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e25f172d0b2dd316)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e25f172d0b2dd316)]
    #[bench::space_run(args = (8usize), setup = setup_native_e25f172d0b2dd316)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e25f172d0b2dd316)]
    #[bench::alternating(args = (10usize), setup = setup_native_e25f172d0b2dd316)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e25f172d0b2dd316)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e25f172d0b2dd316)]
    fn native_e25f172d0b2dd316(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e25f172d0b2dd316"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e25f172d0b2dd316(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E25F172D0B2DD316, GROUP_NAME, "count_rust_w_w_e25f172d0b2dd316")]
    #[bench::empty(args = (0usize), setup = setup_rust_e25f172d0b2dd316)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e25f172d0b2dd316)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e25f172d0b2dd316)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e25f172d0b2dd316)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e25f172d0b2dd316)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e25f172d0b2dd316)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e25f172d0b2dd316)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e25f172d0b2dd316)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e25f172d0b2dd316)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e25f172d0b2dd316)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e25f172d0b2dd316)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e25f172d0b2dd316)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e25f172d0b2dd316)]
    fn rust_e25f172d0b2dd316(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e25f172d0b2dd316"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e25f172d0b2dd316(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E25F172D0B2DD316,
        GROUP_NAME,
        "count_rust_w_w_e25f172d0b2dd316"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e25f172d0b2dd316)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e25f172d0b2dd316)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e25f172d0b2dd316)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e25f172d0b2dd316)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e25f172d0b2dd316)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e25f172d0b2dd316)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e25f172d0b2dd316)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e25f172d0b2dd316)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e25f172d0b2dd316)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e25f172d0b2dd316)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e25f172d0b2dd316)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e25f172d0b2dd316)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e25f172d0b2dd316)]
    fn reference_e25f172d0b2dd316(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e25f172d0b2dd316"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6c51f80db676580e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6C51F80DB676580E,
        GROUP_NAME,
        "count_pcre_pattern_6c51f80db676580e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6c51f80db676580e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6c51f80db676580e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6c51f80db676580e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6c51f80db676580e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6c51f80db676580e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6c51f80db676580e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6c51f80db676580e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6c51f80db676580e)]
    #[bench::space_run(args = (8usize), setup = setup_native_6c51f80db676580e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6c51f80db676580e)]
    #[bench::alternating(args = (10usize), setup = setup_native_6c51f80db676580e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6c51f80db676580e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6c51f80db676580e)]
    fn native_6c51f80db676580e(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6c51f80db676580e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c51f80db676580e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C51F80DB676580E,
        GROUP_NAME,
        "count_rust_pattern_6c51f80db676580e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c51f80db676580e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c51f80db676580e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c51f80db676580e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c51f80db676580e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c51f80db676580e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c51f80db676580e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c51f80db676580e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c51f80db676580e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c51f80db676580e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c51f80db676580e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c51f80db676580e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c51f80db676580e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c51f80db676580e)]
    fn rust_6c51f80db676580e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c51f80db676580e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c51f80db676580e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C51F80DB676580E,
        GROUP_NAME,
        "count_rust_pattern_6c51f80db676580e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c51f80db676580e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c51f80db676580e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c51f80db676580e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c51f80db676580e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c51f80db676580e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c51f80db676580e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c51f80db676580e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c51f80db676580e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c51f80db676580e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c51f80db676580e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c51f80db676580e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c51f80db676580e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c51f80db676580e)]
    fn reference_6c51f80db676580e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c51f80db676580e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a816c3a3d20fde1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_4A816C3A3D20FDE1, GROUP_NAME, "count_pcre_a_4a816c3a3d20fde1")]
    #[bench::empty(args = (0usize), setup = setup_native_4a816c3a3d20fde1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a816c3a3d20fde1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a816c3a3d20fde1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a816c3a3d20fde1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a816c3a3d20fde1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a816c3a3d20fde1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a816c3a3d20fde1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a816c3a3d20fde1)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a816c3a3d20fde1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a816c3a3d20fde1)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a816c3a3d20fde1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a816c3a3d20fde1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a816c3a3d20fde1)]
    fn native_4a816c3a3d20fde1(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a816c3a3d20fde1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a816c3a3d20fde1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4A816C3A3D20FDE1, GROUP_NAME, "count_rust_a_4a816c3a3d20fde1")]
    #[bench::empty(args = (0usize), setup = setup_rust_4a816c3a3d20fde1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a816c3a3d20fde1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a816c3a3d20fde1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a816c3a3d20fde1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a816c3a3d20fde1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a816c3a3d20fde1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a816c3a3d20fde1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a816c3a3d20fde1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a816c3a3d20fde1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a816c3a3d20fde1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a816c3a3d20fde1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a816c3a3d20fde1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a816c3a3d20fde1)]
    fn rust_4a816c3a3d20fde1(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a816c3a3d20fde1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a816c3a3d20fde1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A816C3A3D20FDE1,
        GROUP_NAME,
        "count_rust_a_4a816c3a3d20fde1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a816c3a3d20fde1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a816c3a3d20fde1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a816c3a3d20fde1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a816c3a3d20fde1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a816c3a3d20fde1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a816c3a3d20fde1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a816c3a3d20fde1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a816c3a3d20fde1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a816c3a3d20fde1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a816c3a3d20fde1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a816c3a3d20fde1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a816c3a3d20fde1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a816c3a3d20fde1)]
    fn reference_4a816c3a3d20fde1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a816c3a3d20fde1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb077d609a851910(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB077D609A851910,
        GROUP_NAME,
        "count_pcre_pattern_eb077d609a851910"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb077d609a851910)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb077d609a851910)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb077d609a851910)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb077d609a851910)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb077d609a851910)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb077d609a851910)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb077d609a851910)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb077d609a851910)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb077d609a851910)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb077d609a851910)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb077d609a851910)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb077d609a851910)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb077d609a851910)]
    fn native_eb077d609a851910(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb077d609a851910"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb077d609a851910(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB077D609A851910,
        GROUP_NAME,
        "count_rust_pattern_eb077d609a851910"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb077d609a851910)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb077d609a851910)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb077d609a851910)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb077d609a851910)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb077d609a851910)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb077d609a851910)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb077d609a851910)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb077d609a851910)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb077d609a851910)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb077d609a851910)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb077d609a851910)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb077d609a851910)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb077d609a851910)]
    fn rust_eb077d609a851910(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb077d609a851910"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb077d609a851910(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB077D609A851910,
        GROUP_NAME,
        "count_rust_pattern_eb077d609a851910"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb077d609a851910)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb077d609a851910)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb077d609a851910)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb077d609a851910)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb077d609a851910)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb077d609a851910)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb077d609a851910)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb077d609a851910)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb077d609a851910)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb077d609a851910)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb077d609a851910)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb077d609a851910)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb077d609a851910)]
    fn reference_eb077d609a851910(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb077d609a851910"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ffe00b938ebb179e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FFE00B938EBB179E,
        GROUP_NAME,
        "count_pcre_pattern_ffe00b938ebb179e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ffe00b938ebb179e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ffe00b938ebb179e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ffe00b938ebb179e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ffe00b938ebb179e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ffe00b938ebb179e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ffe00b938ebb179e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ffe00b938ebb179e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ffe00b938ebb179e)]
    #[bench::space_run(args = (8usize), setup = setup_native_ffe00b938ebb179e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ffe00b938ebb179e)]
    #[bench::alternating(args = (10usize), setup = setup_native_ffe00b938ebb179e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ffe00b938ebb179e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ffe00b938ebb179e)]
    fn native_ffe00b938ebb179e(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ffe00b938ebb179e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffe00b938ebb179e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFE00B938EBB179E,
        GROUP_NAME,
        "count_rust_pattern_ffe00b938ebb179e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffe00b938ebb179e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffe00b938ebb179e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffe00b938ebb179e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffe00b938ebb179e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffe00b938ebb179e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffe00b938ebb179e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffe00b938ebb179e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffe00b938ebb179e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffe00b938ebb179e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffe00b938ebb179e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffe00b938ebb179e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffe00b938ebb179e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffe00b938ebb179e)]
    fn rust_ffe00b938ebb179e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffe00b938ebb179e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffe00b938ebb179e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFE00B938EBB179E,
        GROUP_NAME,
        "count_rust_pattern_ffe00b938ebb179e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffe00b938ebb179e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffe00b938ebb179e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffe00b938ebb179e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffe00b938ebb179e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffe00b938ebb179e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffe00b938ebb179e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffe00b938ebb179e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffe00b938ebb179e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffe00b938ebb179e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffe00b938ebb179e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffe00b938ebb179e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffe00b938ebb179e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffe00b938ebb179e)]
    fn reference_ffe00b938ebb179e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffe00b938ebb179e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55a54cac5282e5d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55A54CAC5282E5D4,
        GROUP_NAME,
        "count_pcre_pattern_55a54cac5282e5d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55a54cac5282e5d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55a54cac5282e5d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55a54cac5282e5d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55a54cac5282e5d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55a54cac5282e5d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55a54cac5282e5d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55a54cac5282e5d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55a54cac5282e5d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_55a54cac5282e5d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55a54cac5282e5d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_55a54cac5282e5d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55a54cac5282e5d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55a54cac5282e5d4)]
    fn native_55a54cac5282e5d4(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55a54cac5282e5d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55a54cac5282e5d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55A54CAC5282E5D4,
        GROUP_NAME,
        "count_rust_pattern_55a54cac5282e5d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55a54cac5282e5d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55a54cac5282e5d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55a54cac5282e5d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55a54cac5282e5d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55a54cac5282e5d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55a54cac5282e5d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55a54cac5282e5d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55a54cac5282e5d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55a54cac5282e5d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55a54cac5282e5d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55a54cac5282e5d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55a54cac5282e5d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55a54cac5282e5d4)]
    fn rust_55a54cac5282e5d4(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55a54cac5282e5d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55a54cac5282e5d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55A54CAC5282E5D4,
        GROUP_NAME,
        "count_rust_pattern_55a54cac5282e5d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55a54cac5282e5d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55a54cac5282e5d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55a54cac5282e5d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55a54cac5282e5d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55a54cac5282e5d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55a54cac5282e5d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55a54cac5282e5d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55a54cac5282e5d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55a54cac5282e5d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55a54cac5282e5d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55a54cac5282e5d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55a54cac5282e5d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55a54cac5282e5d4)]
    fn reference_55a54cac5282e5d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55a54cac5282e5d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fb4fe08484e8e31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8FB4FE08484E8E31, GROUP_NAME, "count_pcre_w_8fb4fe08484e8e31")]
    #[bench::empty(args = (0usize), setup = setup_native_8fb4fe08484e8e31)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fb4fe08484e8e31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fb4fe08484e8e31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fb4fe08484e8e31)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fb4fe08484e8e31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fb4fe08484e8e31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fb4fe08484e8e31)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fb4fe08484e8e31)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fb4fe08484e8e31)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fb4fe08484e8e31)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fb4fe08484e8e31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fb4fe08484e8e31)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fb4fe08484e8e31)]
    fn native_8fb4fe08484e8e31(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fb4fe08484e8e31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fb4fe08484e8e31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8FB4FE08484E8E31, GROUP_NAME, "count_rust_w_8fb4fe08484e8e31")]
    #[bench::empty(args = (0usize), setup = setup_rust_8fb4fe08484e8e31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fb4fe08484e8e31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fb4fe08484e8e31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fb4fe08484e8e31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fb4fe08484e8e31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fb4fe08484e8e31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fb4fe08484e8e31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fb4fe08484e8e31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fb4fe08484e8e31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fb4fe08484e8e31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fb4fe08484e8e31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fb4fe08484e8e31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fb4fe08484e8e31)]
    fn rust_8fb4fe08484e8e31(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fb4fe08484e8e31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fb4fe08484e8e31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FB4FE08484E8E31,
        GROUP_NAME,
        "count_rust_w_8fb4fe08484e8e31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fb4fe08484e8e31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fb4fe08484e8e31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fb4fe08484e8e31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fb4fe08484e8e31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fb4fe08484e8e31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fb4fe08484e8e31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fb4fe08484e8e31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fb4fe08484e8e31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fb4fe08484e8e31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fb4fe08484e8e31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fb4fe08484e8e31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fb4fe08484e8e31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fb4fe08484e8e31)]
    fn reference_8fb4fe08484e8e31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fb4fe08484e8e31"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bef82a7993a2eb84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BEF82A7993A2EB84,
        GROUP_NAME,
        "count_pcre_command_bef82a7993a2eb84"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bef82a7993a2eb84)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bef82a7993a2eb84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bef82a7993a2eb84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bef82a7993a2eb84)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bef82a7993a2eb84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bef82a7993a2eb84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bef82a7993a2eb84)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bef82a7993a2eb84)]
    #[bench::space_run(args = (8usize), setup = setup_native_bef82a7993a2eb84)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bef82a7993a2eb84)]
    #[bench::alternating(args = (10usize), setup = setup_native_bef82a7993a2eb84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bef82a7993a2eb84)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bef82a7993a2eb84)]
    fn native_bef82a7993a2eb84(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bef82a7993a2eb84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bef82a7993a2eb84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEF82A7993A2EB84,
        GROUP_NAME,
        "count_rust_command_bef82a7993a2eb84"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bef82a7993a2eb84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bef82a7993a2eb84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bef82a7993a2eb84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bef82a7993a2eb84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bef82a7993a2eb84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bef82a7993a2eb84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bef82a7993a2eb84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bef82a7993a2eb84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bef82a7993a2eb84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bef82a7993a2eb84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bef82a7993a2eb84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bef82a7993a2eb84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bef82a7993a2eb84)]
    fn rust_bef82a7993a2eb84(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bef82a7993a2eb84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bef82a7993a2eb84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEF82A7993A2EB84,
        GROUP_NAME,
        "count_rust_command_bef82a7993a2eb84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bef82a7993a2eb84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bef82a7993a2eb84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bef82a7993a2eb84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bef82a7993a2eb84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bef82a7993a2eb84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bef82a7993a2eb84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bef82a7993a2eb84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bef82a7993a2eb84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bef82a7993a2eb84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bef82a7993a2eb84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bef82a7993a2eb84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bef82a7993a2eb84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bef82a7993a2eb84)]
    fn reference_bef82a7993a2eb84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bef82a7993a2eb84"
        );
        std::hint::black_box(result)
    }
    fn setup_native_769c473bfb3fb6e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_769C473BFB3FB6E8,
        GROUP_NAME,
        "count_pcre_field_769c473bfb3fb6e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_769c473bfb3fb6e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_769c473bfb3fb6e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_769c473bfb3fb6e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_769c473bfb3fb6e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_769c473bfb3fb6e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_769c473bfb3fb6e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_769c473bfb3fb6e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_769c473bfb3fb6e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_769c473bfb3fb6e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_769c473bfb3fb6e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_769c473bfb3fb6e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_769c473bfb3fb6e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_769c473bfb3fb6e8)]
    fn native_769c473bfb3fb6e8(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_769c473bfb3fb6e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_769c473bfb3fb6e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_769C473BFB3FB6E8, GROUP_NAME, "count_rust_field_769c473bfb3fb6e8")]
    #[bench::empty(args = (0usize), setup = setup_rust_769c473bfb3fb6e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_769c473bfb3fb6e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_769c473bfb3fb6e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_769c473bfb3fb6e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_769c473bfb3fb6e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_769c473bfb3fb6e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_769c473bfb3fb6e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_769c473bfb3fb6e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_769c473bfb3fb6e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_769c473bfb3fb6e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_769c473bfb3fb6e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_769c473bfb3fb6e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_769c473bfb3fb6e8)]
    fn rust_769c473bfb3fb6e8(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_769c473bfb3fb6e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_769c473bfb3fb6e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_769C473BFB3FB6E8,
        GROUP_NAME,
        "count_rust_field_769c473bfb3fb6e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_769c473bfb3fb6e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_769c473bfb3fb6e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_769c473bfb3fb6e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_769c473bfb3fb6e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_769c473bfb3fb6e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_769c473bfb3fb6e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_769c473bfb3fb6e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_769c473bfb3fb6e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_769c473bfb3fb6e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_769c473bfb3fb6e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_769c473bfb3fb6e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_769c473bfb3fb6e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_769c473bfb3fb6e8)]
    fn reference_769c473bfb3fb6e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_769c473bfb3fb6e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb93ef293cd5bdc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FB93EF293CD5BDC6, GROUP_NAME, "count_pcre_w_fb93ef293cd5bdc6")]
    #[bench::empty(args = (0usize), setup = setup_native_fb93ef293cd5bdc6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb93ef293cd5bdc6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb93ef293cd5bdc6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb93ef293cd5bdc6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb93ef293cd5bdc6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb93ef293cd5bdc6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb93ef293cd5bdc6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb93ef293cd5bdc6)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb93ef293cd5bdc6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb93ef293cd5bdc6)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb93ef293cd5bdc6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb93ef293cd5bdc6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb93ef293cd5bdc6)]
    fn native_fb93ef293cd5bdc6(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb93ef293cd5bdc6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb93ef293cd5bdc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FB93EF293CD5BDC6, GROUP_NAME, "count_rust_w_fb93ef293cd5bdc6")]
    #[bench::empty(args = (0usize), setup = setup_rust_fb93ef293cd5bdc6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb93ef293cd5bdc6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb93ef293cd5bdc6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb93ef293cd5bdc6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb93ef293cd5bdc6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb93ef293cd5bdc6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb93ef293cd5bdc6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb93ef293cd5bdc6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb93ef293cd5bdc6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb93ef293cd5bdc6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb93ef293cd5bdc6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb93ef293cd5bdc6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb93ef293cd5bdc6)]
    fn rust_fb93ef293cd5bdc6(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb93ef293cd5bdc6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb93ef293cd5bdc6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB93EF293CD5BDC6,
        GROUP_NAME,
        "count_rust_w_fb93ef293cd5bdc6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb93ef293cd5bdc6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb93ef293cd5bdc6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb93ef293cd5bdc6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb93ef293cd5bdc6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb93ef293cd5bdc6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb93ef293cd5bdc6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb93ef293cd5bdc6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb93ef293cd5bdc6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb93ef293cd5bdc6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb93ef293cd5bdc6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb93ef293cd5bdc6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb93ef293cd5bdc6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb93ef293cd5bdc6)]
    fn reference_fb93ef293cd5bdc6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb93ef293cd5bdc6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec796eaa586a4d20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC796EAA586A4D20,
        GROUP_NAME,
        "count_pcre_w_homebrew_w_ec796eaa586a4d20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec796eaa586a4d20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec796eaa586a4d20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec796eaa586a4d20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec796eaa586a4d20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec796eaa586a4d20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec796eaa586a4d20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec796eaa586a4d20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec796eaa586a4d20)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec796eaa586a4d20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec796eaa586a4d20)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec796eaa586a4d20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec796eaa586a4d20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec796eaa586a4d20)]
    fn native_ec796eaa586a4d20(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec796eaa586a4d20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec796eaa586a4d20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC796EAA586A4D20,
        GROUP_NAME,
        "count_rust_w_homebrew_w_ec796eaa586a4d20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec796eaa586a4d20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec796eaa586a4d20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec796eaa586a4d20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec796eaa586a4d20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec796eaa586a4d20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec796eaa586a4d20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec796eaa586a4d20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec796eaa586a4d20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec796eaa586a4d20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec796eaa586a4d20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec796eaa586a4d20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec796eaa586a4d20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec796eaa586a4d20)]
    fn rust_ec796eaa586a4d20(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec796eaa586a4d20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec796eaa586a4d20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC796EAA586A4D20,
        GROUP_NAME,
        "count_rust_w_homebrew_w_ec796eaa586a4d20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec796eaa586a4d20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec796eaa586a4d20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec796eaa586a4d20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec796eaa586a4d20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec796eaa586a4d20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec796eaa586a4d20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec796eaa586a4d20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec796eaa586a4d20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec796eaa586a4d20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec796eaa586a4d20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec796eaa586a4d20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec796eaa586a4d20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec796eaa586a4d20)]
    fn reference_ec796eaa586a4d20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec796eaa586a4d20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ebaf20542936c71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2EBAF20542936C71, GROUP_NAME, "count_pcre_w_2ebaf20542936c71")]
    #[bench::empty(args = (0usize), setup = setup_native_2ebaf20542936c71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ebaf20542936c71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ebaf20542936c71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ebaf20542936c71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ebaf20542936c71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ebaf20542936c71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ebaf20542936c71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ebaf20542936c71)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ebaf20542936c71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ebaf20542936c71)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ebaf20542936c71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ebaf20542936c71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ebaf20542936c71)]
    fn native_2ebaf20542936c71(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ebaf20542936c71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ebaf20542936c71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2EBAF20542936C71, GROUP_NAME, "count_rust_w_2ebaf20542936c71")]
    #[bench::empty(args = (0usize), setup = setup_rust_2ebaf20542936c71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ebaf20542936c71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ebaf20542936c71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ebaf20542936c71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ebaf20542936c71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ebaf20542936c71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ebaf20542936c71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ebaf20542936c71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ebaf20542936c71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ebaf20542936c71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ebaf20542936c71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ebaf20542936c71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ebaf20542936c71)]
    fn rust_2ebaf20542936c71(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ebaf20542936c71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ebaf20542936c71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2EBAF20542936C71,
        GROUP_NAME,
        "count_rust_w_2ebaf20542936c71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ebaf20542936c71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ebaf20542936c71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ebaf20542936c71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ebaf20542936c71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ebaf20542936c71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ebaf20542936c71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ebaf20542936c71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ebaf20542936c71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ebaf20542936c71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ebaf20542936c71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ebaf20542936c71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ebaf20542936c71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ebaf20542936c71)]
    fn reference_2ebaf20542936c71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ebaf20542936c71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11f4d409281b2d8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_11F4D409281B2D8C, GROUP_NAME, "count_pcre_w_11f4d409281b2d8c")]
    #[bench::empty(args = (0usize), setup = setup_native_11f4d409281b2d8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11f4d409281b2d8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11f4d409281b2d8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11f4d409281b2d8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11f4d409281b2d8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11f4d409281b2d8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11f4d409281b2d8c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11f4d409281b2d8c)]
    #[bench::space_run(args = (8usize), setup = setup_native_11f4d409281b2d8c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11f4d409281b2d8c)]
    #[bench::alternating(args = (10usize), setup = setup_native_11f4d409281b2d8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11f4d409281b2d8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11f4d409281b2d8c)]
    fn native_11f4d409281b2d8c(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11f4d409281b2d8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11f4d409281b2d8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_11F4D409281B2D8C, GROUP_NAME, "count_rust_w_11f4d409281b2d8c")]
    #[bench::empty(args = (0usize), setup = setup_rust_11f4d409281b2d8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11f4d409281b2d8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11f4d409281b2d8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11f4d409281b2d8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11f4d409281b2d8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11f4d409281b2d8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11f4d409281b2d8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11f4d409281b2d8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11f4d409281b2d8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11f4d409281b2d8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11f4d409281b2d8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11f4d409281b2d8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11f4d409281b2d8c)]
    fn rust_11f4d409281b2d8c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11f4d409281b2d8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11f4d409281b2d8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11F4D409281B2D8C,
        GROUP_NAME,
        "count_rust_w_11f4d409281b2d8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11f4d409281b2d8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11f4d409281b2d8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11f4d409281b2d8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11f4d409281b2d8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11f4d409281b2d8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11f4d409281b2d8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11f4d409281b2d8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11f4d409281b2d8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11f4d409281b2d8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11f4d409281b2d8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11f4d409281b2d8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11f4d409281b2d8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11f4d409281b2d8c)]
    fn reference_11f4d409281b2d8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11f4d409281b2d8c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8049d9d90019a2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8049D9D90019A2C,
        GROUP_NAME,
        "count_pcre_a_indicators_s_text_b8049d9d90019a2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8049d9d90019a2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8049d9d90019a2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8049d9d90019a2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8049d9d90019a2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8049d9d90019a2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8049d9d90019a2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8049d9d90019a2c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8049d9d90019a2c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8049d9d90019a2c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8049d9d90019a2c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8049d9d90019a2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8049d9d90019a2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8049d9d90019a2c)]
    fn native_b8049d9d90019a2c(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8049d9d90019a2c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8049d9d90019a2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8049D9D90019A2C,
        GROUP_NAME,
        "count_rust_a_indicators_s_text_b8049d9d90019a2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8049d9d90019a2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8049d9d90019a2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8049d9d90019a2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8049d9d90019a2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8049d9d90019a2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8049d9d90019a2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8049d9d90019a2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8049d9d90019a2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8049d9d90019a2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8049d9d90019a2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8049d9d90019a2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8049d9d90019a2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8049d9d90019a2c)]
    fn rust_b8049d9d90019a2c(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8049d9d90019a2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8049d9d90019a2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8049D9D90019A2C,
        GROUP_NAME,
        "count_rust_a_indicators_s_text_b8049d9d90019a2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8049d9d90019a2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8049d9d90019a2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8049d9d90019a2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8049d9d90019a2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8049d9d90019a2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8049d9d90019a2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8049d9d90019a2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8049d9d90019a2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8049d9d90019a2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8049d9d90019a2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8049d9d90019a2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8049d9d90019a2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8049d9d90019a2c)]
    fn reference_b8049d9d90019a2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8049d9d90019a2c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b02dbda566df8b13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B02DBDA566DF8B13,
        GROUP_NAME,
        "count_pcre_xdigit_40_s_d_b02dbda566df8b13"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b02dbda566df8b13)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b02dbda566df8b13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b02dbda566df8b13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b02dbda566df8b13)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b02dbda566df8b13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b02dbda566df8b13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b02dbda566df8b13)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b02dbda566df8b13)]
    #[bench::space_run(args = (8usize), setup = setup_native_b02dbda566df8b13)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b02dbda566df8b13)]
    #[bench::alternating(args = (10usize), setup = setup_native_b02dbda566df8b13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b02dbda566df8b13)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b02dbda566df8b13)]
    fn native_b02dbda566df8b13(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b02dbda566df8b13"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b02dbda566df8b13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B02DBDA566DF8B13,
        GROUP_NAME,
        "count_rust_xdigit_40_s_d_b02dbda566df8b13"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b02dbda566df8b13)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b02dbda566df8b13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b02dbda566df8b13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b02dbda566df8b13)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b02dbda566df8b13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b02dbda566df8b13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b02dbda566df8b13)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b02dbda566df8b13)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b02dbda566df8b13)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b02dbda566df8b13)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b02dbda566df8b13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b02dbda566df8b13)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b02dbda566df8b13)]
    fn rust_b02dbda566df8b13(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b02dbda566df8b13"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b02dbda566df8b13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B02DBDA566DF8B13,
        GROUP_NAME,
        "count_rust_xdigit_40_s_d_b02dbda566df8b13"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b02dbda566df8b13)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b02dbda566df8b13)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b02dbda566df8b13)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b02dbda566df8b13)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b02dbda566df8b13)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b02dbda566df8b13)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b02dbda566df8b13)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b02dbda566df8b13)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b02dbda566df8b13)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b02dbda566df8b13)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b02dbda566df8b13)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b02dbda566df8b13)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b02dbda566df8b13)]
    fn reference_b02dbda566df8b13(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b02dbda566df8b13"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b53f1c94a9c15d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B53F1C94A9C15D5,
        GROUP_NAME,
        "count_pcre_0_9a_f_40_5b53f1c94a9c15d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b53f1c94a9c15d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b53f1c94a9c15d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b53f1c94a9c15d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b53f1c94a9c15d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b53f1c94a9c15d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b53f1c94a9c15d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b53f1c94a9c15d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b53f1c94a9c15d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b53f1c94a9c15d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b53f1c94a9c15d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b53f1c94a9c15d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b53f1c94a9c15d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b53f1c94a9c15d5)]
    fn native_5b53f1c94a9c15d5(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b53f1c94a9c15d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b53f1c94a9c15d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B53F1C94A9C15D5,
        GROUP_NAME,
        "count_rust_0_9a_f_40_5b53f1c94a9c15d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b53f1c94a9c15d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b53f1c94a9c15d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b53f1c94a9c15d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b53f1c94a9c15d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b53f1c94a9c15d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b53f1c94a9c15d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b53f1c94a9c15d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b53f1c94a9c15d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b53f1c94a9c15d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b53f1c94a9c15d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b53f1c94a9c15d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b53f1c94a9c15d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b53f1c94a9c15d5)]
    fn rust_5b53f1c94a9c15d5(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b53f1c94a9c15d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b53f1c94a9c15d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B53F1C94A9C15D5,
        GROUP_NAME,
        "count_rust_0_9a_f_40_5b53f1c94a9c15d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b53f1c94a9c15d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b53f1c94a9c15d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b53f1c94a9c15d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b53f1c94a9c15d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b53f1c94a9c15d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b53f1c94a9c15d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b53f1c94a9c15d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b53f1c94a9c15d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b53f1c94a9c15d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b53f1c94a9c15d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b53f1c94a9c15d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b53f1c94a9c15d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b53f1c94a9c15d5)]
    fn reference_5b53f1c94a9c15d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b53f1c94a9c15d5"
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
                criterion::BenchmarkId::new(NATIVE_814634D4772D818B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_814634d4772d818b(regime);
                    bencher.iter(|| native_814634d4772d818b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_814634D4772D818B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_814634d4772d818b(regime);
                    bencher.iter(|| rust_814634d4772d818b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_814634D4772D818B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_814634d4772d818b(regime);
                    bencher.iter(|| reference_814634d4772d818b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_968383B0A547DFC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_968383b0a547dfc8(regime);
                    bencher.iter(|| native_968383b0a547dfc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_968383B0A547DFC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_968383b0a547dfc8(regime);
                    bencher.iter(|| rust_968383b0a547dfc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_968383B0A547DFC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_968383b0a547dfc8(regime);
                    bencher.iter(|| reference_968383b0a547dfc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB03E9609A81E7BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb03e9609a81e7bd(regime);
                    bencher.iter(|| native_eb03e9609a81e7bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB03E9609A81E7BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb03e9609a81e7bd(regime);
                    bencher.iter(|| rust_eb03e9609a81e7bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB03E9609A81E7BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb03e9609a81e7bd(regime);
                    bencher.iter(|| reference_eb03e9609a81e7bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_055623467333AB8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_055623467333ab8f(regime);
                    bencher.iter(|| native_055623467333ab8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_055623467333AB8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_055623467333ab8f(regime);
                    bencher.iter(|| rust_055623467333ab8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_055623467333AB8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_055623467333ab8f(regime);
                    bencher.iter(|| reference_055623467333ab8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2648A15E81A40E54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2648a15e81a40e54(regime);
                    bencher.iter(|| rust_2648a15e81a40e54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2648A15E81A40E54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2648a15e81a40e54(regime);
                    bencher.iter(|| reference_2648a15e81a40e54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3EF3F091D5AE6DF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ef3f091d5ae6df6(regime);
                    bencher.iter(|| native_3ef3f091d5ae6df6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3EF3F091D5AE6DF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ef3f091d5ae6df6(regime);
                    bencher.iter(|| rust_3ef3f091d5ae6df6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3EF3F091D5AE6DF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ef3f091d5ae6df6(regime);
                    bencher.iter(|| reference_3ef3f091d5ae6df6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63811D5DADEEE819.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63811d5dadeee819(regime);
                    bencher.iter(|| native_63811d5dadeee819(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63811D5DADEEE819.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63811d5dadeee819(regime);
                    bencher.iter(|| rust_63811d5dadeee819(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63811D5DADEEE819.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63811d5dadeee819(regime);
                    bencher.iter(|| reference_63811d5dadeee819(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8BDF4298D8FEC33D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8bdf4298d8fec33d(regime);
                    bencher.iter(|| native_8bdf4298d8fec33d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8BDF4298D8FEC33D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8bdf4298d8fec33d(regime);
                    bencher.iter(|| rust_8bdf4298d8fec33d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BDF4298D8FEC33D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8bdf4298d8fec33d(regime);
                    bencher.iter(|| reference_8bdf4298d8fec33d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_928CE1AD840E60DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_928ce1ad840e60dd(regime);
                    bencher.iter(|| native_928ce1ad840e60dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_928CE1AD840E60DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_928ce1ad840e60dd(regime);
                    bencher.iter(|| rust_928ce1ad840e60dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_928CE1AD840E60DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_928ce1ad840e60dd(regime);
                    bencher.iter(|| reference_928ce1ad840e60dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1B4DC2899B501DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1b4dc2899b501dd(regime);
                    bencher.iter(|| native_a1b4dc2899b501dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1B4DC2899B501DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1b4dc2899b501dd(regime);
                    bencher.iter(|| rust_a1b4dc2899b501dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1B4DC2899B501DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1b4dc2899b501dd(regime);
                    bencher.iter(|| reference_a1b4dc2899b501dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC3814A7B4DE3C1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc3814a7b4de3c1f(regime);
                    bencher.iter(|| native_dc3814a7b4de3c1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC3814A7B4DE3C1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc3814a7b4de3c1f(regime);
                    bencher.iter(|| rust_dc3814a7b4de3c1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC3814A7B4DE3C1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc3814a7b4de3c1f(regime);
                    bencher.iter(|| reference_dc3814a7b4de3c1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0034937E8954FB30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0034937e8954fb30(regime);
                    bencher.iter(|| native_0034937e8954fb30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0034937E8954FB30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0034937e8954fb30(regime);
                    bencher.iter(|| rust_0034937e8954fb30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0034937E8954FB30.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0034937e8954fb30(regime);
                    bencher.iter(|| reference_0034937e8954fb30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69C33A9CD6CFC130.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69c33a9cd6cfc130(regime);
                    bencher.iter(|| native_69c33a9cd6cfc130(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69C33A9CD6CFC130.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69c33a9cd6cfc130(regime);
                    bencher.iter(|| rust_69c33a9cd6cfc130(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69C33A9CD6CFC130.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69c33a9cd6cfc130(regime);
                    bencher.iter(|| reference_69c33a9cd6cfc130(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34AEA0BF9BCE6CD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34aea0bf9bce6cd0(regime);
                    bencher.iter(|| native_34aea0bf9bce6cd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34AEA0BF9BCE6CD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34aea0bf9bce6cd0(regime);
                    bencher.iter(|| rust_34aea0bf9bce6cd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34AEA0BF9BCE6CD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34aea0bf9bce6cd0(regime);
                    bencher.iter(|| reference_34aea0bf9bce6cd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C61FFE1EA4CEDBCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c61ffe1ea4cedbcc(regime);
                    bencher.iter(|| native_c61ffe1ea4cedbcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C61FFE1EA4CEDBCC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c61ffe1ea4cedbcc(regime);
                    bencher.iter(|| rust_c61ffe1ea4cedbcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C61FFE1EA4CEDBCC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c61ffe1ea4cedbcc(regime);
                    bencher.iter(|| reference_c61ffe1ea4cedbcc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D309E13BA5EE69AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d309e13ba5ee69ac(regime);
                    bencher.iter(|| native_d309e13ba5ee69ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D309E13BA5EE69AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d309e13ba5ee69ac(regime);
                    bencher.iter(|| rust_d309e13ba5ee69ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D309E13BA5EE69AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d309e13ba5ee69ac(regime);
                    bencher.iter(|| reference_d309e13ba5ee69ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E25F172D0B2DD316.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e25f172d0b2dd316(regime);
                    bencher.iter(|| native_e25f172d0b2dd316(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E25F172D0B2DD316.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e25f172d0b2dd316(regime);
                    bencher.iter(|| rust_e25f172d0b2dd316(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E25F172D0B2DD316.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e25f172d0b2dd316(regime);
                    bencher.iter(|| reference_e25f172d0b2dd316(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6C51F80DB676580E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6c51f80db676580e(regime);
                    bencher.iter(|| native_6c51f80db676580e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C51F80DB676580E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c51f80db676580e(regime);
                    bencher.iter(|| rust_6c51f80db676580e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C51F80DB676580E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c51f80db676580e(regime);
                    bencher.iter(|| reference_6c51f80db676580e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A816C3A3D20FDE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a816c3a3d20fde1(regime);
                    bencher.iter(|| native_4a816c3a3d20fde1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A816C3A3D20FDE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a816c3a3d20fde1(regime);
                    bencher.iter(|| rust_4a816c3a3d20fde1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A816C3A3D20FDE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a816c3a3d20fde1(regime);
                    bencher.iter(|| reference_4a816c3a3d20fde1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB077D609A851910.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb077d609a851910(regime);
                    bencher.iter(|| native_eb077d609a851910(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB077D609A851910.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb077d609a851910(regime);
                    bencher.iter(|| rust_eb077d609a851910(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB077D609A851910.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb077d609a851910(regime);
                    bencher.iter(|| reference_eb077d609a851910(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FFE00B938EBB179E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ffe00b938ebb179e(regime);
                    bencher.iter(|| native_ffe00b938ebb179e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFE00B938EBB179E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffe00b938ebb179e(regime);
                    bencher.iter(|| rust_ffe00b938ebb179e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFE00B938EBB179E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffe00b938ebb179e(regime);
                    bencher.iter(|| reference_ffe00b938ebb179e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55A54CAC5282E5D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55a54cac5282e5d4(regime);
                    bencher.iter(|| native_55a54cac5282e5d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55A54CAC5282E5D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55a54cac5282e5d4(regime);
                    bencher.iter(|| rust_55a54cac5282e5d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55A54CAC5282E5D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55a54cac5282e5d4(regime);
                    bencher.iter(|| reference_55a54cac5282e5d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FB4FE08484E8E31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fb4fe08484e8e31(regime);
                    bencher.iter(|| native_8fb4fe08484e8e31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FB4FE08484E8E31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fb4fe08484e8e31(regime);
                    bencher.iter(|| rust_8fb4fe08484e8e31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FB4FE08484E8E31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fb4fe08484e8e31(regime);
                    bencher.iter(|| reference_8fb4fe08484e8e31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BEF82A7993A2EB84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bef82a7993a2eb84(regime);
                    bencher.iter(|| native_bef82a7993a2eb84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEF82A7993A2EB84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bef82a7993a2eb84(regime);
                    bencher.iter(|| rust_bef82a7993a2eb84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEF82A7993A2EB84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bef82a7993a2eb84(regime);
                    bencher.iter(|| reference_bef82a7993a2eb84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_769C473BFB3FB6E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_769c473bfb3fb6e8(regime);
                    bencher.iter(|| native_769c473bfb3fb6e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_769C473BFB3FB6E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_769c473bfb3fb6e8(regime);
                    bencher.iter(|| rust_769c473bfb3fb6e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_769C473BFB3FB6E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_769c473bfb3fb6e8(regime);
                    bencher.iter(|| reference_769c473bfb3fb6e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB93EF293CD5BDC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb93ef293cd5bdc6(regime);
                    bencher.iter(|| native_fb93ef293cd5bdc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB93EF293CD5BDC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb93ef293cd5bdc6(regime);
                    bencher.iter(|| rust_fb93ef293cd5bdc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB93EF293CD5BDC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb93ef293cd5bdc6(regime);
                    bencher.iter(|| reference_fb93ef293cd5bdc6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC796EAA586A4D20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec796eaa586a4d20(regime);
                    bencher.iter(|| native_ec796eaa586a4d20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC796EAA586A4D20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec796eaa586a4d20(regime);
                    bencher.iter(|| rust_ec796eaa586a4d20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC796EAA586A4D20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec796eaa586a4d20(regime);
                    bencher.iter(|| reference_ec796eaa586a4d20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2EBAF20542936C71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ebaf20542936c71(regime);
                    bencher.iter(|| native_2ebaf20542936c71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2EBAF20542936C71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ebaf20542936c71(regime);
                    bencher.iter(|| rust_2ebaf20542936c71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2EBAF20542936C71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ebaf20542936c71(regime);
                    bencher.iter(|| reference_2ebaf20542936c71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11F4D409281B2D8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11f4d409281b2d8c(regime);
                    bencher.iter(|| native_11f4d409281b2d8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11F4D409281B2D8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11f4d409281b2d8c(regime);
                    bencher.iter(|| rust_11f4d409281b2d8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11F4D409281B2D8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11f4d409281b2d8c(regime);
                    bencher.iter(|| reference_11f4d409281b2d8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8049D9D90019A2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8049d9d90019a2c(regime);
                    bencher.iter(|| native_b8049d9d90019a2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8049D9D90019A2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8049d9d90019a2c(regime);
                    bencher.iter(|| rust_b8049d9d90019a2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8049D9D90019A2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8049d9d90019a2c(regime);
                    bencher.iter(|| reference_b8049d9d90019a2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B02DBDA566DF8B13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b02dbda566df8b13(regime);
                    bencher.iter(|| native_b02dbda566df8b13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B02DBDA566DF8B13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b02dbda566df8b13(regime);
                    bencher.iter(|| rust_b02dbda566df8b13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B02DBDA566DF8B13.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b02dbda566df8b13(regime);
                    bencher.iter(|| reference_b02dbda566df8b13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B53F1C94A9C15D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b53f1c94a9c15d5(regime);
                    bencher.iter(|| native_5b53f1c94a9c15d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B53F1C94A9C15D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b53f1c94a9c15d5(regime);
                    bencher.iter(|| rust_5b53f1c94a9c15d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B53F1C94A9C15D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b53f1c94a9c15d5(regime);
                    bencher.iter(|| reference_5b53f1c94a9c15d5(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_814634D4772D818B , RUST_814634D4772D818B , REFERENCE_814634D4772D818B , NATIVE_968383B0A547DFC8 , RUST_968383B0A547DFC8 , REFERENCE_968383B0A547DFC8 , NATIVE_EB03E9609A81E7BD , RUST_EB03E9609A81E7BD , REFERENCE_EB03E9609A81E7BD , NATIVE_055623467333AB8F , RUST_055623467333AB8F , REFERENCE_055623467333AB8F , RUST_2648A15E81A40E54 , REFERENCE_2648A15E81A40E54 , NATIVE_3EF3F091D5AE6DF6 , RUST_3EF3F091D5AE6DF6 , REFERENCE_3EF3F091D5AE6DF6 , NATIVE_63811D5DADEEE819 , RUST_63811D5DADEEE819 , REFERENCE_63811D5DADEEE819 , NATIVE_8BDF4298D8FEC33D , RUST_8BDF4298D8FEC33D , REFERENCE_8BDF4298D8FEC33D , NATIVE_928CE1AD840E60DD , RUST_928CE1AD840E60DD , REFERENCE_928CE1AD840E60DD , NATIVE_A1B4DC2899B501DD , RUST_A1B4DC2899B501DD , REFERENCE_A1B4DC2899B501DD , NATIVE_DC3814A7B4DE3C1F , RUST_DC3814A7B4DE3C1F , REFERENCE_DC3814A7B4DE3C1F , NATIVE_0034937E8954FB30 , RUST_0034937E8954FB30 , REFERENCE_0034937E8954FB30 , NATIVE_69C33A9CD6CFC130 , RUST_69C33A9CD6CFC130 , REFERENCE_69C33A9CD6CFC130 , NATIVE_34AEA0BF9BCE6CD0 , RUST_34AEA0BF9BCE6CD0 , REFERENCE_34AEA0BF9BCE6CD0 , NATIVE_C61FFE1EA4CEDBCC , RUST_C61FFE1EA4CEDBCC , REFERENCE_C61FFE1EA4CEDBCC , NATIVE_D309E13BA5EE69AC , RUST_D309E13BA5EE69AC , REFERENCE_D309E13BA5EE69AC , NATIVE_E25F172D0B2DD316 , RUST_E25F172D0B2DD316 , REFERENCE_E25F172D0B2DD316 , NATIVE_6C51F80DB676580E , RUST_6C51F80DB676580E , REFERENCE_6C51F80DB676580E , NATIVE_4A816C3A3D20FDE1 , RUST_4A816C3A3D20FDE1 , REFERENCE_4A816C3A3D20FDE1 , NATIVE_EB077D609A851910 , RUST_EB077D609A851910 , REFERENCE_EB077D609A851910 , NATIVE_FFE00B938EBB179E , RUST_FFE00B938EBB179E , REFERENCE_FFE00B938EBB179E , NATIVE_55A54CAC5282E5D4 , RUST_55A54CAC5282E5D4 , REFERENCE_55A54CAC5282E5D4 , NATIVE_8FB4FE08484E8E31 , RUST_8FB4FE08484E8E31 , REFERENCE_8FB4FE08484E8E31 , NATIVE_BEF82A7993A2EB84 , RUST_BEF82A7993A2EB84 , REFERENCE_BEF82A7993A2EB84 , NATIVE_769C473BFB3FB6E8 , RUST_769C473BFB3FB6E8 , REFERENCE_769C473BFB3FB6E8 , NATIVE_FB93EF293CD5BDC6 , RUST_FB93EF293CD5BDC6 , REFERENCE_FB93EF293CD5BDC6 , NATIVE_EC796EAA586A4D20 , RUST_EC796EAA586A4D20 , REFERENCE_EC796EAA586A4D20 , NATIVE_2EBAF20542936C71 , RUST_2EBAF20542936C71 , REFERENCE_2EBAF20542936C71 , NATIVE_11F4D409281B2D8C , RUST_11F4D409281B2D8C , REFERENCE_11F4D409281B2D8C , NATIVE_B8049D9D90019A2C , RUST_B8049D9D90019A2C , REFERENCE_B8049D9D90019A2C , NATIVE_B02DBDA566DF8B13 , RUST_B02DBDA566DF8B13 , REFERENCE_B02DBDA566DF8B13 , NATIVE_5B53F1C94A9C15D5 , RUST_5B53F1C94A9C15D5 , REFERENCE_5B53F1C94A9C15D5] , } , } ,);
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
