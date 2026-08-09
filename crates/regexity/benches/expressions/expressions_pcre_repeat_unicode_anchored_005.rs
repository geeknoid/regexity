//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_005";
regexity::regex!(Native0, "^([0-9a-f]{35}):(\\d+)$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^([0-9a-f]{35}):(\\d+)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(\\S{16})\\s([<=\\*][=>\\*])\\s(\\S+.*)$",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(\\S{16})\\s([<=\\*][=>\\*])\\s(\\S+.*)$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(\\d{9,10})\\s([\\da-f]+\\.[\\da-f]+)\\s([^\\s]+)\\s([^\\s]+)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(\\d{9,10})\\s([\\da-f]+\\.[\\da-f]+)\\s([^\\s]+)\\s([^\\s]+)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^(\\S{16})\\s(.*)$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(\\S{16})\\s(.*)$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^(\\d{4})\\-(\\d{2})$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^(\\d{4})\\-(\\d{2})$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(\\d{4})-(\\d{1,2})-(\\d{1,2})", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(\\d{4})-(\\d{1,2})-(\\d{1,2})", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(\\d{4})-(\\d{1,2})-(\\d{1,2})$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(\\d{4})-(\\d{1,2})-(\\d{1,2})$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^(\\d{4})-(\\d{2})-(\\d{2})$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(\\d{4})-(\\d{2})-(\\d{2})$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(\\d{4}):(\\d{2}):(\\d{2})$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(\\d{4}):(\\d{2}):(\\d{2})$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(\\d{4})\\-(\\d{2})\\-(\\d{2})$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(\\d{4})\\-(\\d{2})\\-(\\d{2})$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(\\d{4}):(\\d{2}):(\\d{2})[ T](\\d{2}):(\\d{2}):(\\d{2})$",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(\\d{4}):(\\d{2}):(\\d{2})[ T](\\d{2}):(\\d{2}):(\\d{2})$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(\\d{4})-(\\d{2})-(\\d{2})[ T](\\d{2}):(\\d{2}):(\\d{2})Z?$",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(\\d{4})-(\\d{2})-(\\d{2})[ T](\\d{2}):(\\d{2}):(\\d{2})Z?$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(\\d{4})\\-(\\d{2})\\-(\\d{2}) (\\d{2}):(\\d{2})$",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(\\d{4})\\-(\\d{2})\\-(\\d{2}) (\\d{2}):(\\d{2})$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^(\\w{1,20}):", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(\\w{1,20}):", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(?<ts>\\d{10})\\.png$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(?<ts>\\d{10})\\.png$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\A(.*?)(\\s*<\\?\\s*xml)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\A(.*?)(\\s*<\\?\\s*xml)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(.*?)\\s*(<.*)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(.*?)\\s*(<.*)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^(.*?)#(.+)$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(.*?)#(.+)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(.*?)@(.+)$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(.*?)@(.+)$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^([^ \\t]*?)(?::[ \\t]*)(.*)$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^([^ \\t]*?)(?::[ \\t]*)(.*)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(\\s*)(\\S.*)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(\\s*)(\\S.*)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^(\\s*)(https?://[^\\s<>\"]+)(\\s*)$",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^(\\s*)(https?://[^\\s<>\"]+)(\\s*)$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(\\s*)([[:word:]]+)(\\s*=\\s*)(.*?)(\\s*)$",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(\\s*)([[:word:]]+)(\\s*=\\s*)(.*?)(\\s*)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(\\s*)(.*?)$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(\\s*)(.*?)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^([L\\d]*)([S\\d]*)([A\\d]*)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^([L\\d]*)([S\\d]*)([A\\d]*)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(\\s*)(\\$)( ?)([a-z_]*)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(\\s*)(\\$)( ?)([a-z_]*)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^([^\"#,\\s]*)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^([^\"#,\\s]*)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^([^ \\t;,]*)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^([^ \\t;,]*)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^(.*)\\s+in\\s+(.*)$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(.*)\\s+in\\s+(.*)$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^(.*)[A-Za-z0-9\\x{0080}-\\x{FFFF}]$",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^(.*)[A-Za-z0-9\\x{0080}-\\x{FFFF}]$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(.*):(\\d+.*)$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(.*):(\\d+.*)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^(.*):([0-9]+)$", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^(.*):([0-9]+)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9684usize,
        id: "7eb6844752de0c96",
        pattern: "^([0-9a-f]{35}):(\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/password/drivers/pwned.php",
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
        index: 9932usize,
        id: "cc27fdd5bcf23532",
        pattern: "^(\\S{16})\\s([<=\\*][=>\\*])\\s(\\S+.*)$",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_exim.c",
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
        index: 10019usize,
        id: "d34c840e6698c0c6",
        pattern: "^(\\d{9,10})\\s([\\da-f]+\\.[\\da-f]+)\\s([^\\s]+)\\s([^\\s]+)",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_ftpstats.c",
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
        index: 9931usize,
        id: "a40d03e458472208",
        pattern: "^(\\S{16})\\s(.*)$",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_exim.c",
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
        index: 10012usize,
        id: "bccbc64316f87494",
        pattern: "^(\\d{4})\\-(\\d{2})$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-date-query.php",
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
        index: 10006usize,
        id: "48af9fe03082dfaa",
        pattern: "^(\\d{4})-(\\d{1,2})-(\\d{1,2})",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/post.php",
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
        index: 10007usize,
        id: "054c37f26e61de4a",
        pattern: "^(\\d{4})-(\\d{1,2})-(\\d{1,2})$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/Eloquent/Concerns/HasAttributes.php",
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
        index: 10008usize,
        id: "2c24918d108e6982",
        pattern: "^(\\d{4})-(\\d{2})-(\\d{2})$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/system/helpers/DateTime.php",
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
        index: 10010usize,
        id: "3a32d57415af4a4e",
        pattern: "^(\\d{4}):(\\d{2}):(\\d{2})$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/AttachmentObjectBuilder.php",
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
        index: 10014usize,
        id: "5addaa85a586e55e",
        pattern: "^(\\d{4})\\-(\\d{2})\\-(\\d{2})$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-date-query.php",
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
        index: 10011usize,
        id: "012480cfc414a5c3",
        pattern: "^(\\d{4}):(\\d{2}):(\\d{2})[ T](\\d{2}):(\\d{2}):(\\d{2})$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/AttachmentObjectBuilder.php",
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
        index: 10009usize,
        id: "95ecffe48e325372",
        pattern: "^(\\d{4})-(\\d{2})-(\\d{2})[ T](\\d{2}):(\\d{2}):(\\d{2})Z?$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Validators/DateTime.php",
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
        index: 10013usize,
        id: "4148ea0af7919d38",
        pattern: "^(\\d{4})\\-(\\d{2})\\-(\\d{2}) (\\d{2}):(\\d{2})$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-date-query.php",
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
        index: 10090usize,
        id: "8f4b6bf4d0441ed8",
        pattern: "^(\\w{1,20}):",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 9449usize,
        id: "396ea05a028b61fa",
        pattern: "^(?<ts>\\d{10})\\.png$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/helpers/captcha_helper.php",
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
        index: 6978usize,
        id: "661053cb2d1508e5",
        pattern: "\\A(.*?)(\\s*<\\?\\s*xml)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/system_command.rb",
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
        index: 8893usize,
        id: "b54b00c6a666232f",
        pattern: "^(.*?)\\s*(<.*)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-send-email.perl",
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
        index: 8874usize,
        id: "93454f87d983a99e",
        pattern: "^(.*?)#(.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/src/Runner/Filter/CompiledNameFilter.php",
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
        index: 8889usize,
        id: "f00bc739b215f131",
        pattern: "^(.*?)@(.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/src/Runner/Filter/CompiledNameFilter.php",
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
        index: 9757usize,
        id: "c7df7ce5bdc56ba0",
        pattern: "^([^ \\t]*?)(?::[ \\t]*)(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/PHPMailer/PHPMailer/blob/0dd0d099067f1ff8e0a3649cc989ca3f1975da64/src/PHPMailer.php",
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
        index: 10038usize,
        id: "f562d8a81cad91c7",
        pattern: "^(\\s*)(\\S.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Generic/Sniffs/WhiteSpace/DisallowSpaceIndentSniff.php",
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
        index: 10041usize,
        id: "d0a35cf86687e522",
        pattern: "^(\\s*)(https?://[^\\s<>\"]+)(\\s*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-embed.php",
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
        index: 10035usize,
        id: "92f54d477b252c7d",
        pattern: "^(\\s*)([[:word:]]+)(\\s*=\\s*)(.*?)(\\s*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/settings/ini_file.rb",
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
        index: 10031usize,
        id: "1a1e64c6288161c3",
        pattern: "^(\\s*)(.*?)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cli/parser.rb",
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
        index: 9713usize,
        id: "d2aad966eb646d44",
        pattern: "^([L\\d]*)([S\\d]*)([A\\d]*)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/po.pm",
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
        index: 10037usize,
        id: "1df6eb3cc7c958ee",
        pattern: "^(\\s*)(\\$)( ?)([a-z_]*)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/MinecraftCommands/syntax-mcfunction/blob/cb179b5cad5d5add8557f32bc77f2a714f409879/mcfunction.tmLanguage.json",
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
        index: 9762usize,
        id: "c0ff51ab753ee528",
        pattern: "^([^\"#,\\s]*)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-send-email.perl",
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
        index: 9755usize,
        id: "e5727a8cc552e3c9",
        pattern: "^([^ \\t;,]*)",
        engine: "Perl Regexp",
        url: "https://github.com/sullo/nikto/blob/312645d873478a77986627ab1fc8cffe595e85d4/program/plugins/LW2.pm",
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
        index: 8869usize,
        id: "0a363f532138e524",
        pattern: "^(.*)\\s+in\\s+(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Twig/Compatibility/Twig3CompatibilityTransformer.php",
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
        index: 8861usize,
        id: "a7434aa2860068cf",
        pattern: "^(.*)[A-Za-z0-9\\x{0080}-\\x{FFFF}]$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Support/Pluralizer.php",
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
        index: 8855usize,
        id: "1477be2fc1f9bfe0",
        pattern: "^(.*):(\\d+.*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util.rb",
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
        index: 8853usize,
        id: "cae8d219a6a54c20",
        pattern: "^(.*):([0-9]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/db/DbPDO.php",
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
    fn setup_native_7eb6844752de0c96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7EB6844752DE0C96,
        GROUP_NAME,
        "count_pcre_0_9a_f_35_7eb6844752de0c96"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7eb6844752de0c96)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7eb6844752de0c96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7eb6844752de0c96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7eb6844752de0c96)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7eb6844752de0c96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7eb6844752de0c96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7eb6844752de0c96)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7eb6844752de0c96)]
    #[bench::space_run(args = (8usize), setup = setup_native_7eb6844752de0c96)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7eb6844752de0c96)]
    #[bench::alternating(args = (10usize), setup = setup_native_7eb6844752de0c96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7eb6844752de0c96)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7eb6844752de0c96)]
    fn native_7eb6844752de0c96(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7eb6844752de0c96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7eb6844752de0c96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7EB6844752DE0C96,
        GROUP_NAME,
        "count_rust_0_9a_f_35_7eb6844752de0c96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7eb6844752de0c96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7eb6844752de0c96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7eb6844752de0c96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7eb6844752de0c96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7eb6844752de0c96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7eb6844752de0c96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7eb6844752de0c96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7eb6844752de0c96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7eb6844752de0c96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7eb6844752de0c96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7eb6844752de0c96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7eb6844752de0c96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7eb6844752de0c96)]
    fn rust_7eb6844752de0c96(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7eb6844752de0c96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7eb6844752de0c96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EB6844752DE0C96,
        GROUP_NAME,
        "count_rust_0_9a_f_35_7eb6844752de0c96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7eb6844752de0c96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7eb6844752de0c96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7eb6844752de0c96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7eb6844752de0c96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7eb6844752de0c96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7eb6844752de0c96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7eb6844752de0c96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7eb6844752de0c96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7eb6844752de0c96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7eb6844752de0c96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7eb6844752de0c96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7eb6844752de0c96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7eb6844752de0c96)]
    fn reference_7eb6844752de0c96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7eb6844752de0c96"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc27fdd5bcf23532(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC27FDD5BCF23532,
        GROUP_NAME,
        "count_pcre_s_16_s_s_cc27fdd5bcf23532"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc27fdd5bcf23532)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc27fdd5bcf23532)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc27fdd5bcf23532)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc27fdd5bcf23532)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc27fdd5bcf23532)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc27fdd5bcf23532)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc27fdd5bcf23532)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc27fdd5bcf23532)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc27fdd5bcf23532)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc27fdd5bcf23532)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc27fdd5bcf23532)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc27fdd5bcf23532)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc27fdd5bcf23532)]
    fn native_cc27fdd5bcf23532(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc27fdd5bcf23532"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc27fdd5bcf23532(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC27FDD5BCF23532,
        GROUP_NAME,
        "count_rust_s_16_s_s_cc27fdd5bcf23532"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc27fdd5bcf23532)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc27fdd5bcf23532)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc27fdd5bcf23532)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc27fdd5bcf23532)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc27fdd5bcf23532)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc27fdd5bcf23532)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc27fdd5bcf23532)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc27fdd5bcf23532)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc27fdd5bcf23532)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc27fdd5bcf23532)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc27fdd5bcf23532)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc27fdd5bcf23532)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc27fdd5bcf23532)]
    fn rust_cc27fdd5bcf23532(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc27fdd5bcf23532"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc27fdd5bcf23532(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC27FDD5BCF23532,
        GROUP_NAME,
        "count_rust_s_16_s_s_cc27fdd5bcf23532"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc27fdd5bcf23532)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc27fdd5bcf23532)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc27fdd5bcf23532)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc27fdd5bcf23532)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc27fdd5bcf23532)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc27fdd5bcf23532)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc27fdd5bcf23532)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc27fdd5bcf23532)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc27fdd5bcf23532)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc27fdd5bcf23532)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc27fdd5bcf23532)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc27fdd5bcf23532)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc27fdd5bcf23532)]
    fn reference_cc27fdd5bcf23532(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc27fdd5bcf23532"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d34c840e6698c0c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D34C840E6698C0C6,
        GROUP_NAME,
        "count_pcre_d_9_10_s_d34c840e6698c0c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d34c840e6698c0c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d34c840e6698c0c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d34c840e6698c0c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d34c840e6698c0c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d34c840e6698c0c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d34c840e6698c0c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d34c840e6698c0c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d34c840e6698c0c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_d34c840e6698c0c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d34c840e6698c0c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_d34c840e6698c0c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d34c840e6698c0c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d34c840e6698c0c6)]
    fn native_d34c840e6698c0c6(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d34c840e6698c0c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d34c840e6698c0c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D34C840E6698C0C6,
        GROUP_NAME,
        "count_rust_d_9_10_s_d34c840e6698c0c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d34c840e6698c0c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d34c840e6698c0c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d34c840e6698c0c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d34c840e6698c0c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d34c840e6698c0c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d34c840e6698c0c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d34c840e6698c0c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d34c840e6698c0c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d34c840e6698c0c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d34c840e6698c0c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d34c840e6698c0c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d34c840e6698c0c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d34c840e6698c0c6)]
    fn rust_d34c840e6698c0c6(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d34c840e6698c0c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d34c840e6698c0c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D34C840E6698C0C6,
        GROUP_NAME,
        "count_rust_d_9_10_s_d34c840e6698c0c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d34c840e6698c0c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d34c840e6698c0c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d34c840e6698c0c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d34c840e6698c0c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d34c840e6698c0c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d34c840e6698c0c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d34c840e6698c0c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d34c840e6698c0c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d34c840e6698c0c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d34c840e6698c0c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d34c840e6698c0c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d34c840e6698c0c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d34c840e6698c0c6)]
    fn reference_d34c840e6698c0c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d34c840e6698c0c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a40d03e458472208(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A40D03E458472208,
        GROUP_NAME,
        "count_pcre_s_16_s_a40d03e458472208"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a40d03e458472208)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a40d03e458472208)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a40d03e458472208)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a40d03e458472208)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a40d03e458472208)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a40d03e458472208)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a40d03e458472208)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a40d03e458472208)]
    #[bench::space_run(args = (8usize), setup = setup_native_a40d03e458472208)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a40d03e458472208)]
    #[bench::alternating(args = (10usize), setup = setup_native_a40d03e458472208)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a40d03e458472208)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a40d03e458472208)]
    fn native_a40d03e458472208(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a40d03e458472208"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a40d03e458472208(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A40D03E458472208,
        GROUP_NAME,
        "count_rust_s_16_s_a40d03e458472208"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a40d03e458472208)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a40d03e458472208)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a40d03e458472208)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a40d03e458472208)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a40d03e458472208)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a40d03e458472208)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a40d03e458472208)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a40d03e458472208)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a40d03e458472208)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a40d03e458472208)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a40d03e458472208)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a40d03e458472208)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a40d03e458472208)]
    fn rust_a40d03e458472208(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a40d03e458472208"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a40d03e458472208(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A40D03E458472208,
        GROUP_NAME,
        "count_rust_s_16_s_a40d03e458472208"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a40d03e458472208)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a40d03e458472208)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a40d03e458472208)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a40d03e458472208)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a40d03e458472208)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a40d03e458472208)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a40d03e458472208)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a40d03e458472208)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a40d03e458472208)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a40d03e458472208)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a40d03e458472208)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a40d03e458472208)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a40d03e458472208)]
    fn reference_a40d03e458472208(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a40d03e458472208"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bccbc64316f87494(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BCCBC64316F87494,
        GROUP_NAME,
        "count_pcre_d_4_d_2_bccbc64316f87494"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bccbc64316f87494)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bccbc64316f87494)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bccbc64316f87494)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bccbc64316f87494)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bccbc64316f87494)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bccbc64316f87494)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bccbc64316f87494)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bccbc64316f87494)]
    #[bench::space_run(args = (8usize), setup = setup_native_bccbc64316f87494)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bccbc64316f87494)]
    #[bench::alternating(args = (10usize), setup = setup_native_bccbc64316f87494)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bccbc64316f87494)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bccbc64316f87494)]
    fn native_bccbc64316f87494(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bccbc64316f87494"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bccbc64316f87494(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCCBC64316F87494,
        GROUP_NAME,
        "count_rust_d_4_d_2_bccbc64316f87494"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bccbc64316f87494)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bccbc64316f87494)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bccbc64316f87494)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bccbc64316f87494)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bccbc64316f87494)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bccbc64316f87494)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bccbc64316f87494)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bccbc64316f87494)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bccbc64316f87494)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bccbc64316f87494)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bccbc64316f87494)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bccbc64316f87494)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bccbc64316f87494)]
    fn rust_bccbc64316f87494(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bccbc64316f87494"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bccbc64316f87494(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCCBC64316F87494,
        GROUP_NAME,
        "count_rust_d_4_d_2_bccbc64316f87494"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bccbc64316f87494)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bccbc64316f87494)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bccbc64316f87494)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bccbc64316f87494)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bccbc64316f87494)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bccbc64316f87494)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bccbc64316f87494)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bccbc64316f87494)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bccbc64316f87494)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bccbc64316f87494)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bccbc64316f87494)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bccbc64316f87494)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bccbc64316f87494)]
    fn reference_bccbc64316f87494(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bccbc64316f87494"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48af9fe03082dfaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48AF9FE03082DFAA,
        GROUP_NAME,
        "count_pcre_d_4_d_1_48af9fe03082dfaa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48af9fe03082dfaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48af9fe03082dfaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48af9fe03082dfaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48af9fe03082dfaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48af9fe03082dfaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48af9fe03082dfaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48af9fe03082dfaa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48af9fe03082dfaa)]
    #[bench::space_run(args = (8usize), setup = setup_native_48af9fe03082dfaa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48af9fe03082dfaa)]
    #[bench::alternating(args = (10usize), setup = setup_native_48af9fe03082dfaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48af9fe03082dfaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48af9fe03082dfaa)]
    fn native_48af9fe03082dfaa(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48af9fe03082dfaa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_48af9fe03082dfaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_48AF9FE03082DFAA,
        GROUP_NAME,
        "count_rust_d_4_d_1_48af9fe03082dfaa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_48af9fe03082dfaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_48af9fe03082dfaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_48af9fe03082dfaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_48af9fe03082dfaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_48af9fe03082dfaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_48af9fe03082dfaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_48af9fe03082dfaa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_48af9fe03082dfaa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_48af9fe03082dfaa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_48af9fe03082dfaa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_48af9fe03082dfaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_48af9fe03082dfaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_48af9fe03082dfaa)]
    fn rust_48af9fe03082dfaa(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_48af9fe03082dfaa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_48af9fe03082dfaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_48AF9FE03082DFAA,
        GROUP_NAME,
        "count_rust_d_4_d_1_48af9fe03082dfaa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_48af9fe03082dfaa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_48af9fe03082dfaa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_48af9fe03082dfaa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_48af9fe03082dfaa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_48af9fe03082dfaa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_48af9fe03082dfaa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_48af9fe03082dfaa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_48af9fe03082dfaa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_48af9fe03082dfaa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_48af9fe03082dfaa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_48af9fe03082dfaa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_48af9fe03082dfaa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_48af9fe03082dfaa)]
    fn reference_48af9fe03082dfaa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_48af9fe03082dfaa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_054c37f26e61de4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_054C37F26E61DE4A,
        GROUP_NAME,
        "count_pcre_d_4_d_1_054c37f26e61de4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_054c37f26e61de4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_054c37f26e61de4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_054c37f26e61de4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_054c37f26e61de4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_054c37f26e61de4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_054c37f26e61de4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_054c37f26e61de4a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_054c37f26e61de4a)]
    #[bench::space_run(args = (8usize), setup = setup_native_054c37f26e61de4a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_054c37f26e61de4a)]
    #[bench::alternating(args = (10usize), setup = setup_native_054c37f26e61de4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_054c37f26e61de4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_054c37f26e61de4a)]
    fn native_054c37f26e61de4a(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_054c37f26e61de4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_054c37f26e61de4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_054C37F26E61DE4A,
        GROUP_NAME,
        "count_rust_d_4_d_1_054c37f26e61de4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_054c37f26e61de4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_054c37f26e61de4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_054c37f26e61de4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_054c37f26e61de4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_054c37f26e61de4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_054c37f26e61de4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_054c37f26e61de4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_054c37f26e61de4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_054c37f26e61de4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_054c37f26e61de4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_054c37f26e61de4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_054c37f26e61de4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_054c37f26e61de4a)]
    fn rust_054c37f26e61de4a(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_054c37f26e61de4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_054c37f26e61de4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_054C37F26E61DE4A,
        GROUP_NAME,
        "count_rust_d_4_d_1_054c37f26e61de4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_054c37f26e61de4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_054c37f26e61de4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_054c37f26e61de4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_054c37f26e61de4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_054c37f26e61de4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_054c37f26e61de4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_054c37f26e61de4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_054c37f26e61de4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_054c37f26e61de4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_054c37f26e61de4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_054c37f26e61de4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_054c37f26e61de4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_054c37f26e61de4a)]
    fn reference_054c37f26e61de4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_054c37f26e61de4a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c24918d108e6982(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C24918D108E6982,
        GROUP_NAME,
        "count_pcre_d_4_d_2_2c24918d108e6982"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c24918d108e6982)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c24918d108e6982)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c24918d108e6982)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c24918d108e6982)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c24918d108e6982)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c24918d108e6982)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c24918d108e6982)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c24918d108e6982)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c24918d108e6982)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c24918d108e6982)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c24918d108e6982)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c24918d108e6982)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c24918d108e6982)]
    fn native_2c24918d108e6982(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c24918d108e6982"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c24918d108e6982(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C24918D108E6982,
        GROUP_NAME,
        "count_rust_d_4_d_2_2c24918d108e6982"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c24918d108e6982)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c24918d108e6982)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c24918d108e6982)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c24918d108e6982)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c24918d108e6982)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c24918d108e6982)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c24918d108e6982)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c24918d108e6982)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c24918d108e6982)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c24918d108e6982)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c24918d108e6982)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c24918d108e6982)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c24918d108e6982)]
    fn rust_2c24918d108e6982(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c24918d108e6982"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c24918d108e6982(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C24918D108E6982,
        GROUP_NAME,
        "count_rust_d_4_d_2_2c24918d108e6982"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c24918d108e6982)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c24918d108e6982)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c24918d108e6982)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c24918d108e6982)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c24918d108e6982)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c24918d108e6982)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c24918d108e6982)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c24918d108e6982)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c24918d108e6982)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c24918d108e6982)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c24918d108e6982)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c24918d108e6982)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c24918d108e6982)]
    fn reference_2c24918d108e6982(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c24918d108e6982"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a32d57415af4a4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A32D57415AF4A4E,
        GROUP_NAME,
        "count_pcre_d_4_d_2_3a32d57415af4a4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a32d57415af4a4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a32d57415af4a4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a32d57415af4a4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a32d57415af4a4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a32d57415af4a4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a32d57415af4a4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a32d57415af4a4e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a32d57415af4a4e)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a32d57415af4a4e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a32d57415af4a4e)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a32d57415af4a4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a32d57415af4a4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a32d57415af4a4e)]
    fn native_3a32d57415af4a4e(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a32d57415af4a4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a32d57415af4a4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A32D57415AF4A4E,
        GROUP_NAME,
        "count_rust_d_4_d_2_3a32d57415af4a4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a32d57415af4a4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a32d57415af4a4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a32d57415af4a4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a32d57415af4a4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a32d57415af4a4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a32d57415af4a4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a32d57415af4a4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a32d57415af4a4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a32d57415af4a4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a32d57415af4a4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a32d57415af4a4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a32d57415af4a4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a32d57415af4a4e)]
    fn rust_3a32d57415af4a4e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a32d57415af4a4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a32d57415af4a4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A32D57415AF4A4E,
        GROUP_NAME,
        "count_rust_d_4_d_2_3a32d57415af4a4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a32d57415af4a4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a32d57415af4a4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a32d57415af4a4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a32d57415af4a4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a32d57415af4a4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a32d57415af4a4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a32d57415af4a4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a32d57415af4a4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a32d57415af4a4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a32d57415af4a4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a32d57415af4a4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a32d57415af4a4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a32d57415af4a4e)]
    fn reference_3a32d57415af4a4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a32d57415af4a4e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5addaa85a586e55e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5ADDAA85A586E55E,
        GROUP_NAME,
        "count_pcre_d_4_d_2_5addaa85a586e55e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5addaa85a586e55e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5addaa85a586e55e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5addaa85a586e55e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5addaa85a586e55e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5addaa85a586e55e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5addaa85a586e55e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5addaa85a586e55e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5addaa85a586e55e)]
    #[bench::space_run(args = (8usize), setup = setup_native_5addaa85a586e55e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5addaa85a586e55e)]
    #[bench::alternating(args = (10usize), setup = setup_native_5addaa85a586e55e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5addaa85a586e55e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5addaa85a586e55e)]
    fn native_5addaa85a586e55e(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5addaa85a586e55e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5addaa85a586e55e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5ADDAA85A586E55E,
        GROUP_NAME,
        "count_rust_d_4_d_2_5addaa85a586e55e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5addaa85a586e55e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5addaa85a586e55e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5addaa85a586e55e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5addaa85a586e55e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5addaa85a586e55e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5addaa85a586e55e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5addaa85a586e55e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5addaa85a586e55e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5addaa85a586e55e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5addaa85a586e55e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5addaa85a586e55e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5addaa85a586e55e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5addaa85a586e55e)]
    fn rust_5addaa85a586e55e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5addaa85a586e55e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5addaa85a586e55e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5ADDAA85A586E55E,
        GROUP_NAME,
        "count_rust_d_4_d_2_5addaa85a586e55e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5addaa85a586e55e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5addaa85a586e55e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5addaa85a586e55e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5addaa85a586e55e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5addaa85a586e55e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5addaa85a586e55e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5addaa85a586e55e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5addaa85a586e55e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5addaa85a586e55e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5addaa85a586e55e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5addaa85a586e55e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5addaa85a586e55e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5addaa85a586e55e)]
    fn reference_5addaa85a586e55e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5addaa85a586e55e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_012480cfc414a5c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_012480CFC414A5C3,
        GROUP_NAME,
        "count_pcre_d_4_d_2_012480cfc414a5c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_012480cfc414a5c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_012480cfc414a5c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_012480cfc414a5c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_012480cfc414a5c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_012480cfc414a5c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_012480cfc414a5c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_012480cfc414a5c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_012480cfc414a5c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_012480cfc414a5c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_012480cfc414a5c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_012480cfc414a5c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_012480cfc414a5c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_012480cfc414a5c3)]
    fn native_012480cfc414a5c3(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_012480cfc414a5c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_012480cfc414a5c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_012480CFC414A5C3,
        GROUP_NAME,
        "count_rust_d_4_d_2_012480cfc414a5c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_012480cfc414a5c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_012480cfc414a5c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_012480cfc414a5c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_012480cfc414a5c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_012480cfc414a5c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_012480cfc414a5c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_012480cfc414a5c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_012480cfc414a5c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_012480cfc414a5c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_012480cfc414a5c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_012480cfc414a5c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_012480cfc414a5c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_012480cfc414a5c3)]
    fn rust_012480cfc414a5c3(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_012480cfc414a5c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_012480cfc414a5c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_012480CFC414A5C3,
        GROUP_NAME,
        "count_rust_d_4_d_2_012480cfc414a5c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_012480cfc414a5c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_012480cfc414a5c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_012480cfc414a5c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_012480cfc414a5c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_012480cfc414a5c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_012480cfc414a5c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_012480cfc414a5c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_012480cfc414a5c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_012480cfc414a5c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_012480cfc414a5c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_012480cfc414a5c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_012480cfc414a5c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_012480cfc414a5c3)]
    fn reference_012480cfc414a5c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_012480cfc414a5c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_95ecffe48e325372(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_95ECFFE48E325372,
        GROUP_NAME,
        "count_pcre_d_4_d_2_95ecffe48e325372"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_95ecffe48e325372)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_95ecffe48e325372)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_95ecffe48e325372)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_95ecffe48e325372)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_95ecffe48e325372)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_95ecffe48e325372)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_95ecffe48e325372)]
    #[bench::zero_run(args = (7usize), setup = setup_native_95ecffe48e325372)]
    #[bench::space_run(args = (8usize), setup = setup_native_95ecffe48e325372)]
    #[bench::newline_run(args = (9usize), setup = setup_native_95ecffe48e325372)]
    #[bench::alternating(args = (10usize), setup = setup_native_95ecffe48e325372)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_95ecffe48e325372)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_95ecffe48e325372)]
    fn native_95ecffe48e325372(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_95ecffe48e325372"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95ecffe48e325372(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95ECFFE48E325372,
        GROUP_NAME,
        "count_rust_d_4_d_2_95ecffe48e325372"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95ecffe48e325372)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95ecffe48e325372)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95ecffe48e325372)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95ecffe48e325372)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95ecffe48e325372)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95ecffe48e325372)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95ecffe48e325372)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95ecffe48e325372)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95ecffe48e325372)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95ecffe48e325372)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95ecffe48e325372)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95ecffe48e325372)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95ecffe48e325372)]
    fn rust_95ecffe48e325372(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95ecffe48e325372"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95ecffe48e325372(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95ECFFE48E325372,
        GROUP_NAME,
        "count_rust_d_4_d_2_95ecffe48e325372"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95ecffe48e325372)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95ecffe48e325372)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95ecffe48e325372)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95ecffe48e325372)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95ecffe48e325372)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95ecffe48e325372)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95ecffe48e325372)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95ecffe48e325372)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95ecffe48e325372)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95ecffe48e325372)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95ecffe48e325372)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95ecffe48e325372)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95ecffe48e325372)]
    fn reference_95ecffe48e325372(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95ecffe48e325372"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4148ea0af7919d38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4148EA0AF7919D38,
        GROUP_NAME,
        "count_pcre_d_4_d_2_4148ea0af7919d38"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4148ea0af7919d38)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4148ea0af7919d38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4148ea0af7919d38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4148ea0af7919d38)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4148ea0af7919d38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4148ea0af7919d38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4148ea0af7919d38)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4148ea0af7919d38)]
    #[bench::space_run(args = (8usize), setup = setup_native_4148ea0af7919d38)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4148ea0af7919d38)]
    #[bench::alternating(args = (10usize), setup = setup_native_4148ea0af7919d38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4148ea0af7919d38)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4148ea0af7919d38)]
    fn native_4148ea0af7919d38(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4148ea0af7919d38"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4148ea0af7919d38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4148EA0AF7919D38,
        GROUP_NAME,
        "count_rust_d_4_d_2_4148ea0af7919d38"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4148ea0af7919d38)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4148ea0af7919d38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4148ea0af7919d38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4148ea0af7919d38)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4148ea0af7919d38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4148ea0af7919d38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4148ea0af7919d38)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4148ea0af7919d38)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4148ea0af7919d38)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4148ea0af7919d38)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4148ea0af7919d38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4148ea0af7919d38)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4148ea0af7919d38)]
    fn rust_4148ea0af7919d38(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4148ea0af7919d38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4148ea0af7919d38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4148EA0AF7919D38,
        GROUP_NAME,
        "count_rust_d_4_d_2_4148ea0af7919d38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4148ea0af7919d38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4148ea0af7919d38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4148ea0af7919d38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4148ea0af7919d38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4148ea0af7919d38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4148ea0af7919d38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4148ea0af7919d38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4148ea0af7919d38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4148ea0af7919d38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4148ea0af7919d38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4148ea0af7919d38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4148ea0af7919d38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4148ea0af7919d38)]
    fn reference_4148ea0af7919d38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4148ea0af7919d38"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8f4b6bf4d0441ed8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8F4B6BF4D0441ED8,
        GROUP_NAME,
        "count_pcre_w_1_20_8f4b6bf4d0441ed8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8f4b6bf4d0441ed8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8f4b6bf4d0441ed8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8f4b6bf4d0441ed8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8f4b6bf4d0441ed8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8f4b6bf4d0441ed8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8f4b6bf4d0441ed8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8f4b6bf4d0441ed8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8f4b6bf4d0441ed8)]
    #[bench::space_run(args = (8usize), setup = setup_native_8f4b6bf4d0441ed8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8f4b6bf4d0441ed8)]
    #[bench::alternating(args = (10usize), setup = setup_native_8f4b6bf4d0441ed8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8f4b6bf4d0441ed8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8f4b6bf4d0441ed8)]
    fn native_8f4b6bf4d0441ed8(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8f4b6bf4d0441ed8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f4b6bf4d0441ed8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F4B6BF4D0441ED8,
        GROUP_NAME,
        "count_rust_w_1_20_8f4b6bf4d0441ed8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f4b6bf4d0441ed8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f4b6bf4d0441ed8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f4b6bf4d0441ed8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f4b6bf4d0441ed8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f4b6bf4d0441ed8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f4b6bf4d0441ed8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f4b6bf4d0441ed8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f4b6bf4d0441ed8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f4b6bf4d0441ed8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f4b6bf4d0441ed8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f4b6bf4d0441ed8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f4b6bf4d0441ed8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f4b6bf4d0441ed8)]
    fn rust_8f4b6bf4d0441ed8(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f4b6bf4d0441ed8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f4b6bf4d0441ed8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F4B6BF4D0441ED8,
        GROUP_NAME,
        "count_rust_w_1_20_8f4b6bf4d0441ed8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f4b6bf4d0441ed8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f4b6bf4d0441ed8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f4b6bf4d0441ed8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f4b6bf4d0441ed8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f4b6bf4d0441ed8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f4b6bf4d0441ed8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f4b6bf4d0441ed8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f4b6bf4d0441ed8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f4b6bf4d0441ed8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f4b6bf4d0441ed8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f4b6bf4d0441ed8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f4b6bf4d0441ed8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f4b6bf4d0441ed8)]
    fn reference_8f4b6bf4d0441ed8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f4b6bf4d0441ed8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_396ea05a028b61fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_396EA05A028B61FA,
        GROUP_NAME,
        "count_pcre_ts_d_10_png_396ea05a028b61fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_396ea05a028b61fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_396ea05a028b61fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_396ea05a028b61fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_396ea05a028b61fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_396ea05a028b61fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_396ea05a028b61fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_396ea05a028b61fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_396ea05a028b61fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_396ea05a028b61fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_396ea05a028b61fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_396ea05a028b61fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_396ea05a028b61fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_396ea05a028b61fa)]
    fn native_396ea05a028b61fa(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_396ea05a028b61fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_396ea05a028b61fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_396EA05A028B61FA,
        GROUP_NAME,
        "count_rust_ts_d_10_png_396ea05a028b61fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_396ea05a028b61fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_396ea05a028b61fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_396ea05a028b61fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_396ea05a028b61fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_396ea05a028b61fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_396ea05a028b61fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_396ea05a028b61fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_396ea05a028b61fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_396ea05a028b61fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_396ea05a028b61fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_396ea05a028b61fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_396ea05a028b61fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_396ea05a028b61fa)]
    fn rust_396ea05a028b61fa(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_396ea05a028b61fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_396ea05a028b61fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_396EA05A028B61FA,
        GROUP_NAME,
        "count_rust_ts_d_10_png_396ea05a028b61fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_396ea05a028b61fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_396ea05a028b61fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_396ea05a028b61fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_396ea05a028b61fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_396ea05a028b61fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_396ea05a028b61fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_396ea05a028b61fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_396ea05a028b61fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_396ea05a028b61fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_396ea05a028b61fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_396ea05a028b61fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_396ea05a028b61fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_396ea05a028b61fa)]
    fn reference_396ea05a028b61fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_396ea05a028b61fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_661053cb2d1508e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_661053CB2D1508E5,
        GROUP_NAME,
        "count_pcre_a_s_s_xml_661053cb2d1508e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_661053cb2d1508e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_661053cb2d1508e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_661053cb2d1508e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_661053cb2d1508e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_661053cb2d1508e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_661053cb2d1508e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_661053cb2d1508e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_661053cb2d1508e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_661053cb2d1508e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_661053cb2d1508e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_661053cb2d1508e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_661053cb2d1508e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_661053cb2d1508e5)]
    fn native_661053cb2d1508e5(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_661053cb2d1508e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_661053cb2d1508e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_661053CB2D1508E5,
        GROUP_NAME,
        "count_rust_a_s_s_xml_661053cb2d1508e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_661053cb2d1508e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_661053cb2d1508e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_661053cb2d1508e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_661053cb2d1508e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_661053cb2d1508e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_661053cb2d1508e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_661053cb2d1508e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_661053cb2d1508e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_661053cb2d1508e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_661053cb2d1508e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_661053cb2d1508e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_661053cb2d1508e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_661053cb2d1508e5)]
    fn rust_661053cb2d1508e5(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_661053cb2d1508e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_661053cb2d1508e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_661053CB2D1508E5,
        GROUP_NAME,
        "count_rust_a_s_s_xml_661053cb2d1508e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_661053cb2d1508e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_661053cb2d1508e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_661053cb2d1508e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_661053cb2d1508e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_661053cb2d1508e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_661053cb2d1508e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_661053cb2d1508e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_661053cb2d1508e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_661053cb2d1508e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_661053cb2d1508e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_661053cb2d1508e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_661053cb2d1508e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_661053cb2d1508e5)]
    fn reference_661053cb2d1508e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_661053cb2d1508e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b54b00c6a666232f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B54B00C6A666232F, GROUP_NAME, "count_pcre_s_b54b00c6a666232f")]
    #[bench::empty(args = (0usize), setup = setup_native_b54b00c6a666232f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b54b00c6a666232f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b54b00c6a666232f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b54b00c6a666232f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b54b00c6a666232f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b54b00c6a666232f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b54b00c6a666232f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b54b00c6a666232f)]
    #[bench::space_run(args = (8usize), setup = setup_native_b54b00c6a666232f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b54b00c6a666232f)]
    #[bench::alternating(args = (10usize), setup = setup_native_b54b00c6a666232f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b54b00c6a666232f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b54b00c6a666232f)]
    fn native_b54b00c6a666232f(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b54b00c6a666232f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b54b00c6a666232f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B54B00C6A666232F, GROUP_NAME, "count_rust_s_b54b00c6a666232f")]
    #[bench::empty(args = (0usize), setup = setup_rust_b54b00c6a666232f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b54b00c6a666232f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b54b00c6a666232f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b54b00c6a666232f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b54b00c6a666232f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b54b00c6a666232f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b54b00c6a666232f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b54b00c6a666232f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b54b00c6a666232f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b54b00c6a666232f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b54b00c6a666232f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b54b00c6a666232f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b54b00c6a666232f)]
    fn rust_b54b00c6a666232f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b54b00c6a666232f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b54b00c6a666232f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B54B00C6A666232F,
        GROUP_NAME,
        "count_rust_s_b54b00c6a666232f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b54b00c6a666232f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b54b00c6a666232f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b54b00c6a666232f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b54b00c6a666232f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b54b00c6a666232f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b54b00c6a666232f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b54b00c6a666232f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b54b00c6a666232f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b54b00c6a666232f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b54b00c6a666232f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b54b00c6a666232f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b54b00c6a666232f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b54b00c6a666232f)]
    fn reference_b54b00c6a666232f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b54b00c6a666232f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93454f87d983a99e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93454F87D983A99E,
        GROUP_NAME,
        "count_pcre_pattern_93454f87d983a99e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93454f87d983a99e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93454f87d983a99e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93454f87d983a99e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93454f87d983a99e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93454f87d983a99e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93454f87d983a99e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93454f87d983a99e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93454f87d983a99e)]
    #[bench::space_run(args = (8usize), setup = setup_native_93454f87d983a99e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93454f87d983a99e)]
    #[bench::alternating(args = (10usize), setup = setup_native_93454f87d983a99e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93454f87d983a99e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93454f87d983a99e)]
    fn native_93454f87d983a99e(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93454f87d983a99e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93454f87d983a99e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93454F87D983A99E,
        GROUP_NAME,
        "count_rust_pattern_93454f87d983a99e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93454f87d983a99e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93454f87d983a99e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93454f87d983a99e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93454f87d983a99e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93454f87d983a99e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93454f87d983a99e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93454f87d983a99e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93454f87d983a99e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93454f87d983a99e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93454f87d983a99e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93454f87d983a99e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93454f87d983a99e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93454f87d983a99e)]
    fn rust_93454f87d983a99e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93454f87d983a99e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93454f87d983a99e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93454F87D983A99E,
        GROUP_NAME,
        "count_rust_pattern_93454f87d983a99e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93454f87d983a99e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93454f87d983a99e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93454f87d983a99e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93454f87d983a99e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93454f87d983a99e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93454f87d983a99e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93454f87d983a99e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93454f87d983a99e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93454f87d983a99e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93454f87d983a99e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93454f87d983a99e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93454f87d983a99e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93454f87d983a99e)]
    fn reference_93454f87d983a99e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93454f87d983a99e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f00bc739b215f131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F00BC739B215F131,
        GROUP_NAME,
        "count_pcre_pattern_f00bc739b215f131"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f00bc739b215f131)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f00bc739b215f131)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f00bc739b215f131)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f00bc739b215f131)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f00bc739b215f131)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f00bc739b215f131)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f00bc739b215f131)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f00bc739b215f131)]
    #[bench::space_run(args = (8usize), setup = setup_native_f00bc739b215f131)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f00bc739b215f131)]
    #[bench::alternating(args = (10usize), setup = setup_native_f00bc739b215f131)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f00bc739b215f131)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f00bc739b215f131)]
    fn native_f00bc739b215f131(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f00bc739b215f131"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f00bc739b215f131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F00BC739B215F131,
        GROUP_NAME,
        "count_rust_pattern_f00bc739b215f131"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f00bc739b215f131)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f00bc739b215f131)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f00bc739b215f131)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f00bc739b215f131)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f00bc739b215f131)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f00bc739b215f131)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f00bc739b215f131)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f00bc739b215f131)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f00bc739b215f131)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f00bc739b215f131)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f00bc739b215f131)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f00bc739b215f131)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f00bc739b215f131)]
    fn rust_f00bc739b215f131(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f00bc739b215f131"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f00bc739b215f131(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F00BC739B215F131,
        GROUP_NAME,
        "count_rust_pattern_f00bc739b215f131"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f00bc739b215f131)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f00bc739b215f131)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f00bc739b215f131)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f00bc739b215f131)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f00bc739b215f131)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f00bc739b215f131)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f00bc739b215f131)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f00bc739b215f131)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f00bc739b215f131)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f00bc739b215f131)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f00bc739b215f131)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f00bc739b215f131)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f00bc739b215f131)]
    fn reference_f00bc739b215f131(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f00bc739b215f131"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c7df7ce5bdc56ba0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C7DF7CE5BDC56BA0, GROUP_NAME, "count_pcre_t_t_c7df7ce5bdc56ba0")]
    #[bench::empty(args = (0usize), setup = setup_native_c7df7ce5bdc56ba0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c7df7ce5bdc56ba0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c7df7ce5bdc56ba0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c7df7ce5bdc56ba0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c7df7ce5bdc56ba0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c7df7ce5bdc56ba0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c7df7ce5bdc56ba0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c7df7ce5bdc56ba0)]
    #[bench::space_run(args = (8usize), setup = setup_native_c7df7ce5bdc56ba0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c7df7ce5bdc56ba0)]
    #[bench::alternating(args = (10usize), setup = setup_native_c7df7ce5bdc56ba0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c7df7ce5bdc56ba0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c7df7ce5bdc56ba0)]
    fn native_c7df7ce5bdc56ba0(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c7df7ce5bdc56ba0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7df7ce5bdc56ba0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C7DF7CE5BDC56BA0, GROUP_NAME, "count_rust_t_t_c7df7ce5bdc56ba0")]
    #[bench::empty(args = (0usize), setup = setup_rust_c7df7ce5bdc56ba0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7df7ce5bdc56ba0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7df7ce5bdc56ba0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7df7ce5bdc56ba0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7df7ce5bdc56ba0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7df7ce5bdc56ba0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7df7ce5bdc56ba0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7df7ce5bdc56ba0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7df7ce5bdc56ba0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7df7ce5bdc56ba0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7df7ce5bdc56ba0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7df7ce5bdc56ba0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7df7ce5bdc56ba0)]
    fn rust_c7df7ce5bdc56ba0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7df7ce5bdc56ba0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7df7ce5bdc56ba0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7DF7CE5BDC56BA0,
        GROUP_NAME,
        "count_rust_t_t_c7df7ce5bdc56ba0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7df7ce5bdc56ba0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7df7ce5bdc56ba0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7df7ce5bdc56ba0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7df7ce5bdc56ba0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7df7ce5bdc56ba0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7df7ce5bdc56ba0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7df7ce5bdc56ba0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7df7ce5bdc56ba0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7df7ce5bdc56ba0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7df7ce5bdc56ba0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7df7ce5bdc56ba0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7df7ce5bdc56ba0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7df7ce5bdc56ba0)]
    fn reference_c7df7ce5bdc56ba0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7df7ce5bdc56ba0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f562d8a81cad91c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F562D8A81CAD91C7, GROUP_NAME, "count_pcre_s_s_f562d8a81cad91c7")]
    #[bench::empty(args = (0usize), setup = setup_native_f562d8a81cad91c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f562d8a81cad91c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f562d8a81cad91c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f562d8a81cad91c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f562d8a81cad91c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f562d8a81cad91c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f562d8a81cad91c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f562d8a81cad91c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_f562d8a81cad91c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f562d8a81cad91c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_f562d8a81cad91c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f562d8a81cad91c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f562d8a81cad91c7)]
    fn native_f562d8a81cad91c7(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f562d8a81cad91c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f562d8a81cad91c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F562D8A81CAD91C7, GROUP_NAME, "count_rust_s_s_f562d8a81cad91c7")]
    #[bench::empty(args = (0usize), setup = setup_rust_f562d8a81cad91c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f562d8a81cad91c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f562d8a81cad91c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f562d8a81cad91c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f562d8a81cad91c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f562d8a81cad91c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f562d8a81cad91c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f562d8a81cad91c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f562d8a81cad91c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f562d8a81cad91c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f562d8a81cad91c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f562d8a81cad91c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f562d8a81cad91c7)]
    fn rust_f562d8a81cad91c7(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f562d8a81cad91c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f562d8a81cad91c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F562D8A81CAD91C7,
        GROUP_NAME,
        "count_rust_s_s_f562d8a81cad91c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f562d8a81cad91c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f562d8a81cad91c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f562d8a81cad91c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f562d8a81cad91c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f562d8a81cad91c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f562d8a81cad91c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f562d8a81cad91c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f562d8a81cad91c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f562d8a81cad91c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f562d8a81cad91c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f562d8a81cad91c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f562d8a81cad91c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f562d8a81cad91c7)]
    fn reference_f562d8a81cad91c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f562d8a81cad91c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d0a35cf86687e522(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D0A35CF86687E522,
        GROUP_NAME,
        "count_pcre_s_https_s_s_d0a35cf86687e522"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d0a35cf86687e522)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d0a35cf86687e522)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d0a35cf86687e522)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d0a35cf86687e522)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d0a35cf86687e522)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d0a35cf86687e522)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d0a35cf86687e522)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d0a35cf86687e522)]
    #[bench::space_run(args = (8usize), setup = setup_native_d0a35cf86687e522)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d0a35cf86687e522)]
    #[bench::alternating(args = (10usize), setup = setup_native_d0a35cf86687e522)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d0a35cf86687e522)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d0a35cf86687e522)]
    fn native_d0a35cf86687e522(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d0a35cf86687e522"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d0a35cf86687e522(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D0A35CF86687E522,
        GROUP_NAME,
        "count_rust_s_https_s_s_d0a35cf86687e522"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d0a35cf86687e522)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0a35cf86687e522)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0a35cf86687e522)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0a35cf86687e522)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0a35cf86687e522)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0a35cf86687e522)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0a35cf86687e522)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0a35cf86687e522)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0a35cf86687e522)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0a35cf86687e522)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0a35cf86687e522)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0a35cf86687e522)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0a35cf86687e522)]
    fn rust_d0a35cf86687e522(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0a35cf86687e522"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0a35cf86687e522(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0A35CF86687E522,
        GROUP_NAME,
        "count_rust_s_https_s_s_d0a35cf86687e522"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0a35cf86687e522)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0a35cf86687e522)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0a35cf86687e522)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0a35cf86687e522)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0a35cf86687e522)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0a35cf86687e522)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0a35cf86687e522)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0a35cf86687e522)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0a35cf86687e522)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0a35cf86687e522)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0a35cf86687e522)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0a35cf86687e522)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0a35cf86687e522)]
    fn reference_d0a35cf86687e522(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0a35cf86687e522"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92f54d477b252c7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92F54D477B252C7D,
        GROUP_NAME,
        "count_pcre_s_word_s_s_92f54d477b252c7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92f54d477b252c7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92f54d477b252c7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92f54d477b252c7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92f54d477b252c7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92f54d477b252c7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92f54d477b252c7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92f54d477b252c7d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92f54d477b252c7d)]
    #[bench::space_run(args = (8usize), setup = setup_native_92f54d477b252c7d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92f54d477b252c7d)]
    #[bench::alternating(args = (10usize), setup = setup_native_92f54d477b252c7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92f54d477b252c7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92f54d477b252c7d)]
    fn native_92f54d477b252c7d(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92f54d477b252c7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92f54d477b252c7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92F54D477B252C7D,
        GROUP_NAME,
        "count_rust_s_word_s_s_92f54d477b252c7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92f54d477b252c7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92f54d477b252c7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92f54d477b252c7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92f54d477b252c7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92f54d477b252c7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92f54d477b252c7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92f54d477b252c7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92f54d477b252c7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92f54d477b252c7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92f54d477b252c7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92f54d477b252c7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92f54d477b252c7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92f54d477b252c7d)]
    fn rust_92f54d477b252c7d(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92f54d477b252c7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92f54d477b252c7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92F54D477B252C7D,
        GROUP_NAME,
        "count_rust_s_word_s_s_92f54d477b252c7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92f54d477b252c7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92f54d477b252c7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92f54d477b252c7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92f54d477b252c7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92f54d477b252c7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92f54d477b252c7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92f54d477b252c7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92f54d477b252c7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92f54d477b252c7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92f54d477b252c7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92f54d477b252c7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92f54d477b252c7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92f54d477b252c7d)]
    fn reference_92f54d477b252c7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92f54d477b252c7d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a1e64c6288161c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1A1E64C6288161C3, GROUP_NAME, "count_pcre_s_1a1e64c6288161c3")]
    #[bench::empty(args = (0usize), setup = setup_native_1a1e64c6288161c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a1e64c6288161c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a1e64c6288161c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a1e64c6288161c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a1e64c6288161c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a1e64c6288161c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a1e64c6288161c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a1e64c6288161c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a1e64c6288161c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a1e64c6288161c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a1e64c6288161c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a1e64c6288161c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a1e64c6288161c3)]
    fn native_1a1e64c6288161c3(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a1e64c6288161c3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a1e64c6288161c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1A1E64C6288161C3, GROUP_NAME, "count_rust_s_1a1e64c6288161c3")]
    #[bench::empty(args = (0usize), setup = setup_rust_1a1e64c6288161c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a1e64c6288161c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a1e64c6288161c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a1e64c6288161c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a1e64c6288161c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a1e64c6288161c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a1e64c6288161c3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a1e64c6288161c3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a1e64c6288161c3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a1e64c6288161c3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a1e64c6288161c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a1e64c6288161c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a1e64c6288161c3)]
    fn rust_1a1e64c6288161c3(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a1e64c6288161c3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a1e64c6288161c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A1E64C6288161C3,
        GROUP_NAME,
        "count_rust_s_1a1e64c6288161c3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a1e64c6288161c3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a1e64c6288161c3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a1e64c6288161c3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a1e64c6288161c3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a1e64c6288161c3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a1e64c6288161c3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a1e64c6288161c3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a1e64c6288161c3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a1e64c6288161c3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a1e64c6288161c3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a1e64c6288161c3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a1e64c6288161c3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a1e64c6288161c3)]
    fn reference_1a1e64c6288161c3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a1e64c6288161c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d2aad966eb646d44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D2AAD966EB646D44,
        GROUP_NAME,
        "count_pcre_l_d_s_d_d2aad966eb646d44"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d2aad966eb646d44)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d2aad966eb646d44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d2aad966eb646d44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d2aad966eb646d44)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d2aad966eb646d44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d2aad966eb646d44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d2aad966eb646d44)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d2aad966eb646d44)]
    #[bench::space_run(args = (8usize), setup = setup_native_d2aad966eb646d44)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d2aad966eb646d44)]
    #[bench::alternating(args = (10usize), setup = setup_native_d2aad966eb646d44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d2aad966eb646d44)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d2aad966eb646d44)]
    fn native_d2aad966eb646d44(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d2aad966eb646d44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2aad966eb646d44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2AAD966EB646D44,
        GROUP_NAME,
        "count_rust_l_d_s_d_d2aad966eb646d44"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2aad966eb646d44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2aad966eb646d44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2aad966eb646d44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2aad966eb646d44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2aad966eb646d44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2aad966eb646d44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2aad966eb646d44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2aad966eb646d44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2aad966eb646d44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2aad966eb646d44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2aad966eb646d44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2aad966eb646d44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2aad966eb646d44)]
    fn rust_d2aad966eb646d44(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2aad966eb646d44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2aad966eb646d44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2AAD966EB646D44,
        GROUP_NAME,
        "count_rust_l_d_s_d_d2aad966eb646d44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2aad966eb646d44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2aad966eb646d44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2aad966eb646d44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2aad966eb646d44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2aad966eb646d44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2aad966eb646d44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2aad966eb646d44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2aad966eb646d44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2aad966eb646d44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2aad966eb646d44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2aad966eb646d44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2aad966eb646d44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2aad966eb646d44)]
    fn reference_d2aad966eb646d44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2aad966eb646d44"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1df6eb3cc7c958ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1DF6EB3CC7C958EE,
        GROUP_NAME,
        "count_pcre_s_a_z_1df6eb3cc7c958ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1df6eb3cc7c958ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1df6eb3cc7c958ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1df6eb3cc7c958ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1df6eb3cc7c958ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1df6eb3cc7c958ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1df6eb3cc7c958ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1df6eb3cc7c958ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1df6eb3cc7c958ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_1df6eb3cc7c958ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1df6eb3cc7c958ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_1df6eb3cc7c958ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1df6eb3cc7c958ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1df6eb3cc7c958ee)]
    fn native_1df6eb3cc7c958ee(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1df6eb3cc7c958ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1df6eb3cc7c958ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1DF6EB3CC7C958EE, GROUP_NAME, "count_rust_s_a_z_1df6eb3cc7c958ee")]
    #[bench::empty(args = (0usize), setup = setup_rust_1df6eb3cc7c958ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1df6eb3cc7c958ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1df6eb3cc7c958ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1df6eb3cc7c958ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1df6eb3cc7c958ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1df6eb3cc7c958ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1df6eb3cc7c958ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1df6eb3cc7c958ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1df6eb3cc7c958ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1df6eb3cc7c958ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1df6eb3cc7c958ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1df6eb3cc7c958ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1df6eb3cc7c958ee)]
    fn rust_1df6eb3cc7c958ee(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1df6eb3cc7c958ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1df6eb3cc7c958ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DF6EB3CC7C958EE,
        GROUP_NAME,
        "count_rust_s_a_z_1df6eb3cc7c958ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1df6eb3cc7c958ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1df6eb3cc7c958ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1df6eb3cc7c958ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1df6eb3cc7c958ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1df6eb3cc7c958ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1df6eb3cc7c958ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1df6eb3cc7c958ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1df6eb3cc7c958ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1df6eb3cc7c958ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1df6eb3cc7c958ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1df6eb3cc7c958ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1df6eb3cc7c958ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1df6eb3cc7c958ee)]
    fn reference_1df6eb3cc7c958ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1df6eb3cc7c958ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c0ff51ab753ee528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C0FF51AB753EE528, GROUP_NAME, "count_pcre_s_c0ff51ab753ee528")]
    #[bench::empty(args = (0usize), setup = setup_native_c0ff51ab753ee528)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c0ff51ab753ee528)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c0ff51ab753ee528)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c0ff51ab753ee528)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c0ff51ab753ee528)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c0ff51ab753ee528)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c0ff51ab753ee528)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c0ff51ab753ee528)]
    #[bench::space_run(args = (8usize), setup = setup_native_c0ff51ab753ee528)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c0ff51ab753ee528)]
    #[bench::alternating(args = (10usize), setup = setup_native_c0ff51ab753ee528)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c0ff51ab753ee528)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c0ff51ab753ee528)]
    fn native_c0ff51ab753ee528(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c0ff51ab753ee528"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0ff51ab753ee528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C0FF51AB753EE528, GROUP_NAME, "count_rust_s_c0ff51ab753ee528")]
    #[bench::empty(args = (0usize), setup = setup_rust_c0ff51ab753ee528)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0ff51ab753ee528)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0ff51ab753ee528)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0ff51ab753ee528)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0ff51ab753ee528)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0ff51ab753ee528)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0ff51ab753ee528)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0ff51ab753ee528)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0ff51ab753ee528)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0ff51ab753ee528)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0ff51ab753ee528)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0ff51ab753ee528)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0ff51ab753ee528)]
    fn rust_c0ff51ab753ee528(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0ff51ab753ee528"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0ff51ab753ee528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0FF51AB753EE528,
        GROUP_NAME,
        "count_rust_s_c0ff51ab753ee528"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0ff51ab753ee528)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0ff51ab753ee528)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0ff51ab753ee528)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0ff51ab753ee528)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0ff51ab753ee528)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0ff51ab753ee528)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0ff51ab753ee528)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0ff51ab753ee528)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0ff51ab753ee528)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0ff51ab753ee528)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0ff51ab753ee528)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0ff51ab753ee528)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0ff51ab753ee528)]
    fn reference_c0ff51ab753ee528(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0ff51ab753ee528"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5727a8cc552e3c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E5727A8CC552E3C9, GROUP_NAME, "count_pcre_t_e5727a8cc552e3c9")]
    #[bench::empty(args = (0usize), setup = setup_native_e5727a8cc552e3c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5727a8cc552e3c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5727a8cc552e3c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5727a8cc552e3c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5727a8cc552e3c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5727a8cc552e3c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5727a8cc552e3c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5727a8cc552e3c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5727a8cc552e3c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5727a8cc552e3c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5727a8cc552e3c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5727a8cc552e3c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5727a8cc552e3c9)]
    fn native_e5727a8cc552e3c9(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5727a8cc552e3c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5727a8cc552e3c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E5727A8CC552E3C9, GROUP_NAME, "count_rust_t_e5727a8cc552e3c9")]
    #[bench::empty(args = (0usize), setup = setup_rust_e5727a8cc552e3c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5727a8cc552e3c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5727a8cc552e3c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5727a8cc552e3c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5727a8cc552e3c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5727a8cc552e3c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5727a8cc552e3c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5727a8cc552e3c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5727a8cc552e3c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5727a8cc552e3c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5727a8cc552e3c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5727a8cc552e3c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5727a8cc552e3c9)]
    fn rust_e5727a8cc552e3c9(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5727a8cc552e3c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5727a8cc552e3c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5727A8CC552E3C9,
        GROUP_NAME,
        "count_rust_t_e5727a8cc552e3c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5727a8cc552e3c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5727a8cc552e3c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5727a8cc552e3c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5727a8cc552e3c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5727a8cc552e3c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5727a8cc552e3c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5727a8cc552e3c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5727a8cc552e3c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5727a8cc552e3c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5727a8cc552e3c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5727a8cc552e3c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5727a8cc552e3c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5727a8cc552e3c9)]
    fn reference_e5727a8cc552e3c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5727a8cc552e3c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a363f532138e524(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A363F532138E524,
        GROUP_NAME,
        "count_pcre_s_in_s_0a363f532138e524"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a363f532138e524)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a363f532138e524)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a363f532138e524)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a363f532138e524)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a363f532138e524)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a363f532138e524)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a363f532138e524)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a363f532138e524)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a363f532138e524)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a363f532138e524)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a363f532138e524)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a363f532138e524)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a363f532138e524)]
    fn native_0a363f532138e524(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a363f532138e524"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a363f532138e524(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A363F532138E524,
        GROUP_NAME,
        "count_rust_s_in_s_0a363f532138e524"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a363f532138e524)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a363f532138e524)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a363f532138e524)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a363f532138e524)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a363f532138e524)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a363f532138e524)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a363f532138e524)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a363f532138e524)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a363f532138e524)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a363f532138e524)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a363f532138e524)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a363f532138e524)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a363f532138e524)]
    fn rust_0a363f532138e524(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a363f532138e524"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a363f532138e524(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A363F532138E524,
        GROUP_NAME,
        "count_rust_s_in_s_0a363f532138e524"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a363f532138e524)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a363f532138e524)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a363f532138e524)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a363f532138e524)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a363f532138e524)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a363f532138e524)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a363f532138e524)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a363f532138e524)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a363f532138e524)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a363f532138e524)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a363f532138e524)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a363f532138e524)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a363f532138e524)]
    fn reference_0a363f532138e524(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a363f532138e524"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7434aa2860068cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A7434AA2860068CF,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_a7434aa2860068cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a7434aa2860068cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7434aa2860068cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7434aa2860068cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7434aa2860068cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7434aa2860068cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7434aa2860068cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7434aa2860068cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7434aa2860068cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7434aa2860068cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7434aa2860068cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7434aa2860068cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7434aa2860068cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7434aa2860068cf)]
    fn native_a7434aa2860068cf(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7434aa2860068cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7434aa2860068cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7434AA2860068CF,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a7434aa2860068cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7434aa2860068cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7434aa2860068cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7434aa2860068cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7434aa2860068cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7434aa2860068cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7434aa2860068cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7434aa2860068cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7434aa2860068cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7434aa2860068cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7434aa2860068cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7434aa2860068cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7434aa2860068cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7434aa2860068cf)]
    fn rust_a7434aa2860068cf(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7434aa2860068cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7434aa2860068cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7434AA2860068CF,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a7434aa2860068cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7434aa2860068cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7434aa2860068cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7434aa2860068cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7434aa2860068cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7434aa2860068cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7434aa2860068cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7434aa2860068cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7434aa2860068cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7434aa2860068cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7434aa2860068cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7434aa2860068cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7434aa2860068cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7434aa2860068cf)]
    fn reference_a7434aa2860068cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7434aa2860068cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1477be2fc1f9bfe0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1477BE2FC1F9BFE0, GROUP_NAME, "count_pcre_d_1477be2fc1f9bfe0")]
    #[bench::empty(args = (0usize), setup = setup_native_1477be2fc1f9bfe0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1477be2fc1f9bfe0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1477be2fc1f9bfe0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1477be2fc1f9bfe0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1477be2fc1f9bfe0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1477be2fc1f9bfe0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1477be2fc1f9bfe0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1477be2fc1f9bfe0)]
    #[bench::space_run(args = (8usize), setup = setup_native_1477be2fc1f9bfe0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1477be2fc1f9bfe0)]
    #[bench::alternating(args = (10usize), setup = setup_native_1477be2fc1f9bfe0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1477be2fc1f9bfe0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1477be2fc1f9bfe0)]
    fn native_1477be2fc1f9bfe0(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1477be2fc1f9bfe0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1477be2fc1f9bfe0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1477BE2FC1F9BFE0, GROUP_NAME, "count_rust_d_1477be2fc1f9bfe0")]
    #[bench::empty(args = (0usize), setup = setup_rust_1477be2fc1f9bfe0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1477be2fc1f9bfe0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1477be2fc1f9bfe0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1477be2fc1f9bfe0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1477be2fc1f9bfe0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1477be2fc1f9bfe0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1477be2fc1f9bfe0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1477be2fc1f9bfe0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1477be2fc1f9bfe0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1477be2fc1f9bfe0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1477be2fc1f9bfe0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1477be2fc1f9bfe0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1477be2fc1f9bfe0)]
    fn rust_1477be2fc1f9bfe0(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1477be2fc1f9bfe0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1477be2fc1f9bfe0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1477BE2FC1F9BFE0,
        GROUP_NAME,
        "count_rust_d_1477be2fc1f9bfe0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1477be2fc1f9bfe0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1477be2fc1f9bfe0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1477be2fc1f9bfe0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1477be2fc1f9bfe0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1477be2fc1f9bfe0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1477be2fc1f9bfe0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1477be2fc1f9bfe0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1477be2fc1f9bfe0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1477be2fc1f9bfe0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1477be2fc1f9bfe0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1477be2fc1f9bfe0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1477be2fc1f9bfe0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1477be2fc1f9bfe0)]
    fn reference_1477be2fc1f9bfe0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1477be2fc1f9bfe0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cae8d219a6a54c20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_CAE8D219A6A54C20, GROUP_NAME, "count_pcre_0_9_cae8d219a6a54c20")]
    #[bench::empty(args = (0usize), setup = setup_native_cae8d219a6a54c20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cae8d219a6a54c20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cae8d219a6a54c20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cae8d219a6a54c20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cae8d219a6a54c20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cae8d219a6a54c20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cae8d219a6a54c20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cae8d219a6a54c20)]
    #[bench::space_run(args = (8usize), setup = setup_native_cae8d219a6a54c20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cae8d219a6a54c20)]
    #[bench::alternating(args = (10usize), setup = setup_native_cae8d219a6a54c20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cae8d219a6a54c20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cae8d219a6a54c20)]
    fn native_cae8d219a6a54c20(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cae8d219a6a54c20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cae8d219a6a54c20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CAE8D219A6A54C20, GROUP_NAME, "count_rust_0_9_cae8d219a6a54c20")]
    #[bench::empty(args = (0usize), setup = setup_rust_cae8d219a6a54c20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cae8d219a6a54c20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cae8d219a6a54c20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cae8d219a6a54c20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cae8d219a6a54c20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cae8d219a6a54c20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cae8d219a6a54c20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cae8d219a6a54c20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cae8d219a6a54c20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cae8d219a6a54c20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cae8d219a6a54c20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cae8d219a6a54c20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cae8d219a6a54c20)]
    fn rust_cae8d219a6a54c20(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cae8d219a6a54c20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cae8d219a6a54c20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAE8D219A6A54C20,
        GROUP_NAME,
        "count_rust_0_9_cae8d219a6a54c20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cae8d219a6a54c20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cae8d219a6a54c20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cae8d219a6a54c20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cae8d219a6a54c20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cae8d219a6a54c20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cae8d219a6a54c20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cae8d219a6a54c20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cae8d219a6a54c20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cae8d219a6a54c20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cae8d219a6a54c20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cae8d219a6a54c20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cae8d219a6a54c20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cae8d219a6a54c20)]
    fn reference_cae8d219a6a54c20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cae8d219a6a54c20"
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
                criterion::BenchmarkId::new(NATIVE_7EB6844752DE0C96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7eb6844752de0c96(regime);
                    bencher.iter(|| native_7eb6844752de0c96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EB6844752DE0C96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7eb6844752de0c96(regime);
                    bencher.iter(|| rust_7eb6844752de0c96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EB6844752DE0C96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7eb6844752de0c96(regime);
                    bencher.iter(|| reference_7eb6844752de0c96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC27FDD5BCF23532.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc27fdd5bcf23532(regime);
                    bencher.iter(|| native_cc27fdd5bcf23532(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC27FDD5BCF23532.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc27fdd5bcf23532(regime);
                    bencher.iter(|| rust_cc27fdd5bcf23532(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC27FDD5BCF23532.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc27fdd5bcf23532(regime);
                    bencher.iter(|| reference_cc27fdd5bcf23532(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D34C840E6698C0C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d34c840e6698c0c6(regime);
                    bencher.iter(|| native_d34c840e6698c0c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D34C840E6698C0C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d34c840e6698c0c6(regime);
                    bencher.iter(|| rust_d34c840e6698c0c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D34C840E6698C0C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d34c840e6698c0c6(regime);
                    bencher.iter(|| reference_d34c840e6698c0c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A40D03E458472208.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a40d03e458472208(regime);
                    bencher.iter(|| native_a40d03e458472208(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A40D03E458472208.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a40d03e458472208(regime);
                    bencher.iter(|| rust_a40d03e458472208(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A40D03E458472208.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a40d03e458472208(regime);
                    bencher.iter(|| reference_a40d03e458472208(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BCCBC64316F87494.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bccbc64316f87494(regime);
                    bencher.iter(|| native_bccbc64316f87494(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCCBC64316F87494.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bccbc64316f87494(regime);
                    bencher.iter(|| rust_bccbc64316f87494(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCCBC64316F87494.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bccbc64316f87494(regime);
                    bencher.iter(|| reference_bccbc64316f87494(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48AF9FE03082DFAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48af9fe03082dfaa(regime);
                    bencher.iter(|| native_48af9fe03082dfaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_48AF9FE03082DFAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_48af9fe03082dfaa(regime);
                    bencher.iter(|| rust_48af9fe03082dfaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_48AF9FE03082DFAA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_48af9fe03082dfaa(regime);
                    bencher.iter(|| reference_48af9fe03082dfaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_054C37F26E61DE4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_054c37f26e61de4a(regime);
                    bencher.iter(|| native_054c37f26e61de4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_054C37F26E61DE4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_054c37f26e61de4a(regime);
                    bencher.iter(|| rust_054c37f26e61de4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_054C37F26E61DE4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_054c37f26e61de4a(regime);
                    bencher.iter(|| reference_054c37f26e61de4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C24918D108E6982.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c24918d108e6982(regime);
                    bencher.iter(|| native_2c24918d108e6982(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C24918D108E6982.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c24918d108e6982(regime);
                    bencher.iter(|| rust_2c24918d108e6982(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C24918D108E6982.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c24918d108e6982(regime);
                    bencher.iter(|| reference_2c24918d108e6982(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A32D57415AF4A4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a32d57415af4a4e(regime);
                    bencher.iter(|| native_3a32d57415af4a4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A32D57415AF4A4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a32d57415af4a4e(regime);
                    bencher.iter(|| rust_3a32d57415af4a4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A32D57415AF4A4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a32d57415af4a4e(regime);
                    bencher.iter(|| reference_3a32d57415af4a4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5ADDAA85A586E55E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5addaa85a586e55e(regime);
                    bencher.iter(|| native_5addaa85a586e55e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5ADDAA85A586E55E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5addaa85a586e55e(regime);
                    bencher.iter(|| rust_5addaa85a586e55e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5ADDAA85A586E55E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5addaa85a586e55e(regime);
                    bencher.iter(|| reference_5addaa85a586e55e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_012480CFC414A5C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_012480cfc414a5c3(regime);
                    bencher.iter(|| native_012480cfc414a5c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_012480CFC414A5C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_012480cfc414a5c3(regime);
                    bencher.iter(|| rust_012480cfc414a5c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_012480CFC414A5C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_012480cfc414a5c3(regime);
                    bencher.iter(|| reference_012480cfc414a5c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_95ECFFE48E325372.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_95ecffe48e325372(regime);
                    bencher.iter(|| native_95ecffe48e325372(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95ECFFE48E325372.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95ecffe48e325372(regime);
                    bencher.iter(|| rust_95ecffe48e325372(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95ECFFE48E325372.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95ecffe48e325372(regime);
                    bencher.iter(|| reference_95ecffe48e325372(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4148EA0AF7919D38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4148ea0af7919d38(regime);
                    bencher.iter(|| native_4148ea0af7919d38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4148EA0AF7919D38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4148ea0af7919d38(regime);
                    bencher.iter(|| rust_4148ea0af7919d38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4148EA0AF7919D38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4148ea0af7919d38(regime);
                    bencher.iter(|| reference_4148ea0af7919d38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8F4B6BF4D0441ED8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8f4b6bf4d0441ed8(regime);
                    bencher.iter(|| native_8f4b6bf4d0441ed8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F4B6BF4D0441ED8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f4b6bf4d0441ed8(regime);
                    bencher.iter(|| rust_8f4b6bf4d0441ed8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F4B6BF4D0441ED8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f4b6bf4d0441ed8(regime);
                    bencher.iter(|| reference_8f4b6bf4d0441ed8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_396EA05A028B61FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_396ea05a028b61fa(regime);
                    bencher.iter(|| native_396ea05a028b61fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_396EA05A028B61FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_396ea05a028b61fa(regime);
                    bencher.iter(|| rust_396ea05a028b61fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_396EA05A028B61FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_396ea05a028b61fa(regime);
                    bencher.iter(|| reference_396ea05a028b61fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_661053CB2D1508E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_661053cb2d1508e5(regime);
                    bencher.iter(|| native_661053cb2d1508e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_661053CB2D1508E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_661053cb2d1508e5(regime);
                    bencher.iter(|| rust_661053cb2d1508e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_661053CB2D1508E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_661053cb2d1508e5(regime);
                    bencher.iter(|| reference_661053cb2d1508e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B54B00C6A666232F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b54b00c6a666232f(regime);
                    bencher.iter(|| native_b54b00c6a666232f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B54B00C6A666232F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b54b00c6a666232f(regime);
                    bencher.iter(|| rust_b54b00c6a666232f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B54B00C6A666232F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b54b00c6a666232f(regime);
                    bencher.iter(|| reference_b54b00c6a666232f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93454F87D983A99E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93454f87d983a99e(regime);
                    bencher.iter(|| native_93454f87d983a99e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93454F87D983A99E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93454f87d983a99e(regime);
                    bencher.iter(|| rust_93454f87d983a99e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93454F87D983A99E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93454f87d983a99e(regime);
                    bencher.iter(|| reference_93454f87d983a99e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F00BC739B215F131.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f00bc739b215f131(regime);
                    bencher.iter(|| native_f00bc739b215f131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F00BC739B215F131.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f00bc739b215f131(regime);
                    bencher.iter(|| rust_f00bc739b215f131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F00BC739B215F131.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f00bc739b215f131(regime);
                    bencher.iter(|| reference_f00bc739b215f131(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C7DF7CE5BDC56BA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c7df7ce5bdc56ba0(regime);
                    bencher.iter(|| native_c7df7ce5bdc56ba0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7DF7CE5BDC56BA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7df7ce5bdc56ba0(regime);
                    bencher.iter(|| rust_c7df7ce5bdc56ba0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7DF7CE5BDC56BA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7df7ce5bdc56ba0(regime);
                    bencher.iter(|| reference_c7df7ce5bdc56ba0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F562D8A81CAD91C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f562d8a81cad91c7(regime);
                    bencher.iter(|| native_f562d8a81cad91c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F562D8A81CAD91C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f562d8a81cad91c7(regime);
                    bencher.iter(|| rust_f562d8a81cad91c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F562D8A81CAD91C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f562d8a81cad91c7(regime);
                    bencher.iter(|| reference_f562d8a81cad91c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D0A35CF86687E522.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d0a35cf86687e522(regime);
                    bencher.iter(|| native_d0a35cf86687e522(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D0A35CF86687E522.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0a35cf86687e522(regime);
                    bencher.iter(|| rust_d0a35cf86687e522(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0A35CF86687E522.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0a35cf86687e522(regime);
                    bencher.iter(|| reference_d0a35cf86687e522(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92F54D477B252C7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92f54d477b252c7d(regime);
                    bencher.iter(|| native_92f54d477b252c7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92F54D477B252C7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92f54d477b252c7d(regime);
                    bencher.iter(|| rust_92f54d477b252c7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92F54D477B252C7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92f54d477b252c7d(regime);
                    bencher.iter(|| reference_92f54d477b252c7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A1E64C6288161C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a1e64c6288161c3(regime);
                    bencher.iter(|| native_1a1e64c6288161c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A1E64C6288161C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a1e64c6288161c3(regime);
                    bencher.iter(|| rust_1a1e64c6288161c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A1E64C6288161C3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a1e64c6288161c3(regime);
                    bencher.iter(|| reference_1a1e64c6288161c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D2AAD966EB646D44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d2aad966eb646d44(regime);
                    bencher.iter(|| native_d2aad966eb646d44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2AAD966EB646D44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2aad966eb646d44(regime);
                    bencher.iter(|| rust_d2aad966eb646d44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2AAD966EB646D44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2aad966eb646d44(regime);
                    bencher.iter(|| reference_d2aad966eb646d44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1DF6EB3CC7C958EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1df6eb3cc7c958ee(regime);
                    bencher.iter(|| native_1df6eb3cc7c958ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DF6EB3CC7C958EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1df6eb3cc7c958ee(regime);
                    bencher.iter(|| rust_1df6eb3cc7c958ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DF6EB3CC7C958EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1df6eb3cc7c958ee(regime);
                    bencher.iter(|| reference_1df6eb3cc7c958ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C0FF51AB753EE528.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c0ff51ab753ee528(regime);
                    bencher.iter(|| native_c0ff51ab753ee528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0FF51AB753EE528.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0ff51ab753ee528(regime);
                    bencher.iter(|| rust_c0ff51ab753ee528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0FF51AB753EE528.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0ff51ab753ee528(regime);
                    bencher.iter(|| reference_c0ff51ab753ee528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5727A8CC552E3C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5727a8cc552e3c9(regime);
                    bencher.iter(|| native_e5727a8cc552e3c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5727A8CC552E3C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5727a8cc552e3c9(regime);
                    bencher.iter(|| rust_e5727a8cc552e3c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5727A8CC552E3C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5727a8cc552e3c9(regime);
                    bencher.iter(|| reference_e5727a8cc552e3c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A363F532138E524.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a363f532138e524(regime);
                    bencher.iter(|| native_0a363f532138e524(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A363F532138E524.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a363f532138e524(regime);
                    bencher.iter(|| rust_0a363f532138e524(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A363F532138E524.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a363f532138e524(regime);
                    bencher.iter(|| reference_0a363f532138e524(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7434AA2860068CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7434aa2860068cf(regime);
                    bencher.iter(|| native_a7434aa2860068cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7434AA2860068CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7434aa2860068cf(regime);
                    bencher.iter(|| rust_a7434aa2860068cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7434AA2860068CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7434aa2860068cf(regime);
                    bencher.iter(|| reference_a7434aa2860068cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1477BE2FC1F9BFE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1477be2fc1f9bfe0(regime);
                    bencher.iter(|| native_1477be2fc1f9bfe0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1477BE2FC1F9BFE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1477be2fc1f9bfe0(regime);
                    bencher.iter(|| rust_1477be2fc1f9bfe0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1477BE2FC1F9BFE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1477be2fc1f9bfe0(regime);
                    bencher.iter(|| reference_1477be2fc1f9bfe0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CAE8D219A6A54C20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cae8d219a6a54c20(regime);
                    bencher.iter(|| native_cae8d219a6a54c20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAE8D219A6A54C20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cae8d219a6a54c20(regime);
                    bencher.iter(|| rust_cae8d219a6a54c20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAE8D219A6A54C20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cae8d219a6a54c20(regime);
                    bencher.iter(|| reference_cae8d219a6a54c20(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_7EB6844752DE0C96 , RUST_7EB6844752DE0C96 , REFERENCE_7EB6844752DE0C96 , NATIVE_CC27FDD5BCF23532 , RUST_CC27FDD5BCF23532 , REFERENCE_CC27FDD5BCF23532 , NATIVE_D34C840E6698C0C6 , RUST_D34C840E6698C0C6 , REFERENCE_D34C840E6698C0C6 , NATIVE_A40D03E458472208 , RUST_A40D03E458472208 , REFERENCE_A40D03E458472208 , NATIVE_BCCBC64316F87494 , RUST_BCCBC64316F87494 , REFERENCE_BCCBC64316F87494 , NATIVE_48AF9FE03082DFAA , RUST_48AF9FE03082DFAA , REFERENCE_48AF9FE03082DFAA , NATIVE_054C37F26E61DE4A , RUST_054C37F26E61DE4A , REFERENCE_054C37F26E61DE4A , NATIVE_2C24918D108E6982 , RUST_2C24918D108E6982 , REFERENCE_2C24918D108E6982 , NATIVE_3A32D57415AF4A4E , RUST_3A32D57415AF4A4E , REFERENCE_3A32D57415AF4A4E , NATIVE_5ADDAA85A586E55E , RUST_5ADDAA85A586E55E , REFERENCE_5ADDAA85A586E55E , NATIVE_012480CFC414A5C3 , RUST_012480CFC414A5C3 , REFERENCE_012480CFC414A5C3 , NATIVE_95ECFFE48E325372 , RUST_95ECFFE48E325372 , REFERENCE_95ECFFE48E325372 , NATIVE_4148EA0AF7919D38 , RUST_4148EA0AF7919D38 , REFERENCE_4148EA0AF7919D38 , NATIVE_8F4B6BF4D0441ED8 , RUST_8F4B6BF4D0441ED8 , REFERENCE_8F4B6BF4D0441ED8 , NATIVE_396EA05A028B61FA , RUST_396EA05A028B61FA , REFERENCE_396EA05A028B61FA , NATIVE_661053CB2D1508E5 , RUST_661053CB2D1508E5 , REFERENCE_661053CB2D1508E5 , NATIVE_B54B00C6A666232F , RUST_B54B00C6A666232F , REFERENCE_B54B00C6A666232F , NATIVE_93454F87D983A99E , RUST_93454F87D983A99E , REFERENCE_93454F87D983A99E , NATIVE_F00BC739B215F131 , RUST_F00BC739B215F131 , REFERENCE_F00BC739B215F131 , NATIVE_C7DF7CE5BDC56BA0 , RUST_C7DF7CE5BDC56BA0 , REFERENCE_C7DF7CE5BDC56BA0 , NATIVE_F562D8A81CAD91C7 , RUST_F562D8A81CAD91C7 , REFERENCE_F562D8A81CAD91C7 , NATIVE_D0A35CF86687E522 , RUST_D0A35CF86687E522 , REFERENCE_D0A35CF86687E522 , NATIVE_92F54D477B252C7D , RUST_92F54D477B252C7D , REFERENCE_92F54D477B252C7D , NATIVE_1A1E64C6288161C3 , RUST_1A1E64C6288161C3 , REFERENCE_1A1E64C6288161C3 , NATIVE_D2AAD966EB646D44 , RUST_D2AAD966EB646D44 , REFERENCE_D2AAD966EB646D44 , NATIVE_1DF6EB3CC7C958EE , RUST_1DF6EB3CC7C958EE , REFERENCE_1DF6EB3CC7C958EE , NATIVE_C0FF51AB753EE528 , RUST_C0FF51AB753EE528 , REFERENCE_C0FF51AB753EE528 , NATIVE_E5727A8CC552E3C9 , RUST_E5727A8CC552E3C9 , REFERENCE_E5727A8CC552E3C9 , NATIVE_0A363F532138E524 , RUST_0A363F532138E524 , REFERENCE_0A363F532138E524 , NATIVE_A7434AA2860068CF , RUST_A7434AA2860068CF , REFERENCE_A7434AA2860068CF , NATIVE_1477BE2FC1F9BFE0 , RUST_1477BE2FC1F9BFE0 , REFERENCE_1477BE2FC1F9BFE0 , NATIVE_CAE8D219A6A54C20 , RUST_CAE8D219A6A54C20 , REFERENCE_CAE8D219A6A54C20] , } , } ,);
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
