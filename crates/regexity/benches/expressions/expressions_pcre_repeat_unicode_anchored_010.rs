//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_010";
regexity::regex!(Native0, "^\\s*(\\S+)\\s*=\\s*", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\s*(\\S+)\\s*=\\s*", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^\\s*([^(]+)\\s*\\(.*\\) called at (\\S+) line (\\d+)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^\\s*([^(]+)\\s*\\(.*\\) called at (\\S+) line (\\d+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\s*([^:]+):\\s+(.+)$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\s*([^:]+):\\s+(.+)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[\\s]*(.*)[\\s]*$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[\\s]*(.*)[\\s]*$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^\\s*(git-svn-id:)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^\\s*(git-svn-id:)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^\\s*(import)\\s+", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^\\s*(import)\\s+", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^\\s*(module)\\s+", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^\\s*(module)\\s+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^\\s*(require 0) called at (\\S+) line (\\d+)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^\\s*(require 0) called at (\\S+) line (\\d+)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[A-Za-zÄäÖöÜüß0-9_.@+-]*$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[A-Za-zÄäÖöÜüß0-9_.@+-]*$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\A[a-z\\d]*\\z", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\A[a-z\\d]*\\z", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[^0-9!<>,;?=+()@#\"°{}_$%:¤|]*$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[^0-9!<>,;?=+()@#\"°{}_$%:¤|]*$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[^!<>;?=+#\"°{}_$%]*$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[^!<>;?=+#\"°{}_$%]*$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^[\\x20\\x09\\x21-\\x7E\\x80-\\xFF]*$",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^[\\x20\\x09\\x21-\\x7E\\x80-\\xFF]*$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[^<>;={}]*$", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[^<>;={}]*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[^!<>?=+@{}_$%]*$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[^!<>?=+@{}_$%]*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[\\x09\\x20-\\x7E\\x80-\\xFF]*$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[\\x09\\x20-\\x7E\\x80-\\xFF]*$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[^!<>;?=+@#\"°{}_$%]*$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[^!<>;?=+@#\"°{}_$%]*$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^\\s*[`\"](.*?)[`\"]\\s+(.*?),?$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^\\s*[`\"](.*?)[`\"]\\s+(.*?),?$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^\\s*[a-zA-Z_][a-zA-Z0-9_\\-]*:", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\s*[a-zA-Z_][a-zA-Z0-9_\\-]*:", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[\\w\\s-]*[\\w-]+", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[\\w\\s-]*[\\w-]+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\s*\\**([ \\t])?", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\s*\\**([ \\t])?", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^.*\\r*\\n\\r*\\n", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^.*\\r*\\n\\r*\\n", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^\\s*[+-]?[0-9]+\\s*$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^\\s*[+-]?[0-9]+\\s*$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^\\s*-?(\\d+)$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^\\s*-?(\\d+)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^\\s*path\\: (.*.php)$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^\\s*path\\: (.*.php)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^.*@@(I|R|S):(.*)$", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^.*@@(I|R|S):(.*)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\\s*create table ([\\S]+)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\s*create table ([\\S]+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^\\s*\\[([^\\]]+)\\]", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^\\s*\\[([^\\]]+)\\]", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\A.*/authors/id/(.+)/[^/]+\\z", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\A.*/authors/id/(.+)/[^/]+\\z", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^\\s*\\[(.*?)\\]\\s+(.*?),?$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^\\s*\\[(.*?)\\]\\s+(.*?),?$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^\\s*<script>(.*?)<\\/script>\\s*$",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^\\s*<script>(.*?)<\\/script>\\s*$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^\\s*\\-(\\s*)(.+?)\\s*\\z", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^\\s*\\-(\\s*)(.+?)\\s*\\z", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12093usize,
        id: "c746245c6dfcd000",
        pattern: "^\\s*(\\S+)\\s*=\\s*",
        engine: "PCRE",
        url: "https://github.com/bitkeeper-scm/bitkeeper/blob/12b5202fbe406c311b62065223947243c37d39b6/src/fast-export.c",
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
        index: 12085usize,
        id: "96e7a3fa9e5f56d1",
        pattern: "^\\s*([^(]+)\\s*\\(.*\\) called at (\\S+) line (\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Root/Exception.pm",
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
        index: 12086usize,
        id: "e0d08606f80879f8",
        pattern: "^\\s*([^:]+):\\s+(.+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/provider/package/sun.rb",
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
        index: 11272usize,
        id: "76b812bb7c0c6232",
        pattern: "^[\\s]*(.*)[\\s]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/post.php",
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
        index: 12110usize,
        id: "a0e2c5c9004a5755",
        pattern: "^\\s*(git-svn-id:)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-svn.perl",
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
        index: 12113usize,
        id: "4f17e9d20af320dc",
        pattern: "^\\s*(import)\\s+",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vlang/vscode-vlang/blob/cd91c608ea6852ec2f258a3552d27d65f665f470/syntaxes/v.tmLanguage.json",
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
        index: 12117usize,
        id: "965ca2356bf565ad",
        pattern: "^\\s*(module)\\s+",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vlang/vscode-vlang/blob/cd91c608ea6852ec2f258a3552d27d65f665f470/syntaxes/v.tmLanguage.json",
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
        index: 12118usize,
        id: "8210ba92d2d5b25f",
        pattern: "^\\s*(require 0) called at (\\S+) line (\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Root/Exception.pm",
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
        index: 11214usize,
        id: "0a72d89e20f90896",
        pattern: "^[A-Za-zÄäÖöÜüß0-9_.@+-]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/UsersManager/Validators/Login.php",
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
        index: 7162usize,
        id: "29292287e5c7217c",
        pattern: "\\A[a-z\\d]*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/inflector/methods.rb",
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
        index: 11358usize,
        id: "303f509c91aa7340",
        pattern: "^[^0-9!<>,;?=+()@#\"°{}_$%:¤|]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/Core/Domain/OrderState/ValueObject/Name.php",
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
        index: 11320usize,
        id: "51b6dc21dd33eee3",
        pattern: "^[^!<>;?=+#\"°{}_$%]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11314usize,
        id: "5600c57addc882a1",
        pattern: "^[\\x20\\x09\\x21-\\x7E\\x80-\\xFF]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/guzzle/guzzle/blob/7b7b04a0f5a548bfe9ced4b56f5661deee229ac3/src/Auth/DigestAuth.php",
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
        index: 11368usize,
        id: "82f282a843e3a397",
        pattern: "^[^<>;={}]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11322usize,
        id: "88ac0aa6c67d2459",
        pattern: "^[^!<>?=+@{}_$%]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11308usize,
        id: "98cb4bb696b55f86",
        pattern: "^[\\x09\\x20-\\x7E\\x80-\\xFF]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/guzzle/guzzle/blob/7b7b04a0f5a548bfe9ced4b56f5661deee229ac3/src/Handler/HeaderProcessor.php",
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
        index: 11321usize,
        id: "f1be419472593051",
        pattern: "^[^!<>;?=+@#\"°{}_$%]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 12179usize,
        id: "71b8733e4ed411e3",
        pattern: "^\\s*[`\"](.*?)[`\"]\\s+(.*?),?$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/mysql/QueryBuilder.php",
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
        index: 12180usize,
        id: "51bd3e3a12ab63a7",
        pattern: "^\\s*[a-zA-Z_][a-zA-Z0-9_\\-]*:",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/barrettotte/vscode-ibmi-languages/blob/49a32800fb6dc5c6fb89349156e32320f6c978f3/syntaxes/mi.tmLanguage.json",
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
        index: 11302usize,
        id: "7e7ddae79a6d09d1",
        pattern: "^[\\w\\s-]*[\\w-]+",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/IdentifierQuoter.php",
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
        index: 12187usize,
        id: "a31a63bc71391a60",
        pattern: "^\\s*\\**([ \\t])?",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/Controller.php",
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
        index: 10396usize,
        id: "017dc5c1f098c1bd",
        pattern: "^.*\\r*\\n\\r*\\n",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/enigma/lib/enigma_engine.php",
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
        index: 12173usize,
        id: "9d5b1f30a7b3ec55",
        pattern: "^\\s*[+-]?[0-9]+\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/rest-api.php",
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
        index: 12125usize,
        id: "b630b39a1af49d96",
        pattern: "^\\s*-?(\\d+)$",
        engine: "Rust fancy-regex",
        url: "https://github.com/nushell/nushell/blob/cf5390edc58b54397b2461b083f3fbe4cecb9c56/crates/nu-command/src/strings/detect_type.rs#L488",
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
        index: 12242usize,
        id: "f21a3ee4445e6fa0",
        pattern: "^\\s*path\\: (.*.php)$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/print-ignored-errors-by-area.php",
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
        index: 10388usize,
        id: "3fc4953bd24be003",
        pattern: "^.*@@(I|R|S):(.*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/provider/package/nim.rb",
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
        index: 12220usize,
        id: "b780c23f43e6ee6d",
        pattern: "^\\s*create table ([\\S]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_install.php",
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
        index: 12203usize,
        id: "be2412aed5f81979",
        pattern: "^\\s*\\[([^\\]]+)\\]",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/TreeIO/newick.pm",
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
        index: 7061usize,
        id: "774105171a8f9b2d",
        pattern: "\\A.*/authors/id/(.+)/[^/]+\\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/Menlo-Legacy/lib/Menlo/CLI/Compat.pm",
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
        index: 12201usize,
        id: "16979b72cff102f3",
        pattern: "^\\s*\\[(.*?)\\]\\s+(.*?),?$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/cubrid/QueryBuilder.php",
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
        index: 12143usize,
        id: "40185dfb68a3a360",
        pattern: "^\\s*<script>(.*?)<\\/script>\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/View/Helper/HtmlHelper.php",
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
        index: 12192usize,
        id: "417aceb029d651e1",
        pattern: "^\\s*\\-(\\s*)(.+?)\\s*\\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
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
    fn setup_native_c746245c6dfcd000(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C746245C6DFCD000,
        GROUP_NAME,
        "count_pcre_s_s_s_s_c746245c6dfcd000"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c746245c6dfcd000)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c746245c6dfcd000)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c746245c6dfcd000)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c746245c6dfcd000)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c746245c6dfcd000)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c746245c6dfcd000)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c746245c6dfcd000)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c746245c6dfcd000)]
    #[bench::space_run(args = (8usize), setup = setup_native_c746245c6dfcd000)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c746245c6dfcd000)]
    #[bench::alternating(args = (10usize), setup = setup_native_c746245c6dfcd000)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c746245c6dfcd000)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c746245c6dfcd000)]
    fn native_c746245c6dfcd000(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c746245c6dfcd000"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c746245c6dfcd000(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C746245C6DFCD000,
        GROUP_NAME,
        "count_rust_s_s_s_s_c746245c6dfcd000"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c746245c6dfcd000)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c746245c6dfcd000)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c746245c6dfcd000)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c746245c6dfcd000)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c746245c6dfcd000)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c746245c6dfcd000)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c746245c6dfcd000)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c746245c6dfcd000)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c746245c6dfcd000)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c746245c6dfcd000)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c746245c6dfcd000)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c746245c6dfcd000)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c746245c6dfcd000)]
    fn rust_c746245c6dfcd000(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c746245c6dfcd000"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c746245c6dfcd000(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C746245C6DFCD000,
        GROUP_NAME,
        "count_rust_s_s_s_s_c746245c6dfcd000"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c746245c6dfcd000)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c746245c6dfcd000)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c746245c6dfcd000)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c746245c6dfcd000)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c746245c6dfcd000)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c746245c6dfcd000)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c746245c6dfcd000)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c746245c6dfcd000)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c746245c6dfcd000)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c746245c6dfcd000)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c746245c6dfcd000)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c746245c6dfcd000)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c746245c6dfcd000)]
    fn reference_c746245c6dfcd000(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c746245c6dfcd000"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96e7a3fa9e5f56d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96E7A3FA9E5F56D1,
        GROUP_NAME,
        "count_pcre_s_s_called_at_96e7a3fa9e5f56d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96e7a3fa9e5f56d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96e7a3fa9e5f56d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96e7a3fa9e5f56d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96e7a3fa9e5f56d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96e7a3fa9e5f56d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96e7a3fa9e5f56d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96e7a3fa9e5f56d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96e7a3fa9e5f56d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_96e7a3fa9e5f56d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96e7a3fa9e5f56d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_96e7a3fa9e5f56d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96e7a3fa9e5f56d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96e7a3fa9e5f56d1)]
    fn native_96e7a3fa9e5f56d1(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96e7a3fa9e5f56d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96e7a3fa9e5f56d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96E7A3FA9E5F56D1,
        GROUP_NAME,
        "count_rust_s_s_called_at_96e7a3fa9e5f56d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96e7a3fa9e5f56d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96e7a3fa9e5f56d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96e7a3fa9e5f56d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96e7a3fa9e5f56d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96e7a3fa9e5f56d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96e7a3fa9e5f56d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96e7a3fa9e5f56d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96e7a3fa9e5f56d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96e7a3fa9e5f56d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96e7a3fa9e5f56d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96e7a3fa9e5f56d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96e7a3fa9e5f56d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96e7a3fa9e5f56d1)]
    fn rust_96e7a3fa9e5f56d1(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96e7a3fa9e5f56d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96e7a3fa9e5f56d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96E7A3FA9E5F56D1,
        GROUP_NAME,
        "count_rust_s_s_called_at_96e7a3fa9e5f56d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96e7a3fa9e5f56d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96e7a3fa9e5f56d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96e7a3fa9e5f56d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96e7a3fa9e5f56d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96e7a3fa9e5f56d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96e7a3fa9e5f56d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96e7a3fa9e5f56d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96e7a3fa9e5f56d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96e7a3fa9e5f56d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96e7a3fa9e5f56d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96e7a3fa9e5f56d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96e7a3fa9e5f56d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96e7a3fa9e5f56d1)]
    fn reference_96e7a3fa9e5f56d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96e7a3fa9e5f56d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0d08606f80879f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E0D08606F80879F8, GROUP_NAME, "count_pcre_s_s_e0d08606f80879f8")]
    #[bench::empty(args = (0usize), setup = setup_native_e0d08606f80879f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0d08606f80879f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0d08606f80879f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0d08606f80879f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0d08606f80879f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0d08606f80879f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0d08606f80879f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0d08606f80879f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0d08606f80879f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0d08606f80879f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0d08606f80879f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0d08606f80879f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0d08606f80879f8)]
    fn native_e0d08606f80879f8(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0d08606f80879f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0d08606f80879f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E0D08606F80879F8, GROUP_NAME, "count_rust_s_s_e0d08606f80879f8")]
    #[bench::empty(args = (0usize), setup = setup_rust_e0d08606f80879f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0d08606f80879f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0d08606f80879f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0d08606f80879f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0d08606f80879f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0d08606f80879f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0d08606f80879f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0d08606f80879f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0d08606f80879f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0d08606f80879f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0d08606f80879f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0d08606f80879f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0d08606f80879f8)]
    fn rust_e0d08606f80879f8(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0d08606f80879f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0d08606f80879f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0D08606F80879F8,
        GROUP_NAME,
        "count_rust_s_s_e0d08606f80879f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0d08606f80879f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0d08606f80879f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0d08606f80879f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0d08606f80879f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0d08606f80879f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0d08606f80879f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0d08606f80879f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0d08606f80879f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0d08606f80879f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0d08606f80879f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0d08606f80879f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0d08606f80879f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0d08606f80879f8)]
    fn reference_e0d08606f80879f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0d08606f80879f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_76b812bb7c0c6232(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_76B812BB7C0C6232, GROUP_NAME, "count_pcre_s_s_76b812bb7c0c6232")]
    #[bench::empty(args = (0usize), setup = setup_native_76b812bb7c0c6232)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_76b812bb7c0c6232)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_76b812bb7c0c6232)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_76b812bb7c0c6232)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_76b812bb7c0c6232)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_76b812bb7c0c6232)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_76b812bb7c0c6232)]
    #[bench::zero_run(args = (7usize), setup = setup_native_76b812bb7c0c6232)]
    #[bench::space_run(args = (8usize), setup = setup_native_76b812bb7c0c6232)]
    #[bench::newline_run(args = (9usize), setup = setup_native_76b812bb7c0c6232)]
    #[bench::alternating(args = (10usize), setup = setup_native_76b812bb7c0c6232)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_76b812bb7c0c6232)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_76b812bb7c0c6232)]
    fn native_76b812bb7c0c6232(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_76b812bb7c0c6232"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76b812bb7c0c6232(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_76B812BB7C0C6232, GROUP_NAME, "count_rust_s_s_76b812bb7c0c6232")]
    #[bench::empty(args = (0usize), setup = setup_rust_76b812bb7c0c6232)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76b812bb7c0c6232)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76b812bb7c0c6232)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76b812bb7c0c6232)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76b812bb7c0c6232)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76b812bb7c0c6232)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76b812bb7c0c6232)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76b812bb7c0c6232)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76b812bb7c0c6232)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76b812bb7c0c6232)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76b812bb7c0c6232)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76b812bb7c0c6232)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76b812bb7c0c6232)]
    fn rust_76b812bb7c0c6232(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76b812bb7c0c6232"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76b812bb7c0c6232(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76B812BB7C0C6232,
        GROUP_NAME,
        "count_rust_s_s_76b812bb7c0c6232"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76b812bb7c0c6232)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76b812bb7c0c6232)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76b812bb7c0c6232)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76b812bb7c0c6232)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76b812bb7c0c6232)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76b812bb7c0c6232)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76b812bb7c0c6232)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76b812bb7c0c6232)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76b812bb7c0c6232)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76b812bb7c0c6232)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76b812bb7c0c6232)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76b812bb7c0c6232)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76b812bb7c0c6232)]
    fn reference_76b812bb7c0c6232(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76b812bb7c0c6232"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0e2c5c9004a5755(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0E2C5C9004A5755,
        GROUP_NAME,
        "count_rust_s_git_svn_id_a0e2c5c9004a5755"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0e2c5c9004a5755)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0e2c5c9004a5755)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0e2c5c9004a5755)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0e2c5c9004a5755)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0e2c5c9004a5755)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0e2c5c9004a5755)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0e2c5c9004a5755)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0e2c5c9004a5755)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0e2c5c9004a5755)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0e2c5c9004a5755)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0e2c5c9004a5755)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0e2c5c9004a5755)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0e2c5c9004a5755)]
    fn rust_a0e2c5c9004a5755(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0e2c5c9004a5755"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0e2c5c9004a5755(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0E2C5C9004A5755,
        GROUP_NAME,
        "count_rust_s_git_svn_id_a0e2c5c9004a5755"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0e2c5c9004a5755)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0e2c5c9004a5755)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0e2c5c9004a5755)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0e2c5c9004a5755)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0e2c5c9004a5755)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0e2c5c9004a5755)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0e2c5c9004a5755)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0e2c5c9004a5755)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0e2c5c9004a5755)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0e2c5c9004a5755)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0e2c5c9004a5755)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0e2c5c9004a5755)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0e2c5c9004a5755)]
    fn reference_a0e2c5c9004a5755(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0e2c5c9004a5755"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f17e9d20af320dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F17E9D20AF320DC,
        GROUP_NAME,
        "count_rust_s_import_s_4f17e9d20af320dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f17e9d20af320dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f17e9d20af320dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f17e9d20af320dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f17e9d20af320dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f17e9d20af320dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f17e9d20af320dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f17e9d20af320dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f17e9d20af320dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f17e9d20af320dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f17e9d20af320dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f17e9d20af320dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f17e9d20af320dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f17e9d20af320dc)]
    fn rust_4f17e9d20af320dc(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f17e9d20af320dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f17e9d20af320dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F17E9D20AF320DC,
        GROUP_NAME,
        "count_rust_s_import_s_4f17e9d20af320dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f17e9d20af320dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f17e9d20af320dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f17e9d20af320dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f17e9d20af320dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f17e9d20af320dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f17e9d20af320dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f17e9d20af320dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f17e9d20af320dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f17e9d20af320dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f17e9d20af320dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f17e9d20af320dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f17e9d20af320dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f17e9d20af320dc)]
    fn reference_4f17e9d20af320dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f17e9d20af320dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_965ca2356bf565ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_965CA2356BF565AD,
        GROUP_NAME,
        "count_rust_s_module_s_965ca2356bf565ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_965ca2356bf565ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_965ca2356bf565ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_965ca2356bf565ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_965ca2356bf565ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_965ca2356bf565ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_965ca2356bf565ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_965ca2356bf565ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_965ca2356bf565ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_965ca2356bf565ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_965ca2356bf565ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_965ca2356bf565ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_965ca2356bf565ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_965ca2356bf565ad)]
    fn rust_965ca2356bf565ad(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_965ca2356bf565ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_965ca2356bf565ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_965CA2356BF565AD,
        GROUP_NAME,
        "count_rust_s_module_s_965ca2356bf565ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_965ca2356bf565ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_965ca2356bf565ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_965ca2356bf565ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_965ca2356bf565ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_965ca2356bf565ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_965ca2356bf565ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_965ca2356bf565ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_965ca2356bf565ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_965ca2356bf565ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_965ca2356bf565ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_965ca2356bf565ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_965ca2356bf565ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_965ca2356bf565ad)]
    fn reference_965ca2356bf565ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_965ca2356bf565ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8210ba92d2d5b25f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8210BA92D2D5B25F,
        GROUP_NAME,
        "count_pcre_s_require_0_called_8210ba92d2d5b25f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8210ba92d2d5b25f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8210ba92d2d5b25f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8210ba92d2d5b25f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8210ba92d2d5b25f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8210ba92d2d5b25f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8210ba92d2d5b25f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8210ba92d2d5b25f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8210ba92d2d5b25f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8210ba92d2d5b25f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8210ba92d2d5b25f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8210ba92d2d5b25f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8210ba92d2d5b25f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8210ba92d2d5b25f)]
    fn native_8210ba92d2d5b25f(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8210ba92d2d5b25f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8210ba92d2d5b25f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8210BA92D2D5B25F,
        GROUP_NAME,
        "count_rust_s_require_0_called_8210ba92d2d5b25f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8210ba92d2d5b25f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8210ba92d2d5b25f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8210ba92d2d5b25f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8210ba92d2d5b25f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8210ba92d2d5b25f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8210ba92d2d5b25f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8210ba92d2d5b25f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8210ba92d2d5b25f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8210ba92d2d5b25f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8210ba92d2d5b25f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8210ba92d2d5b25f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8210ba92d2d5b25f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8210ba92d2d5b25f)]
    fn rust_8210ba92d2d5b25f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8210ba92d2d5b25f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8210ba92d2d5b25f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8210BA92D2D5B25F,
        GROUP_NAME,
        "count_rust_s_require_0_called_8210ba92d2d5b25f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8210ba92d2d5b25f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8210ba92d2d5b25f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8210ba92d2d5b25f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8210ba92d2d5b25f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8210ba92d2d5b25f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8210ba92d2d5b25f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8210ba92d2d5b25f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8210ba92d2d5b25f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8210ba92d2d5b25f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8210ba92d2d5b25f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8210ba92d2d5b25f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8210ba92d2d5b25f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8210ba92d2d5b25f)]
    fn reference_8210ba92d2d5b25f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8210ba92d2d5b25f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a72d89e20f90896(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A72D89E20F90896,
        GROUP_NAME,
        "count_pcre_a_za_z_0_0a72d89e20f90896"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a72d89e20f90896)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a72d89e20f90896)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a72d89e20f90896)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a72d89e20f90896)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a72d89e20f90896)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a72d89e20f90896)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a72d89e20f90896)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a72d89e20f90896)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a72d89e20f90896)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a72d89e20f90896)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a72d89e20f90896)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a72d89e20f90896)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a72d89e20f90896)]
    fn native_0a72d89e20f90896(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a72d89e20f90896"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a72d89e20f90896(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A72D89E20F90896,
        GROUP_NAME,
        "count_rust_a_za_z_0_0a72d89e20f90896"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a72d89e20f90896)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a72d89e20f90896)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a72d89e20f90896)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a72d89e20f90896)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a72d89e20f90896)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a72d89e20f90896)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a72d89e20f90896)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a72d89e20f90896)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a72d89e20f90896)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a72d89e20f90896)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a72d89e20f90896)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a72d89e20f90896)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a72d89e20f90896)]
    fn rust_0a72d89e20f90896(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a72d89e20f90896"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a72d89e20f90896(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A72D89E20F90896,
        GROUP_NAME,
        "count_rust_a_za_z_0_0a72d89e20f90896"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a72d89e20f90896)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a72d89e20f90896)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a72d89e20f90896)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a72d89e20f90896)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a72d89e20f90896)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a72d89e20f90896)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a72d89e20f90896)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a72d89e20f90896)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a72d89e20f90896)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a72d89e20f90896)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a72d89e20f90896)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a72d89e20f90896)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a72d89e20f90896)]
    fn reference_0a72d89e20f90896(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a72d89e20f90896"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29292287e5c7217c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29292287E5C7217C,
        GROUP_NAME,
        "count_rust_a_a_z_d_29292287e5c7217c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29292287e5c7217c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29292287e5c7217c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29292287e5c7217c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29292287e5c7217c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29292287e5c7217c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29292287e5c7217c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29292287e5c7217c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29292287e5c7217c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29292287e5c7217c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29292287e5c7217c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29292287e5c7217c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29292287e5c7217c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29292287e5c7217c)]
    fn rust_29292287e5c7217c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29292287e5c7217c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29292287e5c7217c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29292287E5C7217C,
        GROUP_NAME,
        "count_rust_a_a_z_d_29292287e5c7217c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29292287e5c7217c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29292287e5c7217c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29292287e5c7217c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29292287e5c7217c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29292287e5c7217c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29292287e5c7217c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29292287e5c7217c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29292287e5c7217c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29292287e5c7217c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29292287e5c7217c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29292287e5c7217c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29292287e5c7217c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29292287e5c7217c)]
    fn reference_29292287e5c7217c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29292287e5c7217c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_303f509c91aa7340(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_303F509C91AA7340, GROUP_NAME, "count_pcre_0_9_303f509c91aa7340")]
    #[bench::empty(args = (0usize), setup = setup_native_303f509c91aa7340)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_303f509c91aa7340)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_303f509c91aa7340)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_303f509c91aa7340)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_303f509c91aa7340)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_303f509c91aa7340)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_303f509c91aa7340)]
    #[bench::zero_run(args = (7usize), setup = setup_native_303f509c91aa7340)]
    #[bench::space_run(args = (8usize), setup = setup_native_303f509c91aa7340)]
    #[bench::newline_run(args = (9usize), setup = setup_native_303f509c91aa7340)]
    #[bench::alternating(args = (10usize), setup = setup_native_303f509c91aa7340)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_303f509c91aa7340)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_303f509c91aa7340)]
    fn native_303f509c91aa7340(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_303f509c91aa7340"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_303f509c91aa7340(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_303F509C91AA7340, GROUP_NAME, "count_rust_0_9_303f509c91aa7340")]
    #[bench::empty(args = (0usize), setup = setup_rust_303f509c91aa7340)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_303f509c91aa7340)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_303f509c91aa7340)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_303f509c91aa7340)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_303f509c91aa7340)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_303f509c91aa7340)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_303f509c91aa7340)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_303f509c91aa7340)]
    #[bench::space_run(args = (8usize), setup = setup_rust_303f509c91aa7340)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_303f509c91aa7340)]
    #[bench::alternating(args = (10usize), setup = setup_rust_303f509c91aa7340)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_303f509c91aa7340)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_303f509c91aa7340)]
    fn rust_303f509c91aa7340(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_303f509c91aa7340"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_303f509c91aa7340(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_303F509C91AA7340,
        GROUP_NAME,
        "count_rust_0_9_303f509c91aa7340"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_303f509c91aa7340)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_303f509c91aa7340)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_303f509c91aa7340)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_303f509c91aa7340)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_303f509c91aa7340)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_303f509c91aa7340)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_303f509c91aa7340)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_303f509c91aa7340)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_303f509c91aa7340)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_303f509c91aa7340)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_303f509c91aa7340)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_303f509c91aa7340)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_303f509c91aa7340)]
    fn reference_303f509c91aa7340(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_303f509c91aa7340"
        );
        std::hint::black_box(result)
    }
    fn setup_native_51b6dc21dd33eee3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_51B6DC21DD33EEE3,
        GROUP_NAME,
        "count_pcre_pattern_51b6dc21dd33eee3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_51b6dc21dd33eee3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_51b6dc21dd33eee3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_51b6dc21dd33eee3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_51b6dc21dd33eee3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_51b6dc21dd33eee3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_51b6dc21dd33eee3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_51b6dc21dd33eee3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_51b6dc21dd33eee3)]
    #[bench::space_run(args = (8usize), setup = setup_native_51b6dc21dd33eee3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_51b6dc21dd33eee3)]
    #[bench::alternating(args = (10usize), setup = setup_native_51b6dc21dd33eee3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_51b6dc21dd33eee3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_51b6dc21dd33eee3)]
    fn native_51b6dc21dd33eee3(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_51b6dc21dd33eee3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51b6dc21dd33eee3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51B6DC21DD33EEE3,
        GROUP_NAME,
        "count_rust_pattern_51b6dc21dd33eee3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51b6dc21dd33eee3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51b6dc21dd33eee3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51b6dc21dd33eee3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51b6dc21dd33eee3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51b6dc21dd33eee3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51b6dc21dd33eee3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51b6dc21dd33eee3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51b6dc21dd33eee3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51b6dc21dd33eee3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51b6dc21dd33eee3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51b6dc21dd33eee3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51b6dc21dd33eee3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51b6dc21dd33eee3)]
    fn rust_51b6dc21dd33eee3(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51b6dc21dd33eee3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51b6dc21dd33eee3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51B6DC21DD33EEE3,
        GROUP_NAME,
        "count_rust_pattern_51b6dc21dd33eee3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51b6dc21dd33eee3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51b6dc21dd33eee3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51b6dc21dd33eee3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51b6dc21dd33eee3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51b6dc21dd33eee3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51b6dc21dd33eee3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51b6dc21dd33eee3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51b6dc21dd33eee3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51b6dc21dd33eee3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51b6dc21dd33eee3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51b6dc21dd33eee3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51b6dc21dd33eee3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51b6dc21dd33eee3)]
    fn reference_51b6dc21dd33eee3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51b6dc21dd33eee3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5600c57addc882a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5600C57ADDC882A1,
        GROUP_NAME,
        "count_pcre_x20_x09_x21_x7e_5600c57addc882a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5600c57addc882a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5600c57addc882a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5600c57addc882a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5600c57addc882a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5600c57addc882a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5600c57addc882a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5600c57addc882a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5600c57addc882a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_5600c57addc882a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5600c57addc882a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_5600c57addc882a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5600c57addc882a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5600c57addc882a1)]
    fn native_5600c57addc882a1(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5600c57addc882a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5600c57addc882a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5600C57ADDC882A1,
        GROUP_NAME,
        "count_rust_x20_x09_x21_x7e_5600c57addc882a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5600c57addc882a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5600c57addc882a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5600c57addc882a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5600c57addc882a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5600c57addc882a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5600c57addc882a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5600c57addc882a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5600c57addc882a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5600c57addc882a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5600c57addc882a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5600c57addc882a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5600c57addc882a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5600c57addc882a1)]
    fn rust_5600c57addc882a1(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5600c57addc882a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5600c57addc882a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5600C57ADDC882A1,
        GROUP_NAME,
        "count_rust_x20_x09_x21_x7e_5600c57addc882a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5600c57addc882a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5600c57addc882a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5600c57addc882a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5600c57addc882a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5600c57addc882a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5600c57addc882a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5600c57addc882a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5600c57addc882a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5600c57addc882a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5600c57addc882a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5600c57addc882a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5600c57addc882a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5600c57addc882a1)]
    fn reference_5600c57addc882a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5600c57addc882a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_82f282a843e3a397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_82F282A843E3A397,
        GROUP_NAME,
        "count_pcre_pattern_82f282a843e3a397"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_82f282a843e3a397)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_82f282a843e3a397)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_82f282a843e3a397)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_82f282a843e3a397)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_82f282a843e3a397)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_82f282a843e3a397)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_82f282a843e3a397)]
    #[bench::zero_run(args = (7usize), setup = setup_native_82f282a843e3a397)]
    #[bench::space_run(args = (8usize), setup = setup_native_82f282a843e3a397)]
    #[bench::newline_run(args = (9usize), setup = setup_native_82f282a843e3a397)]
    #[bench::alternating(args = (10usize), setup = setup_native_82f282a843e3a397)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_82f282a843e3a397)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_82f282a843e3a397)]
    fn native_82f282a843e3a397(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_82f282a843e3a397"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82f282a843e3a397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82F282A843E3A397,
        GROUP_NAME,
        "count_rust_pattern_82f282a843e3a397"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82f282a843e3a397)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82f282a843e3a397)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82f282a843e3a397)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82f282a843e3a397)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82f282a843e3a397)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82f282a843e3a397)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82f282a843e3a397)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82f282a843e3a397)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82f282a843e3a397)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82f282a843e3a397)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82f282a843e3a397)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82f282a843e3a397)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82f282a843e3a397)]
    fn rust_82f282a843e3a397(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82f282a843e3a397"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82f282a843e3a397(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82F282A843E3A397,
        GROUP_NAME,
        "count_rust_pattern_82f282a843e3a397"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82f282a843e3a397)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82f282a843e3a397)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82f282a843e3a397)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82f282a843e3a397)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82f282a843e3a397)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82f282a843e3a397)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82f282a843e3a397)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82f282a843e3a397)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82f282a843e3a397)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82f282a843e3a397)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82f282a843e3a397)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82f282a843e3a397)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82f282a843e3a397)]
    fn reference_82f282a843e3a397(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82f282a843e3a397"
        );
        std::hint::black_box(result)
    }
    fn setup_native_88ac0aa6c67d2459(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_88AC0AA6C67D2459,
        GROUP_NAME,
        "count_pcre_pattern_88ac0aa6c67d2459"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_88ac0aa6c67d2459)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_88ac0aa6c67d2459)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_88ac0aa6c67d2459)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_88ac0aa6c67d2459)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_88ac0aa6c67d2459)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_88ac0aa6c67d2459)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_88ac0aa6c67d2459)]
    #[bench::zero_run(args = (7usize), setup = setup_native_88ac0aa6c67d2459)]
    #[bench::space_run(args = (8usize), setup = setup_native_88ac0aa6c67d2459)]
    #[bench::newline_run(args = (9usize), setup = setup_native_88ac0aa6c67d2459)]
    #[bench::alternating(args = (10usize), setup = setup_native_88ac0aa6c67d2459)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_88ac0aa6c67d2459)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_88ac0aa6c67d2459)]
    fn native_88ac0aa6c67d2459(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_88ac0aa6c67d2459"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88ac0aa6c67d2459(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88AC0AA6C67D2459,
        GROUP_NAME,
        "count_rust_pattern_88ac0aa6c67d2459"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88ac0aa6c67d2459)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88ac0aa6c67d2459)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88ac0aa6c67d2459)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88ac0aa6c67d2459)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88ac0aa6c67d2459)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88ac0aa6c67d2459)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88ac0aa6c67d2459)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88ac0aa6c67d2459)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88ac0aa6c67d2459)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88ac0aa6c67d2459)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88ac0aa6c67d2459)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88ac0aa6c67d2459)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88ac0aa6c67d2459)]
    fn rust_88ac0aa6c67d2459(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88ac0aa6c67d2459"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88ac0aa6c67d2459(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88AC0AA6C67D2459,
        GROUP_NAME,
        "count_rust_pattern_88ac0aa6c67d2459"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88ac0aa6c67d2459)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88ac0aa6c67d2459)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88ac0aa6c67d2459)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88ac0aa6c67d2459)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88ac0aa6c67d2459)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88ac0aa6c67d2459)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88ac0aa6c67d2459)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88ac0aa6c67d2459)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88ac0aa6c67d2459)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88ac0aa6c67d2459)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88ac0aa6c67d2459)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88ac0aa6c67d2459)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88ac0aa6c67d2459)]
    fn reference_88ac0aa6c67d2459(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88ac0aa6c67d2459"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98cb4bb696b55f86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98CB4BB696B55F86,
        GROUP_NAME,
        "count_pcre_x09_x20_x7e_x80_98cb4bb696b55f86"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98cb4bb696b55f86)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98cb4bb696b55f86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98cb4bb696b55f86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98cb4bb696b55f86)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98cb4bb696b55f86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98cb4bb696b55f86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98cb4bb696b55f86)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98cb4bb696b55f86)]
    #[bench::space_run(args = (8usize), setup = setup_native_98cb4bb696b55f86)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98cb4bb696b55f86)]
    #[bench::alternating(args = (10usize), setup = setup_native_98cb4bb696b55f86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98cb4bb696b55f86)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98cb4bb696b55f86)]
    fn native_98cb4bb696b55f86(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98cb4bb696b55f86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98cb4bb696b55f86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98CB4BB696B55F86,
        GROUP_NAME,
        "count_rust_x09_x20_x7e_x80_98cb4bb696b55f86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98cb4bb696b55f86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98cb4bb696b55f86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98cb4bb696b55f86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98cb4bb696b55f86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98cb4bb696b55f86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98cb4bb696b55f86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98cb4bb696b55f86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98cb4bb696b55f86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98cb4bb696b55f86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98cb4bb696b55f86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98cb4bb696b55f86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98cb4bb696b55f86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98cb4bb696b55f86)]
    fn rust_98cb4bb696b55f86(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98cb4bb696b55f86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98cb4bb696b55f86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98CB4BB696B55F86,
        GROUP_NAME,
        "count_rust_x09_x20_x7e_x80_98cb4bb696b55f86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98cb4bb696b55f86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98cb4bb696b55f86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98cb4bb696b55f86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98cb4bb696b55f86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98cb4bb696b55f86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98cb4bb696b55f86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98cb4bb696b55f86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98cb4bb696b55f86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98cb4bb696b55f86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98cb4bb696b55f86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98cb4bb696b55f86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98cb4bb696b55f86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98cb4bb696b55f86)]
    fn reference_98cb4bb696b55f86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98cb4bb696b55f86"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1be419472593051(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1BE419472593051,
        GROUP_NAME,
        "count_pcre_pattern_f1be419472593051"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1be419472593051)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1be419472593051)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1be419472593051)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1be419472593051)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1be419472593051)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1be419472593051)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1be419472593051)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1be419472593051)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1be419472593051)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1be419472593051)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1be419472593051)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1be419472593051)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1be419472593051)]
    fn native_f1be419472593051(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1be419472593051"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1be419472593051(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1BE419472593051,
        GROUP_NAME,
        "count_rust_pattern_f1be419472593051"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1be419472593051)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1be419472593051)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1be419472593051)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1be419472593051)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1be419472593051)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1be419472593051)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1be419472593051)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1be419472593051)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1be419472593051)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1be419472593051)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1be419472593051)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1be419472593051)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1be419472593051)]
    fn rust_f1be419472593051(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1be419472593051"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1be419472593051(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1BE419472593051,
        GROUP_NAME,
        "count_rust_pattern_f1be419472593051"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1be419472593051)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1be419472593051)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1be419472593051)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1be419472593051)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1be419472593051)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1be419472593051)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1be419472593051)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1be419472593051)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1be419472593051)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1be419472593051)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1be419472593051)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1be419472593051)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1be419472593051)]
    fn reference_f1be419472593051(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1be419472593051"
        );
        std::hint::black_box(result)
    }
    fn setup_native_71b8733e4ed411e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_71B8733E4ED411E3, GROUP_NAME, "count_pcre_s_s_71b8733e4ed411e3")]
    #[bench::empty(args = (0usize), setup = setup_native_71b8733e4ed411e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_71b8733e4ed411e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_71b8733e4ed411e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_71b8733e4ed411e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_71b8733e4ed411e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_71b8733e4ed411e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_71b8733e4ed411e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_71b8733e4ed411e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_71b8733e4ed411e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_71b8733e4ed411e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_71b8733e4ed411e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_71b8733e4ed411e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_71b8733e4ed411e3)]
    fn native_71b8733e4ed411e3(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_71b8733e4ed411e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71b8733e4ed411e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_71B8733E4ED411E3, GROUP_NAME, "count_rust_s_s_71b8733e4ed411e3")]
    #[bench::empty(args = (0usize), setup = setup_rust_71b8733e4ed411e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71b8733e4ed411e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71b8733e4ed411e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71b8733e4ed411e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71b8733e4ed411e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71b8733e4ed411e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71b8733e4ed411e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71b8733e4ed411e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71b8733e4ed411e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71b8733e4ed411e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71b8733e4ed411e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71b8733e4ed411e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71b8733e4ed411e3)]
    fn rust_71b8733e4ed411e3(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71b8733e4ed411e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71b8733e4ed411e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71B8733E4ED411E3,
        GROUP_NAME,
        "count_rust_s_s_71b8733e4ed411e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71b8733e4ed411e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71b8733e4ed411e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71b8733e4ed411e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71b8733e4ed411e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71b8733e4ed411e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71b8733e4ed411e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71b8733e4ed411e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71b8733e4ed411e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71b8733e4ed411e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71b8733e4ed411e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71b8733e4ed411e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71b8733e4ed411e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71b8733e4ed411e3)]
    fn reference_71b8733e4ed411e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71b8733e4ed411e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51bd3e3a12ab63a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51BD3E3A12AB63A7,
        GROUP_NAME,
        "count_rust_s_a_za_z_51bd3e3a12ab63a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51bd3e3a12ab63a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51bd3e3a12ab63a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51bd3e3a12ab63a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51bd3e3a12ab63a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51bd3e3a12ab63a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51bd3e3a12ab63a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51bd3e3a12ab63a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51bd3e3a12ab63a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51bd3e3a12ab63a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51bd3e3a12ab63a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51bd3e3a12ab63a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51bd3e3a12ab63a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51bd3e3a12ab63a7)]
    fn rust_51bd3e3a12ab63a7(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51bd3e3a12ab63a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51bd3e3a12ab63a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51BD3E3A12AB63A7,
        GROUP_NAME,
        "count_rust_s_a_za_z_51bd3e3a12ab63a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51bd3e3a12ab63a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51bd3e3a12ab63a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51bd3e3a12ab63a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51bd3e3a12ab63a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51bd3e3a12ab63a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51bd3e3a12ab63a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51bd3e3a12ab63a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51bd3e3a12ab63a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51bd3e3a12ab63a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51bd3e3a12ab63a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51bd3e3a12ab63a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51bd3e3a12ab63a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51bd3e3a12ab63a7)]
    fn reference_51bd3e3a12ab63a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51bd3e3a12ab63a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e7ddae79a6d09d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7E7DDAE79A6D09D1, GROUP_NAME, "count_rust_w_s_w_7e7ddae79a6d09d1")]
    #[bench::empty(args = (0usize), setup = setup_rust_7e7ddae79a6d09d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e7ddae79a6d09d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e7ddae79a6d09d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e7ddae79a6d09d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e7ddae79a6d09d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e7ddae79a6d09d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e7ddae79a6d09d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e7ddae79a6d09d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e7ddae79a6d09d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e7ddae79a6d09d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e7ddae79a6d09d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e7ddae79a6d09d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e7ddae79a6d09d1)]
    fn rust_7e7ddae79a6d09d1(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e7ddae79a6d09d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e7ddae79a6d09d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E7DDAE79A6D09D1,
        GROUP_NAME,
        "count_rust_w_s_w_7e7ddae79a6d09d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e7ddae79a6d09d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e7ddae79a6d09d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e7ddae79a6d09d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e7ddae79a6d09d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e7ddae79a6d09d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e7ddae79a6d09d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e7ddae79a6d09d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e7ddae79a6d09d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e7ddae79a6d09d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e7ddae79a6d09d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e7ddae79a6d09d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e7ddae79a6d09d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e7ddae79a6d09d1)]
    fn reference_7e7ddae79a6d09d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e7ddae79a6d09d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a31a63bc71391a60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A31A63BC71391A60, GROUP_NAME, "count_rust_s_t_a31a63bc71391a60")]
    #[bench::empty(args = (0usize), setup = setup_rust_a31a63bc71391a60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a31a63bc71391a60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a31a63bc71391a60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a31a63bc71391a60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a31a63bc71391a60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a31a63bc71391a60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a31a63bc71391a60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a31a63bc71391a60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a31a63bc71391a60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a31a63bc71391a60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a31a63bc71391a60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a31a63bc71391a60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a31a63bc71391a60)]
    fn rust_a31a63bc71391a60(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a31a63bc71391a60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a31a63bc71391a60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A31A63BC71391A60,
        GROUP_NAME,
        "count_rust_s_t_a31a63bc71391a60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a31a63bc71391a60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a31a63bc71391a60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a31a63bc71391a60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a31a63bc71391a60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a31a63bc71391a60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a31a63bc71391a60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a31a63bc71391a60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a31a63bc71391a60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a31a63bc71391a60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a31a63bc71391a60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a31a63bc71391a60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a31a63bc71391a60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a31a63bc71391a60)]
    fn reference_a31a63bc71391a60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a31a63bc71391a60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_017dc5c1f098c1bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_017DC5C1F098C1BD,
        GROUP_NAME,
        "count_rust_r_n_r_n_017dc5c1f098c1bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_017dc5c1f098c1bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_017dc5c1f098c1bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_017dc5c1f098c1bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_017dc5c1f098c1bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_017dc5c1f098c1bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_017dc5c1f098c1bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_017dc5c1f098c1bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_017dc5c1f098c1bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_017dc5c1f098c1bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_017dc5c1f098c1bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_017dc5c1f098c1bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_017dc5c1f098c1bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_017dc5c1f098c1bd)]
    fn rust_017dc5c1f098c1bd(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_017dc5c1f098c1bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_017dc5c1f098c1bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_017DC5C1F098C1BD,
        GROUP_NAME,
        "count_rust_r_n_r_n_017dc5c1f098c1bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_017dc5c1f098c1bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_017dc5c1f098c1bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_017dc5c1f098c1bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_017dc5c1f098c1bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_017dc5c1f098c1bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_017dc5c1f098c1bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_017dc5c1f098c1bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_017dc5c1f098c1bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_017dc5c1f098c1bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_017dc5c1f098c1bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_017dc5c1f098c1bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_017dc5c1f098c1bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_017dc5c1f098c1bd)]
    fn reference_017dc5c1f098c1bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_017dc5c1f098c1bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d5b1f30a7b3ec55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D5B1F30A7B3EC55,
        GROUP_NAME,
        "count_pcre_s_0_9_s_9d5b1f30a7b3ec55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d5b1f30a7b3ec55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d5b1f30a7b3ec55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d5b1f30a7b3ec55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d5b1f30a7b3ec55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d5b1f30a7b3ec55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d5b1f30a7b3ec55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d5b1f30a7b3ec55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d5b1f30a7b3ec55)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d5b1f30a7b3ec55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d5b1f30a7b3ec55)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d5b1f30a7b3ec55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d5b1f30a7b3ec55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d5b1f30a7b3ec55)]
    fn native_9d5b1f30a7b3ec55(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d5b1f30a7b3ec55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d5b1f30a7b3ec55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D5B1F30A7B3EC55,
        GROUP_NAME,
        "count_rust_s_0_9_s_9d5b1f30a7b3ec55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d5b1f30a7b3ec55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d5b1f30a7b3ec55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d5b1f30a7b3ec55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d5b1f30a7b3ec55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d5b1f30a7b3ec55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d5b1f30a7b3ec55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d5b1f30a7b3ec55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d5b1f30a7b3ec55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d5b1f30a7b3ec55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d5b1f30a7b3ec55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d5b1f30a7b3ec55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d5b1f30a7b3ec55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d5b1f30a7b3ec55)]
    fn rust_9d5b1f30a7b3ec55(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d5b1f30a7b3ec55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d5b1f30a7b3ec55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D5B1F30A7B3EC55,
        GROUP_NAME,
        "count_rust_s_0_9_s_9d5b1f30a7b3ec55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d5b1f30a7b3ec55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d5b1f30a7b3ec55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d5b1f30a7b3ec55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d5b1f30a7b3ec55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d5b1f30a7b3ec55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d5b1f30a7b3ec55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d5b1f30a7b3ec55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d5b1f30a7b3ec55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d5b1f30a7b3ec55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d5b1f30a7b3ec55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d5b1f30a7b3ec55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d5b1f30a7b3ec55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d5b1f30a7b3ec55)]
    fn reference_9d5b1f30a7b3ec55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d5b1f30a7b3ec55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b630b39a1af49d96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B630B39A1AF49D96, GROUP_NAME, "count_pcre_s_d_b630b39a1af49d96")]
    #[bench::empty(args = (0usize), setup = setup_native_b630b39a1af49d96)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b630b39a1af49d96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b630b39a1af49d96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b630b39a1af49d96)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b630b39a1af49d96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b630b39a1af49d96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b630b39a1af49d96)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b630b39a1af49d96)]
    #[bench::space_run(args = (8usize), setup = setup_native_b630b39a1af49d96)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b630b39a1af49d96)]
    #[bench::alternating(args = (10usize), setup = setup_native_b630b39a1af49d96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b630b39a1af49d96)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b630b39a1af49d96)]
    fn native_b630b39a1af49d96(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b630b39a1af49d96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b630b39a1af49d96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B630B39A1AF49D96, GROUP_NAME, "count_rust_s_d_b630b39a1af49d96")]
    #[bench::empty(args = (0usize), setup = setup_rust_b630b39a1af49d96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b630b39a1af49d96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b630b39a1af49d96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b630b39a1af49d96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b630b39a1af49d96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b630b39a1af49d96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b630b39a1af49d96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b630b39a1af49d96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b630b39a1af49d96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b630b39a1af49d96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b630b39a1af49d96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b630b39a1af49d96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b630b39a1af49d96)]
    fn rust_b630b39a1af49d96(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b630b39a1af49d96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b630b39a1af49d96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B630B39A1AF49D96,
        GROUP_NAME,
        "count_rust_s_d_b630b39a1af49d96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b630b39a1af49d96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b630b39a1af49d96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b630b39a1af49d96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b630b39a1af49d96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b630b39a1af49d96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b630b39a1af49d96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b630b39a1af49d96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b630b39a1af49d96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b630b39a1af49d96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b630b39a1af49d96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b630b39a1af49d96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b630b39a1af49d96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b630b39a1af49d96)]
    fn reference_b630b39a1af49d96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b630b39a1af49d96"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f21a3ee4445e6fa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F21A3EE4445E6FA0,
        GROUP_NAME,
        "count_pcre_s_path_php_f21a3ee4445e6fa0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f21a3ee4445e6fa0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f21a3ee4445e6fa0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f21a3ee4445e6fa0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f21a3ee4445e6fa0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f21a3ee4445e6fa0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f21a3ee4445e6fa0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f21a3ee4445e6fa0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f21a3ee4445e6fa0)]
    #[bench::space_run(args = (8usize), setup = setup_native_f21a3ee4445e6fa0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f21a3ee4445e6fa0)]
    #[bench::alternating(args = (10usize), setup = setup_native_f21a3ee4445e6fa0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f21a3ee4445e6fa0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f21a3ee4445e6fa0)]
    fn native_f21a3ee4445e6fa0(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f21a3ee4445e6fa0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f21a3ee4445e6fa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F21A3EE4445E6FA0,
        GROUP_NAME,
        "count_rust_s_path_php_f21a3ee4445e6fa0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f21a3ee4445e6fa0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f21a3ee4445e6fa0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f21a3ee4445e6fa0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f21a3ee4445e6fa0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f21a3ee4445e6fa0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f21a3ee4445e6fa0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f21a3ee4445e6fa0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f21a3ee4445e6fa0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f21a3ee4445e6fa0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f21a3ee4445e6fa0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f21a3ee4445e6fa0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f21a3ee4445e6fa0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f21a3ee4445e6fa0)]
    fn rust_f21a3ee4445e6fa0(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f21a3ee4445e6fa0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f21a3ee4445e6fa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F21A3EE4445E6FA0,
        GROUP_NAME,
        "count_rust_s_path_php_f21a3ee4445e6fa0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f21a3ee4445e6fa0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f21a3ee4445e6fa0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f21a3ee4445e6fa0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f21a3ee4445e6fa0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f21a3ee4445e6fa0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f21a3ee4445e6fa0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f21a3ee4445e6fa0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f21a3ee4445e6fa0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f21a3ee4445e6fa0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f21a3ee4445e6fa0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f21a3ee4445e6fa0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f21a3ee4445e6fa0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f21a3ee4445e6fa0)]
    fn reference_f21a3ee4445e6fa0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f21a3ee4445e6fa0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3fc4953bd24be003(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3FC4953BD24BE003,
        GROUP_NAME,
        "count_pcre_i_r_s_3fc4953bd24be003"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3fc4953bd24be003)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3fc4953bd24be003)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3fc4953bd24be003)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3fc4953bd24be003)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3fc4953bd24be003)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3fc4953bd24be003)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3fc4953bd24be003)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3fc4953bd24be003)]
    #[bench::space_run(args = (8usize), setup = setup_native_3fc4953bd24be003)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3fc4953bd24be003)]
    #[bench::alternating(args = (10usize), setup = setup_native_3fc4953bd24be003)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3fc4953bd24be003)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3fc4953bd24be003)]
    fn native_3fc4953bd24be003(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3fc4953bd24be003"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fc4953bd24be003(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3FC4953BD24BE003, GROUP_NAME, "count_rust_i_r_s_3fc4953bd24be003")]
    #[bench::empty(args = (0usize), setup = setup_rust_3fc4953bd24be003)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fc4953bd24be003)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fc4953bd24be003)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fc4953bd24be003)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fc4953bd24be003)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fc4953bd24be003)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fc4953bd24be003)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fc4953bd24be003)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fc4953bd24be003)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fc4953bd24be003)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fc4953bd24be003)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fc4953bd24be003)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fc4953bd24be003)]
    fn rust_3fc4953bd24be003(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fc4953bd24be003"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fc4953bd24be003(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FC4953BD24BE003,
        GROUP_NAME,
        "count_rust_i_r_s_3fc4953bd24be003"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fc4953bd24be003)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fc4953bd24be003)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fc4953bd24be003)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fc4953bd24be003)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fc4953bd24be003)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fc4953bd24be003)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fc4953bd24be003)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fc4953bd24be003)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fc4953bd24be003)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fc4953bd24be003)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fc4953bd24be003)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fc4953bd24be003)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fc4953bd24be003)]
    fn reference_3fc4953bd24be003(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fc4953bd24be003"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b780c23f43e6ee6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B780C23F43E6EE6D,
        GROUP_NAME,
        "count_pcre_s_create_table_s_b780c23f43e6ee6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b780c23f43e6ee6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b780c23f43e6ee6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b780c23f43e6ee6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b780c23f43e6ee6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b780c23f43e6ee6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b780c23f43e6ee6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b780c23f43e6ee6d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b780c23f43e6ee6d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b780c23f43e6ee6d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b780c23f43e6ee6d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b780c23f43e6ee6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b780c23f43e6ee6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b780c23f43e6ee6d)]
    fn native_b780c23f43e6ee6d(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b780c23f43e6ee6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b780c23f43e6ee6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B780C23F43E6EE6D,
        GROUP_NAME,
        "count_rust_s_create_table_s_b780c23f43e6ee6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b780c23f43e6ee6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b780c23f43e6ee6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b780c23f43e6ee6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b780c23f43e6ee6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b780c23f43e6ee6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b780c23f43e6ee6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b780c23f43e6ee6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b780c23f43e6ee6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b780c23f43e6ee6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b780c23f43e6ee6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b780c23f43e6ee6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b780c23f43e6ee6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b780c23f43e6ee6d)]
    fn rust_b780c23f43e6ee6d(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b780c23f43e6ee6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b780c23f43e6ee6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B780C23F43E6EE6D,
        GROUP_NAME,
        "count_rust_s_create_table_s_b780c23f43e6ee6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b780c23f43e6ee6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b780c23f43e6ee6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b780c23f43e6ee6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b780c23f43e6ee6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b780c23f43e6ee6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b780c23f43e6ee6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b780c23f43e6ee6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b780c23f43e6ee6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b780c23f43e6ee6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b780c23f43e6ee6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b780c23f43e6ee6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b780c23f43e6ee6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b780c23f43e6ee6d)]
    fn reference_b780c23f43e6ee6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b780c23f43e6ee6d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be2412aed5f81979(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_BE2412AED5F81979, GROUP_NAME, "count_pcre_s_be2412aed5f81979")]
    #[bench::empty(args = (0usize), setup = setup_native_be2412aed5f81979)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be2412aed5f81979)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be2412aed5f81979)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be2412aed5f81979)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be2412aed5f81979)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be2412aed5f81979)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be2412aed5f81979)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be2412aed5f81979)]
    #[bench::space_run(args = (8usize), setup = setup_native_be2412aed5f81979)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be2412aed5f81979)]
    #[bench::alternating(args = (10usize), setup = setup_native_be2412aed5f81979)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be2412aed5f81979)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be2412aed5f81979)]
    fn native_be2412aed5f81979(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be2412aed5f81979"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be2412aed5f81979(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BE2412AED5F81979, GROUP_NAME, "count_rust_s_be2412aed5f81979")]
    #[bench::empty(args = (0usize), setup = setup_rust_be2412aed5f81979)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be2412aed5f81979)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be2412aed5f81979)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be2412aed5f81979)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be2412aed5f81979)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be2412aed5f81979)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be2412aed5f81979)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be2412aed5f81979)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be2412aed5f81979)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be2412aed5f81979)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be2412aed5f81979)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be2412aed5f81979)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be2412aed5f81979)]
    fn rust_be2412aed5f81979(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be2412aed5f81979"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be2412aed5f81979(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE2412AED5F81979,
        GROUP_NAME,
        "count_rust_s_be2412aed5f81979"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be2412aed5f81979)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be2412aed5f81979)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be2412aed5f81979)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be2412aed5f81979)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be2412aed5f81979)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be2412aed5f81979)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be2412aed5f81979)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be2412aed5f81979)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be2412aed5f81979)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be2412aed5f81979)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be2412aed5f81979)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be2412aed5f81979)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be2412aed5f81979)]
    fn reference_be2412aed5f81979(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be2412aed5f81979"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_774105171a8f9b2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_774105171A8F9B2D,
        GROUP_NAME,
        "count_rust_a_authors_id_z_774105171a8f9b2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_774105171a8f9b2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_774105171a8f9b2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_774105171a8f9b2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_774105171a8f9b2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_774105171a8f9b2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_774105171a8f9b2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_774105171a8f9b2d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_774105171a8f9b2d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_774105171a8f9b2d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_774105171a8f9b2d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_774105171a8f9b2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_774105171a8f9b2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_774105171a8f9b2d)]
    fn rust_774105171a8f9b2d(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_774105171a8f9b2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_774105171a8f9b2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_774105171A8F9B2D,
        GROUP_NAME,
        "count_rust_a_authors_id_z_774105171a8f9b2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_774105171a8f9b2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_774105171a8f9b2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_774105171a8f9b2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_774105171a8f9b2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_774105171a8f9b2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_774105171a8f9b2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_774105171a8f9b2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_774105171a8f9b2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_774105171a8f9b2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_774105171a8f9b2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_774105171a8f9b2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_774105171a8f9b2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_774105171a8f9b2d)]
    fn reference_774105171a8f9b2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_774105171a8f9b2d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_16979b72cff102f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_16979B72CFF102F3, GROUP_NAME, "count_pcre_s_s_16979b72cff102f3")]
    #[bench::empty(args = (0usize), setup = setup_native_16979b72cff102f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_16979b72cff102f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_16979b72cff102f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_16979b72cff102f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_16979b72cff102f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_16979b72cff102f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_16979b72cff102f3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_16979b72cff102f3)]
    #[bench::space_run(args = (8usize), setup = setup_native_16979b72cff102f3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_16979b72cff102f3)]
    #[bench::alternating(args = (10usize), setup = setup_native_16979b72cff102f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_16979b72cff102f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_16979b72cff102f3)]
    fn native_16979b72cff102f3(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_16979b72cff102f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16979b72cff102f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_16979B72CFF102F3, GROUP_NAME, "count_rust_s_s_16979b72cff102f3")]
    #[bench::empty(args = (0usize), setup = setup_rust_16979b72cff102f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16979b72cff102f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16979b72cff102f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16979b72cff102f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16979b72cff102f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16979b72cff102f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16979b72cff102f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16979b72cff102f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16979b72cff102f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16979b72cff102f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16979b72cff102f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16979b72cff102f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16979b72cff102f3)]
    fn rust_16979b72cff102f3(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16979b72cff102f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16979b72cff102f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16979B72CFF102F3,
        GROUP_NAME,
        "count_rust_s_s_16979b72cff102f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16979b72cff102f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16979b72cff102f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16979b72cff102f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16979b72cff102f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16979b72cff102f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16979b72cff102f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16979b72cff102f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16979b72cff102f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16979b72cff102f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16979b72cff102f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16979b72cff102f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16979b72cff102f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16979b72cff102f3)]
    fn reference_16979b72cff102f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16979b72cff102f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_40185dfb68a3a360(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_40185DFB68A3A360,
        GROUP_NAME,
        "count_pcre_s_script_script_s_40185dfb68a3a360"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_40185dfb68a3a360)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_40185dfb68a3a360)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_40185dfb68a3a360)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_40185dfb68a3a360)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_40185dfb68a3a360)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_40185dfb68a3a360)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_40185dfb68a3a360)]
    #[bench::zero_run(args = (7usize), setup = setup_native_40185dfb68a3a360)]
    #[bench::space_run(args = (8usize), setup = setup_native_40185dfb68a3a360)]
    #[bench::newline_run(args = (9usize), setup = setup_native_40185dfb68a3a360)]
    #[bench::alternating(args = (10usize), setup = setup_native_40185dfb68a3a360)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_40185dfb68a3a360)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_40185dfb68a3a360)]
    fn native_40185dfb68a3a360(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_40185dfb68a3a360"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40185dfb68a3a360(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40185DFB68A3A360,
        GROUP_NAME,
        "count_rust_s_script_script_s_40185dfb68a3a360"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40185dfb68a3a360)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40185dfb68a3a360)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40185dfb68a3a360)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40185dfb68a3a360)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40185dfb68a3a360)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40185dfb68a3a360)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40185dfb68a3a360)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40185dfb68a3a360)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40185dfb68a3a360)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40185dfb68a3a360)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40185dfb68a3a360)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40185dfb68a3a360)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40185dfb68a3a360)]
    fn rust_40185dfb68a3a360(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40185dfb68a3a360"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40185dfb68a3a360(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40185DFB68A3A360,
        GROUP_NAME,
        "count_rust_s_script_script_s_40185dfb68a3a360"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40185dfb68a3a360)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40185dfb68a3a360)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40185dfb68a3a360)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40185dfb68a3a360)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40185dfb68a3a360)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40185dfb68a3a360)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40185dfb68a3a360)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40185dfb68a3a360)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40185dfb68a3a360)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40185dfb68a3a360)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40185dfb68a3a360)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40185dfb68a3a360)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40185dfb68a3a360)]
    fn reference_40185dfb68a3a360(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40185dfb68a3a360"
        );
        std::hint::black_box(result)
    }
    fn setup_native_417aceb029d651e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_417ACEB029D651E1,
        GROUP_NAME,
        "count_pcre_s_s_s_z_417aceb029d651e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_417aceb029d651e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_417aceb029d651e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_417aceb029d651e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_417aceb029d651e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_417aceb029d651e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_417aceb029d651e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_417aceb029d651e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_417aceb029d651e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_417aceb029d651e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_417aceb029d651e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_417aceb029d651e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_417aceb029d651e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_417aceb029d651e1)]
    fn native_417aceb029d651e1(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_417aceb029d651e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_417aceb029d651e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_417ACEB029D651E1,
        GROUP_NAME,
        "count_rust_s_s_s_z_417aceb029d651e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_417aceb029d651e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_417aceb029d651e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_417aceb029d651e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_417aceb029d651e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_417aceb029d651e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_417aceb029d651e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_417aceb029d651e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_417aceb029d651e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_417aceb029d651e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_417aceb029d651e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_417aceb029d651e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_417aceb029d651e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_417aceb029d651e1)]
    fn rust_417aceb029d651e1(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_417aceb029d651e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_417aceb029d651e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_417ACEB029D651E1,
        GROUP_NAME,
        "count_rust_s_s_s_z_417aceb029d651e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_417aceb029d651e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_417aceb029d651e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_417aceb029d651e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_417aceb029d651e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_417aceb029d651e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_417aceb029d651e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_417aceb029d651e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_417aceb029d651e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_417aceb029d651e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_417aceb029d651e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_417aceb029d651e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_417aceb029d651e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_417aceb029d651e1)]
    fn reference_417aceb029d651e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_417aceb029d651e1"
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
                criterion::BenchmarkId::new(NATIVE_C746245C6DFCD000.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c746245c6dfcd000(regime);
                    bencher.iter(|| native_c746245c6dfcd000(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C746245C6DFCD000.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c746245c6dfcd000(regime);
                    bencher.iter(|| rust_c746245c6dfcd000(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C746245C6DFCD000.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c746245c6dfcd000(regime);
                    bencher.iter(|| reference_c746245c6dfcd000(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96E7A3FA9E5F56D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96e7a3fa9e5f56d1(regime);
                    bencher.iter(|| native_96e7a3fa9e5f56d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96E7A3FA9E5F56D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96e7a3fa9e5f56d1(regime);
                    bencher.iter(|| rust_96e7a3fa9e5f56d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96E7A3FA9E5F56D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96e7a3fa9e5f56d1(regime);
                    bencher.iter(|| reference_96e7a3fa9e5f56d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0D08606F80879F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0d08606f80879f8(regime);
                    bencher.iter(|| native_e0d08606f80879f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0D08606F80879F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0d08606f80879f8(regime);
                    bencher.iter(|| rust_e0d08606f80879f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0D08606F80879F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0d08606f80879f8(regime);
                    bencher.iter(|| reference_e0d08606f80879f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_76B812BB7C0C6232.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_76b812bb7c0c6232(regime);
                    bencher.iter(|| native_76b812bb7c0c6232(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76B812BB7C0C6232.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76b812bb7c0c6232(regime);
                    bencher.iter(|| rust_76b812bb7c0c6232(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76B812BB7C0C6232.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76b812bb7c0c6232(regime);
                    bencher.iter(|| reference_76b812bb7c0c6232(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0E2C5C9004A5755.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0e2c5c9004a5755(regime);
                    bencher.iter(|| rust_a0e2c5c9004a5755(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0E2C5C9004A5755.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0e2c5c9004a5755(regime);
                    bencher.iter(|| reference_a0e2c5c9004a5755(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F17E9D20AF320DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f17e9d20af320dc(regime);
                    bencher.iter(|| rust_4f17e9d20af320dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F17E9D20AF320DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f17e9d20af320dc(regime);
                    bencher.iter(|| reference_4f17e9d20af320dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_965CA2356BF565AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_965ca2356bf565ad(regime);
                    bencher.iter(|| rust_965ca2356bf565ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_965CA2356BF565AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_965ca2356bf565ad(regime);
                    bencher.iter(|| reference_965ca2356bf565ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8210BA92D2D5B25F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8210ba92d2d5b25f(regime);
                    bencher.iter(|| native_8210ba92d2d5b25f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8210BA92D2D5B25F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8210ba92d2d5b25f(regime);
                    bencher.iter(|| rust_8210ba92d2d5b25f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8210BA92D2D5B25F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8210ba92d2d5b25f(regime);
                    bencher.iter(|| reference_8210ba92d2d5b25f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A72D89E20F90896.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a72d89e20f90896(regime);
                    bencher.iter(|| native_0a72d89e20f90896(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A72D89E20F90896.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a72d89e20f90896(regime);
                    bencher.iter(|| rust_0a72d89e20f90896(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A72D89E20F90896.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a72d89e20f90896(regime);
                    bencher.iter(|| reference_0a72d89e20f90896(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29292287E5C7217C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29292287e5c7217c(regime);
                    bencher.iter(|| rust_29292287e5c7217c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29292287E5C7217C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29292287e5c7217c(regime);
                    bencher.iter(|| reference_29292287e5c7217c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_303F509C91AA7340.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_303f509c91aa7340(regime);
                    bencher.iter(|| native_303f509c91aa7340(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_303F509C91AA7340.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_303f509c91aa7340(regime);
                    bencher.iter(|| rust_303f509c91aa7340(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_303F509C91AA7340.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_303f509c91aa7340(regime);
                    bencher.iter(|| reference_303f509c91aa7340(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_51B6DC21DD33EEE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_51b6dc21dd33eee3(regime);
                    bencher.iter(|| native_51b6dc21dd33eee3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51B6DC21DD33EEE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51b6dc21dd33eee3(regime);
                    bencher.iter(|| rust_51b6dc21dd33eee3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51B6DC21DD33EEE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51b6dc21dd33eee3(regime);
                    bencher.iter(|| reference_51b6dc21dd33eee3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5600C57ADDC882A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5600c57addc882a1(regime);
                    bencher.iter(|| native_5600c57addc882a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5600C57ADDC882A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5600c57addc882a1(regime);
                    bencher.iter(|| rust_5600c57addc882a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5600C57ADDC882A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5600c57addc882a1(regime);
                    bencher.iter(|| reference_5600c57addc882a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_82F282A843E3A397.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_82f282a843e3a397(regime);
                    bencher.iter(|| native_82f282a843e3a397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82F282A843E3A397.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82f282a843e3a397(regime);
                    bencher.iter(|| rust_82f282a843e3a397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82F282A843E3A397.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82f282a843e3a397(regime);
                    bencher.iter(|| reference_82f282a843e3a397(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_88AC0AA6C67D2459.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_88ac0aa6c67d2459(regime);
                    bencher.iter(|| native_88ac0aa6c67d2459(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88AC0AA6C67D2459.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88ac0aa6c67d2459(regime);
                    bencher.iter(|| rust_88ac0aa6c67d2459(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88AC0AA6C67D2459.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88ac0aa6c67d2459(regime);
                    bencher.iter(|| reference_88ac0aa6c67d2459(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98CB4BB696B55F86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98cb4bb696b55f86(regime);
                    bencher.iter(|| native_98cb4bb696b55f86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98CB4BB696B55F86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98cb4bb696b55f86(regime);
                    bencher.iter(|| rust_98cb4bb696b55f86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98CB4BB696B55F86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98cb4bb696b55f86(regime);
                    bencher.iter(|| reference_98cb4bb696b55f86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1BE419472593051.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1be419472593051(regime);
                    bencher.iter(|| native_f1be419472593051(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1BE419472593051.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1be419472593051(regime);
                    bencher.iter(|| rust_f1be419472593051(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1BE419472593051.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1be419472593051(regime);
                    bencher.iter(|| reference_f1be419472593051(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_71B8733E4ED411E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_71b8733e4ed411e3(regime);
                    bencher.iter(|| native_71b8733e4ed411e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71B8733E4ED411E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71b8733e4ed411e3(regime);
                    bencher.iter(|| rust_71b8733e4ed411e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71B8733E4ED411E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71b8733e4ed411e3(regime);
                    bencher.iter(|| reference_71b8733e4ed411e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51BD3E3A12AB63A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51bd3e3a12ab63a7(regime);
                    bencher.iter(|| rust_51bd3e3a12ab63a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51BD3E3A12AB63A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51bd3e3a12ab63a7(regime);
                    bencher.iter(|| reference_51bd3e3a12ab63a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E7DDAE79A6D09D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e7ddae79a6d09d1(regime);
                    bencher.iter(|| rust_7e7ddae79a6d09d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E7DDAE79A6D09D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e7ddae79a6d09d1(regime);
                    bencher.iter(|| reference_7e7ddae79a6d09d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A31A63BC71391A60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a31a63bc71391a60(regime);
                    bencher.iter(|| rust_a31a63bc71391a60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A31A63BC71391A60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a31a63bc71391a60(regime);
                    bencher.iter(|| reference_a31a63bc71391a60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_017DC5C1F098C1BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_017dc5c1f098c1bd(regime);
                    bencher.iter(|| rust_017dc5c1f098c1bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_017DC5C1F098C1BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_017dc5c1f098c1bd(regime);
                    bencher.iter(|| reference_017dc5c1f098c1bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D5B1F30A7B3EC55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d5b1f30a7b3ec55(regime);
                    bencher.iter(|| native_9d5b1f30a7b3ec55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D5B1F30A7B3EC55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d5b1f30a7b3ec55(regime);
                    bencher.iter(|| rust_9d5b1f30a7b3ec55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D5B1F30A7B3EC55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d5b1f30a7b3ec55(regime);
                    bencher.iter(|| reference_9d5b1f30a7b3ec55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B630B39A1AF49D96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b630b39a1af49d96(regime);
                    bencher.iter(|| native_b630b39a1af49d96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B630B39A1AF49D96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b630b39a1af49d96(regime);
                    bencher.iter(|| rust_b630b39a1af49d96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B630B39A1AF49D96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b630b39a1af49d96(regime);
                    bencher.iter(|| reference_b630b39a1af49d96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F21A3EE4445E6FA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f21a3ee4445e6fa0(regime);
                    bencher.iter(|| native_f21a3ee4445e6fa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F21A3EE4445E6FA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f21a3ee4445e6fa0(regime);
                    bencher.iter(|| rust_f21a3ee4445e6fa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F21A3EE4445E6FA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f21a3ee4445e6fa0(regime);
                    bencher.iter(|| reference_f21a3ee4445e6fa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3FC4953BD24BE003.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3fc4953bd24be003(regime);
                    bencher.iter(|| native_3fc4953bd24be003(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FC4953BD24BE003.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fc4953bd24be003(regime);
                    bencher.iter(|| rust_3fc4953bd24be003(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FC4953BD24BE003.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fc4953bd24be003(regime);
                    bencher.iter(|| reference_3fc4953bd24be003(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B780C23F43E6EE6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b780c23f43e6ee6d(regime);
                    bencher.iter(|| native_b780c23f43e6ee6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B780C23F43E6EE6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b780c23f43e6ee6d(regime);
                    bencher.iter(|| rust_b780c23f43e6ee6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B780C23F43E6EE6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b780c23f43e6ee6d(regime);
                    bencher.iter(|| reference_b780c23f43e6ee6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE2412AED5F81979.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be2412aed5f81979(regime);
                    bencher.iter(|| native_be2412aed5f81979(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE2412AED5F81979.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be2412aed5f81979(regime);
                    bencher.iter(|| rust_be2412aed5f81979(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE2412AED5F81979.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be2412aed5f81979(regime);
                    bencher.iter(|| reference_be2412aed5f81979(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_774105171A8F9B2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_774105171a8f9b2d(regime);
                    bencher.iter(|| rust_774105171a8f9b2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_774105171A8F9B2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_774105171a8f9b2d(regime);
                    bencher.iter(|| reference_774105171a8f9b2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_16979B72CFF102F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_16979b72cff102f3(regime);
                    bencher.iter(|| native_16979b72cff102f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16979B72CFF102F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16979b72cff102f3(regime);
                    bencher.iter(|| rust_16979b72cff102f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16979B72CFF102F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16979b72cff102f3(regime);
                    bencher.iter(|| reference_16979b72cff102f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_40185DFB68A3A360.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_40185dfb68a3a360(regime);
                    bencher.iter(|| native_40185dfb68a3a360(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40185DFB68A3A360.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40185dfb68a3a360(regime);
                    bencher.iter(|| rust_40185dfb68a3a360(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40185DFB68A3A360.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40185dfb68a3a360(regime);
                    bencher.iter(|| reference_40185dfb68a3a360(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_417ACEB029D651E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_417aceb029d651e1(regime);
                    bencher.iter(|| native_417aceb029d651e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_417ACEB029D651E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_417aceb029d651e1(regime);
                    bencher.iter(|| rust_417aceb029d651e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_417ACEB029D651E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_417aceb029d651e1(regime);
                    bencher.iter(|| reference_417aceb029d651e1(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_C746245C6DFCD000 , RUST_C746245C6DFCD000 , REFERENCE_C746245C6DFCD000 , NATIVE_96E7A3FA9E5F56D1 , RUST_96E7A3FA9E5F56D1 , REFERENCE_96E7A3FA9E5F56D1 , NATIVE_E0D08606F80879F8 , RUST_E0D08606F80879F8 , REFERENCE_E0D08606F80879F8 , NATIVE_76B812BB7C0C6232 , RUST_76B812BB7C0C6232 , REFERENCE_76B812BB7C0C6232 , RUST_A0E2C5C9004A5755 , REFERENCE_A0E2C5C9004A5755 , RUST_4F17E9D20AF320DC , REFERENCE_4F17E9D20AF320DC , RUST_965CA2356BF565AD , REFERENCE_965CA2356BF565AD , NATIVE_8210BA92D2D5B25F , RUST_8210BA92D2D5B25F , REFERENCE_8210BA92D2D5B25F , NATIVE_0A72D89E20F90896 , RUST_0A72D89E20F90896 , REFERENCE_0A72D89E20F90896 , RUST_29292287E5C7217C , REFERENCE_29292287E5C7217C , NATIVE_303F509C91AA7340 , RUST_303F509C91AA7340 , REFERENCE_303F509C91AA7340 , NATIVE_51B6DC21DD33EEE3 , RUST_51B6DC21DD33EEE3 , REFERENCE_51B6DC21DD33EEE3 , NATIVE_5600C57ADDC882A1 , RUST_5600C57ADDC882A1 , REFERENCE_5600C57ADDC882A1 , NATIVE_82F282A843E3A397 , RUST_82F282A843E3A397 , REFERENCE_82F282A843E3A397 , NATIVE_88AC0AA6C67D2459 , RUST_88AC0AA6C67D2459 , REFERENCE_88AC0AA6C67D2459 , NATIVE_98CB4BB696B55F86 , RUST_98CB4BB696B55F86 , REFERENCE_98CB4BB696B55F86 , NATIVE_F1BE419472593051 , RUST_F1BE419472593051 , REFERENCE_F1BE419472593051 , NATIVE_71B8733E4ED411E3 , RUST_71B8733E4ED411E3 , REFERENCE_71B8733E4ED411E3 , RUST_51BD3E3A12AB63A7 , REFERENCE_51BD3E3A12AB63A7 , RUST_7E7DDAE79A6D09D1 , REFERENCE_7E7DDAE79A6D09D1 , RUST_A31A63BC71391A60 , REFERENCE_A31A63BC71391A60 , RUST_017DC5C1F098C1BD , REFERENCE_017DC5C1F098C1BD , NATIVE_9D5B1F30A7B3EC55 , RUST_9D5B1F30A7B3EC55 , REFERENCE_9D5B1F30A7B3EC55 , NATIVE_B630B39A1AF49D96 , RUST_B630B39A1AF49D96 , REFERENCE_B630B39A1AF49D96 , NATIVE_F21A3EE4445E6FA0 , RUST_F21A3EE4445E6FA0 , REFERENCE_F21A3EE4445E6FA0 , NATIVE_3FC4953BD24BE003 , RUST_3FC4953BD24BE003 , REFERENCE_3FC4953BD24BE003 , NATIVE_B780C23F43E6EE6D , RUST_B780C23F43E6EE6D , REFERENCE_B780C23F43E6EE6D , NATIVE_BE2412AED5F81979 , RUST_BE2412AED5F81979 , REFERENCE_BE2412AED5F81979 , RUST_774105171A8F9B2D , REFERENCE_774105171A8F9B2D , NATIVE_16979B72CFF102F3 , RUST_16979B72CFF102F3 , REFERENCE_16979B72CFF102F3 , NATIVE_40185DFB68A3A360 , RUST_40185DFB68A3A360 , REFERENCE_40185DFB68A3A360 , NATIVE_417ACEB029D651E1 , RUST_417ACEB029D651E1 , REFERENCE_417ACEB029D651E1] , } , } ,);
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
