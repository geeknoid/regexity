//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_alternation_unicode_000";
regexity::regex!(
    Native0,
    "(:(\\S*?)(?:(?:\\-)(emoji|text))?:)",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(:(\\S*?)(?:(?:\\-)(emoji|text))?:)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?x)(\n              (?:\n                ada?   # ATA/SATA disk device\n                |a?cd  # SCSI CDROM drive\n                |amrd  # AMI MegaRAID drive\n                |da    # SCSI disk device\n                |idad  # Compaq RAID array\n                |ipsd  # IBM ServeRAID RAID array\n                |md    # md(4) disk device\n                |mfid  # LSI MegaRAID SAS array\n                |mlxd  # Mylex RAID disk\n                |twed  # 3ware ATA RAID array\n                |vtbd  # VirtIO Block Device\n              )\\d+[ps]\\d+\\w*\n            )\n            ",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?x)(\n              (?:\n                ada?   # ATA/SATA disk device\n                |a?cd  # SCSI CDROM drive\n                |amrd  # AMI MegaRAID drive\n                |da    # SCSI disk device\n                |idad  # Compaq RAID array\n                |ipsd  # IBM ServeRAID RAID array\n                |md    # md(4) disk device\n                |mfid  # LSI MegaRAID SAS array\n                |mlxd  # Mylex RAID disk\n                |twed  # 3ware ATA RAID array\n                |vtbd  # VirtIO Block Device\n              )\\d+[ps]\\d+\\w*\n            )\n            ",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?x)(\n              (?:\n                ada?   # ATA/SATA disk device\n                |da    # SCSI disk device\n                |a?cd  # SCSI CDROM drive\n                |amrd  # AMI MegaRAID drive\n                |idad  # Compaq RAID array\n                |ipsd  # IBM ServeRAID RAID array\n                |md    # md(4) disk device\n                |mfid  # LSI MegaRAID SAS array\n                |mlxd  # Mylex RAID disk\n                |twed  # 3ware ATA RAID array\n                |vtbd  # VirtIO Block Device\n              )\\d+\n            )\n            ",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?x)(\n              (?:\n                ada?   # ATA/SATA disk device\n                |da    # SCSI disk device\n                |a?cd  # SCSI CDROM drive\n                |amrd  # AMI MegaRAID drive\n                |idad  # Compaq RAID array\n                |ipsd  # IBM ServeRAID RAID array\n                |md    # md(4) disk device\n                |mfid  # LSI MegaRAID SAS array\n                |mlxd  # Mylex RAID disk\n                |twed  # 3ware ATA RAID array\n                |vtbd  # VirtIO Block Device\n              )\\d+\n            )\n            ",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "((?:台北|臺北|新北|桃園|台中|臺中|台南|臺南|高雄|基隆|新竹|苗栗|彰化|南投|雲林|嘉義|屏東|宜蘭|花蓮|台東|臺東|澎湖|金門|連江)[縣市][^，,。；;\\n]{0,35}(?:路|街|大道|巷|弄|段)[^，,。；;\\n]{0,25}號)",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "((?:台北|臺北|新北|桃園|台中|臺中|台南|臺南|高雄|基隆|新竹|苗栗|彰化|南投|雲林|嘉義|屏東|宜蘭|花蓮|台東|臺東|澎湖|金門|連江)[縣市][^，,。；;\\n]{0,35}(?:路|街|大道|巷|弄|段)[^，,。；;\\n]{0,25}號)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(\\d+ | [a-z]+ | \\.)", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(\\d+ | [a-z]+ | \\.)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(\\d+ | [a-z]+ | \\.| -)", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(\\d+ | [a-z]+ | \\.| -)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?ix)(summary|finding|critical|session_|gaps?[-_]filled|quick[-_]reference|deliverables?|status[-_]report|progress[-_]report|wrap[-_]up|completion[-_]report|implementation[-_]summary|final[-_]summary)",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(?ix)(summary|finding|critical|session_|gaps?[-_]filled|quick[-_]reference|deliverables?|status[-_]report|progress[-_]report|wrap[-_]up|completion[-_]report|implementation[-_]summary|final[-_]summary)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(\".*?\"|\\'.*?\\')", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(\".*?\"|\\'.*?\\')", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(\\[.*\\]|[^:]*)", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(\\[.*\\]|[^:]*)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(,\\sor\\s|\\sor\\s|\\sof\\s|:\\s|\\sto\\s|,\\sand\\s|\\sand\\s|,\\s|[{]|[}]|\"(?:\\\\\"|[^\"])*\"|'(?:\\\\'|[^'])*')",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(,\\sor\\s|\\sor\\s|\\sof\\s|:\\s|\\sto\\s|,\\sand\\s|\\sand\\s|,\\s|[{]|[}]|\"(?:\\\\\"|[^\"])*\"|'(?:\\\\'|[^'])*')",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "([a-zA-Z0-9_]+|[^a-zA-Z0-9_\\s]+)",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "([a-zA-Z0-9_]+|[^a-zA-Z0-9_\\s]+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(\\.|!|\\s\\(|:\\s)", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(\\.|!|\\s\\(|:\\s)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(gkr-pam|pam_kwallet|Failed to connect to bus|GLib-GObject|Unable to autolaunch|gnome-keyring|dbus-daemon.*Activating|kwin_.*: Xwayland|systemd-coredump.*Process \\d+ .* dumped core)",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(gkr-pam|pam_kwallet|Failed to connect to bus|GLib-GObject|Unable to autolaunch|gnome-keyring|dbus-daemon.*Activating|kwin_.*: Xwayland|systemd-coredump.*Process \\d+ .* dumped core)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "((txtUid|username|user|name)=(.*?))&",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "((txtUid|username|user|name)=(.*?))&",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "((txtPwd|password|pwd|passwd)=(.*?))&",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "((txtPwd|password|pwd|passwd)=(.*?))&",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "((?:/|--|-|\\+)?[^\\s=]+)(=?\\s*.*)",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "((?:/|--|-|\\+)?[^\\s=]+)(=?\\s*.*)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(!\\[[^\\]]*\\]\\([^\\s)]+)\\s+=\\d+(?:%x|x)(\\))",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(!\\[[^\\]]*\\]\\([^\\s)]+)\\s+=\\d+(?:%x|x)(\\))",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "((?:source|lightbox)=\")(media/[^\"]+)(\")",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "((?:source|lightbox)=\")(media/[^\"]+)(\")",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(\\w+)[-_](release|version)", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(\\w+)[-_](release|version)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(\\S+)\\.attention\\.self\\.(key|value|query)\\.(bias|weight)",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(\\S+)\\.attention\\.self\\.(key|value|query)\\.(bias|weight)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(?P<hour>\\d{1,2}):(?P<minute>\\d{2})\\s*(?P<meridiem>am|pm)\\s+on\\s+(?P<day>\\d{1,2})\\s+(?P<month>[A-Za-z]+),?\\s+(?P<year>\\d{4})",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(?P<hour>\\d{1,2}):(?P<minute>\\d{2})\\s*(?P<meridiem>am|pm)\\s+on\\s+(?P<day>\\d{1,2})\\s+(?P<month>[A-Za-z]+),?\\s+(?P<year>\\d{4})",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(?P<type>)\"(?:sources|files|renditions)\":\\s*(?P<json_data>\\[[^\\]]+\\])",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(?P<type>)\"(?:sources|files|renditions)\":\\s*(?P<json_data>\\[[^\\]]+\\])",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "((http|ftp)s?:\\/\\/|www.)[\\w/\\-?=%.:@]+\\.[\\w/\\-&?=%.,':;~!@#$*()\\[\\]]+",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "((http|ftp)s?:\\/\\/|www.)[\\w/\\-?=%.:@]+\\.[\\w/\\-&?=%.,':;~!@#$*()\\[\\]]+",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(?P<message>(request|response)-body|(tcp|udp|websocket)-message) \\((?P<contentview>.+)\\)",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(?P<message>(request|response)-body|(tcp|udp|websocket)-message) \\((?P<contentview>.+)\\)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(\\s*&|)(?P<line>.*)", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(\\s*&|)(?P<line>.*)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "(\\'[^\\']*\\'|\"[^\"]*\")\\s*", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "(\\'[^\\']*\\'|\"[^\"]*\")\\s*", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(token|bearer)\\s+(.+)", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(token|bearer)\\s+(.+)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(datetime64|M8)\\[(?P<unit>.+), (?P<tz>.+)\\]",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(datetime64|M8)\\[(?P<unit>.+), (?P<tz>.+)\\]",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(Blacker|Whiter)\\((\\w+)\\,\\s?([0-9.]+)\\)",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(Blacker|Whiter)\\((\\w+)\\,\\s?([0-9.]+)\\)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(Personal|Regular|Large|Small|Medium)\\s*\\u20b9\\s*([\\d,]+)",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(Personal|Regular|Large|Small|Medium)\\s*\\u20b9\\s*([\\d,]+)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(mapperprop|mapper|mapper_selectable|table|column|session|attribute|engine):(.*)",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(mapperprop|mapper|mapper_selectable|table|column|session|attribute|engine):(.*)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\S+\\|(O|[IB]-\\S+)", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\S+\\|(O|[IB]-\\S+)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 759usize,
        id: "8d967698e36ab077",
        pattern: "(:(\\S*?)(?:(?:\\-)(emoji|text))?:)",
        engine: "Python re",
        url: "https://github.com/Textualize/rich/blob/9d8f9a372cc5916fd4781fec207ced7ddac2f08f/rich/_emoji_replace.py#L12",
        dialect: "python",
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
        index: 1764usize,
        id: "e1899767bbcd15b0",
        pattern: "(?x)(\n              (?:\n                ada?   # ATA/SATA disk device\n                |a?cd  # SCSI CDROM drive\n                |amrd  # AMI MegaRAID drive\n                |da    # SCSI disk device\n                |idad  # Compaq RAID array\n                |ipsd  # IBM ServeRAID RAID array\n                |md    # md(4) disk device\n                |mfid  # LSI MegaRAID SAS array\n                |mlxd  # Mylex RAID disk\n                |twed  # 3ware ATA RAID array\n                |vtbd  # VirtIO Block Device\n              )\\d+[ps]\\d+\\w*\n            )\n            ",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/hardware/freebsd.py#L195",
        dialect: "python",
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
        index: 1765usize,
        id: "ef017a3af1853de7",
        pattern: "(?x)(\n              (?:\n                ada?   # ATA/SATA disk device\n                |da    # SCSI disk device\n                |a?cd  # SCSI CDROM drive\n                |amrd  # AMI MegaRAID drive\n                |idad  # Compaq RAID array\n                |ipsd  # IBM ServeRAID RAID array\n                |md    # md(4) disk device\n                |mfid  # LSI MegaRAID SAS array\n                |mlxd  # Mylex RAID disk\n                |twed  # 3ware ATA RAID array\n                |vtbd  # VirtIO Block Device\n              )\\d+\n            )\n            ",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/facts/hardware/freebsd.py#L176",
        dialect: "python",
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
        index: 15369usize,
        id: "a62e85ca4b5e1afe",
        pattern: "((?:台北|臺北|新北|桃園|台中|臺中|台南|臺南|高雄|基隆|新竹|苗栗|彰化|南投|雲林|嘉義|屏東|宜蘭|花蓮|台東|臺東|澎湖|金門|連江)[縣市][^，,。；;\\n]{0,35}(?:路|街|大道|巷|弄|段)[^，,。；;\\n]{0,25}號)",
        engine: "Python re",
        url: "https://github.com/dannytsao/PersonalKM/blob/71941a55f6dd4254e8f906de8990cc01ea8cec31/src/personalkm/capture/link_processor.py#L90",
        dialect: "python",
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
        index: 2715usize,
        id: "8f0f3fd0f3d48ad6",
        pattern: "(\\d+ | [a-z]+ | \\.)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/compat/version.py#L303",
        dialect: "python",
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
        index: 2716usize,
        id: "0b9e90028093548d",
        pattern: "(\\d+ | [a-z]+ | \\.| -)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_utils/_pep440.py#L197",
        dialect: "python",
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
        index: 15048usize,
        id: "eac31de1762e1e63",
        pattern: "(?ix)(summary|finding|critical|session_|gaps?[-_]filled|quick[-_]reference|deliverables?|status[-_]report|progress[-_]report|wrap[-_]up|completion[-_]report|implementation[-_]summary|final[-_]summary)",
        engine: "Python re",
        url: "https://github.com/HarnessLab/claw-code-agent/blob/167571da895b2a1a9e36ecfae2876984cef65e0d/src/agent_tools.py#L1417",
        dialect: "python",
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
        index: 504usize,
        id: "2eab58512fc5bbfc",
        pattern: "(\".*?\"|\\'.*?\\')",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/formats/css.py#L145",
        dialect: "python",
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
        index: 2682usize,
        id: "d0c237b4359bd816",
        pattern: "(\\[.*\\]|[^:]*)",
        engine: "Python re",
        url: "https://github.com/encode/httpx/blob/b5addb64f0161ff6bfe94c124ef76f6a1fba5254/httpx/_urlparse.py#L147",
        dialect: "python",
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
        index: 614usize,
        id: "cc5d8c5e1617308c",
        pattern: "(,\\sor\\s|\\sor\\s|\\sof\\s|:\\s|\\sto\\s|,\\sand\\s|\\sand\\s|,\\s|[{]|[}]|\"(?:\\\\\"|[^\"])*\"|'(?:\\\\'|[^'])*')",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/napoleon/docstring.py#L47",
        dialect: "python",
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
        index: 15373usize,
        id: "c0f1235f52686629",
        pattern: "([a-zA-Z0-9_]+|[^a-zA-Z0-9_\\s]+)",
        engine: "Python re",
        url: "https://github.com/Narayan201120/promptops/blob/3e0b002bfa22ec79e006cf943e4103abf69334e9/backend/.venv/Lib/site-packages/prompt_toolkit/document.py#L26",
        dialect: "python",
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
        index: 2633usize,
        id: "ceca0a05f5bdd933",
        pattern: "(\\.|!|\\s\\(|:\\s)",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/_internal/_templating/_jinja_plugins.py#L369",
        dialect: "python",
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
        index: 15495usize,
        id: "248b3bedd7c0f716",
        pattern: "(gkr-pam|pam_kwallet|Failed to connect to bus|GLib-GObject|Unable to autolaunch|gnome-keyring|dbus-daemon.*Activating|kwin_.*: Xwayland|systemd-coredump.*Process \\d+ .* dumped core)",
        engine: "Python re",
        url: "https://github.com/ToonTamilIndia/toony/blob/3126dd122055d9c9c987df17d5ee7529d4d626b9/toony/tools/logs.py#L22",
        dialect: "python",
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
        index: 14909usize,
        id: "a12f952b530fc368",
        pattern: "((txtUid|username|user|name)=(.*?))&",
        engine: "Python re",
        url: "https://github.com/HatBoy/Pcap-Analyzer/blob/70a97b9180033aa5df72ad0960a74980852b98d6/app/utils/except_info.py#L60",
        dialect: "python",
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
        index: 14910usize,
        id: "a65acf4c8787cabf",
        pattern: "((txtPwd|password|pwd|passwd)=(.*?))&",
        engine: "Python re",
        url: "https://github.com/HatBoy/Pcap-Analyzer/blob/70a97b9180033aa5df72ad0960a74980852b98d6/app/utils/except_info.py#L61",
        dialect: "python",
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
        index: 547usize,
        id: "13fa18842800abc3",
        pattern: "((?:/|--|-|\\+)?[^\\s=]+)(=?\\s*.*)",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/domains/std/__init__.py#L43",
        dialect: "python",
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
        index: 14950usize,
        id: "76f16dd947c40046",
        pattern: "(!\\[[^\\]]*\\]\\([^\\s)]+)\\s+=\\d+(?:%x|x)(\\))",
        engine: "Python re",
        url: "https://github.com/SigProfilerSuite/SigProfilerMatrixGenerator/blob/c790cd11f3e3b652552111048d3202008bf0afc1/mkdocs_hooks.py#L9",
        dialect: "python",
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
        index: 15358usize,
        id: "065df9f1732a1a87",
        pattern: "((?:source|lightbox)=\")(media/[^\"]+)(\")",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L688",
        dialect: "python",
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
        index: 2859usize,
        id: "7c8607736d8b9d7e",
        pattern: "(\\w+)[-_](release|version)",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/compat.py#L425",
        dialect: "python",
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
        index: 2661usize,
        id: "94695f4d787211a7",
        pattern: "(\\S+)\\.attention\\.self\\.(key|value|query)\\.(bias|weight)",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/models/bert/convert_bert_original_tf2_checkpoint_to_pytorch.py#L196",
        dialect: "python",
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
        index: 15512usize,
        id: "e40bc8203c9ed639",
        pattern: "(?P<hour>\\d{1,2}):(?P<minute>\\d{2})\\s*(?P<meridiem>am|pm)\\s+on\\s+(?P<day>\\d{1,2})\\s+(?P<month>[A-Za-z]+),?\\s+(?P<year>\\d{4})",
        engine: "Python re",
        url: "https://github.com/KimFischer99/Meno/blob/d5d4cdd4c3abde2ee571039ff7dc5fa80b956170/benchmarks/convert_locomo_corpus.py#L59",
        dialect: "python",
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
        index: 1417usize,
        id: "dedca87851b43ca5",
        pattern: "(?P<type>)\"(?:sources|files|renditions)\":\\s*(?P<json_data>\\[[^\\]]+\\])",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/abc.py#L132",
        dialect: "python",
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
        index: 606usize,
        id: "e55abb2285652729",
        pattern: "((http|ftp)s?:\\/\\/|www.)[\\w/\\-?=%.:@]+\\.[\\w/\\-&?=%.,':;~!@#$*()\\[\\]]+",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/formats/style_render.py#L1979",
        dialect: "python",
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
        index: 1403usize,
        id: "9a1858470489feee",
        pattern: "(?P<message>(request|response)-body|(tcp|udp|websocket)-message) \\((?P<contentview>.+)\\)",
        engine: "Python re",
        url: "https://github.com/mitmproxy/mitmproxy/blob/2ac5b089d953585c66026a53f678270e094e48e5/mitmproxy/tools/console/consoleaddons.py#L501",
        dialect: "python",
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
        index: 2822usize,
        id: "a780bf93d700fc9b",
        pattern: "(\\s*&|)(?P<line>.*)",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L382",
        dialect: "python",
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
        index: 2591usize,
        id: "d51566316a0c73e6",
        pattern: "(\\'[^\\']*\\'|\"[^\"]*\")\\s*",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/_markupbase.py#L11",
        dialect: "python",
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
        index: 3219usize,
        id: "b9593246ac4e9c20",
        pattern: "(token|bearer)\\s+(.+)",
        engine: "Python re",
        url: "https://github.com/jupyter/jupyter_server/blob/14b40e6717b4093628a748fd46ca86570405bc70/jupyter_server/auth/identity.py#L466",
        dialect: "python",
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
        index: 3036usize,
        id: "1b28c68a79063fe6",
        pattern: "(datetime64|M8)\\[(?P<unit>.+), (?P<tz>.+)\\]",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/core/dtypes/dtypes.py#L769",
        dialect: "python",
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
        index: 15141usize,
        id: "881d2080fb415ca3",
        pattern: "(Blacker|Whiter)\\((\\w+)\\,\\s?([0-9.]+)\\)",
        engine: "Python re",
        url: "https://github.com/ledesmabrr/StiloTradi/blob/4cd2816807f5272e88d8c4a27718a93931c3995d/Lib/site-packages/reportlab/lib/colors.py#L881",
        dialect: "python",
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
        index: 15165usize,
        id: "20d0426f7236225d",
        pattern: "(Personal|Regular|Large|Small|Medium)\\s*\\u20b9\\s*([\\d,]+)",
        engine: "Python re",
        url: "https://github.com/intel-retail/voice-enabled-interactions/blob/c6c7309d634c4af36f3701c7e8bc960bdfe79d04/smart-kiosk-assistant/rag-service/scripts/generate_sample_qna.py#L356",
        dialect: "python",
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
        index: 3145usize,
        id: "df61fea2f53172be",
        pattern: "(mapperprop|mapper|mapper_selectable|table|column|session|attribute|engine):(.*)",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/ext/serializer.py#L119",
        dialect: "python",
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
        index: 7301usize,
        id: "33fc6b55c956fa85",
        pattern: "\\S+\\|(O|[IB]-\\S+)",
        engine: "Python re",
        url: "https://github.com/explosion/spaCy/blob/26b4d1dc04a812f426e4bef3e8a1b6f159d6f048/spacy/cli/convert.py#L213",
        dialect: "python",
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
    fn setup_native_8d967698e36ab077(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D967698E36AB077,
        GROUP_NAME,
        "count_python_s_emoji_text_8d967698e36ab077"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d967698e36ab077)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d967698e36ab077)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d967698e36ab077)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d967698e36ab077)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d967698e36ab077)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d967698e36ab077)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d967698e36ab077)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d967698e36ab077)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d967698e36ab077)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d967698e36ab077)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d967698e36ab077)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d967698e36ab077)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d967698e36ab077)]
    fn native_8d967698e36ab077(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d967698e36ab077"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d967698e36ab077(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D967698E36AB077,
        GROUP_NAME,
        "count_rust_s_emoji_text_8d967698e36ab077"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d967698e36ab077)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d967698e36ab077)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d967698e36ab077)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d967698e36ab077)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d967698e36ab077)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d967698e36ab077)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d967698e36ab077)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d967698e36ab077)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d967698e36ab077)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d967698e36ab077)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d967698e36ab077)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d967698e36ab077)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d967698e36ab077)]
    fn rust_8d967698e36ab077(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d967698e36ab077"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d967698e36ab077(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D967698E36AB077,
        GROUP_NAME,
        "count_rust_s_emoji_text_8d967698e36ab077"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d967698e36ab077)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d967698e36ab077)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d967698e36ab077)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d967698e36ab077)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d967698e36ab077)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d967698e36ab077)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d967698e36ab077)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d967698e36ab077)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d967698e36ab077)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d967698e36ab077)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d967698e36ab077)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d967698e36ab077)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d967698e36ab077)]
    fn reference_8d967698e36ab077(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d967698e36ab077"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e1899767bbcd15b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E1899767BBCD15B0,
        GROUP_NAME,
        "count_python_x_ada_ata_sata_e1899767bbcd15b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e1899767bbcd15b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1899767bbcd15b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1899767bbcd15b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1899767bbcd15b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1899767bbcd15b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1899767bbcd15b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1899767bbcd15b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1899767bbcd15b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1899767bbcd15b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1899767bbcd15b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1899767bbcd15b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1899767bbcd15b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1899767bbcd15b0)]
    fn native_e1899767bbcd15b0(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1899767bbcd15b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1899767bbcd15b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1899767BBCD15B0,
        GROUP_NAME,
        "count_rust_x_ada_ata_sata_e1899767bbcd15b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1899767bbcd15b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1899767bbcd15b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1899767bbcd15b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1899767bbcd15b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1899767bbcd15b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1899767bbcd15b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1899767bbcd15b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1899767bbcd15b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1899767bbcd15b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1899767bbcd15b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1899767bbcd15b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1899767bbcd15b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1899767bbcd15b0)]
    fn rust_e1899767bbcd15b0(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1899767bbcd15b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1899767bbcd15b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1899767BBCD15B0,
        GROUP_NAME,
        "count_rust_x_ada_ata_sata_e1899767bbcd15b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1899767bbcd15b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1899767bbcd15b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1899767bbcd15b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1899767bbcd15b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1899767bbcd15b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1899767bbcd15b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1899767bbcd15b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1899767bbcd15b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1899767bbcd15b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1899767bbcd15b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1899767bbcd15b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1899767bbcd15b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1899767bbcd15b0)]
    fn reference_e1899767bbcd15b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1899767bbcd15b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef017a3af1853de7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF017A3AF1853DE7,
        GROUP_NAME,
        "count_python_x_ada_ata_sata_ef017a3af1853de7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef017a3af1853de7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef017a3af1853de7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef017a3af1853de7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef017a3af1853de7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef017a3af1853de7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef017a3af1853de7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef017a3af1853de7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef017a3af1853de7)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef017a3af1853de7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef017a3af1853de7)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef017a3af1853de7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef017a3af1853de7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef017a3af1853de7)]
    fn native_ef017a3af1853de7(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef017a3af1853de7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef017a3af1853de7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF017A3AF1853DE7,
        GROUP_NAME,
        "count_rust_x_ada_ata_sata_ef017a3af1853de7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef017a3af1853de7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef017a3af1853de7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef017a3af1853de7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef017a3af1853de7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef017a3af1853de7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef017a3af1853de7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef017a3af1853de7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef017a3af1853de7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef017a3af1853de7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef017a3af1853de7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef017a3af1853de7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef017a3af1853de7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef017a3af1853de7)]
    fn rust_ef017a3af1853de7(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef017a3af1853de7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef017a3af1853de7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF017A3AF1853DE7,
        GROUP_NAME,
        "count_rust_x_ada_ata_sata_ef017a3af1853de7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef017a3af1853de7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef017a3af1853de7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef017a3af1853de7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef017a3af1853de7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef017a3af1853de7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef017a3af1853de7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef017a3af1853de7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef017a3af1853de7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef017a3af1853de7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef017a3af1853de7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef017a3af1853de7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef017a3af1853de7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef017a3af1853de7)]
    fn reference_ef017a3af1853de7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef017a3af1853de7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a62e85ca4b5e1afe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A62E85CA4B5E1AFE,
        GROUP_NAME,
        "count_python_n_0_35_n_a62e85ca4b5e1afe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a62e85ca4b5e1afe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a62e85ca4b5e1afe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a62e85ca4b5e1afe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a62e85ca4b5e1afe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a62e85ca4b5e1afe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a62e85ca4b5e1afe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a62e85ca4b5e1afe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a62e85ca4b5e1afe)]
    #[bench::space_run(args = (8usize), setup = setup_native_a62e85ca4b5e1afe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a62e85ca4b5e1afe)]
    #[bench::alternating(args = (10usize), setup = setup_native_a62e85ca4b5e1afe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a62e85ca4b5e1afe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a62e85ca4b5e1afe)]
    fn native_a62e85ca4b5e1afe(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a62e85ca4b5e1afe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a62e85ca4b5e1afe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A62E85CA4B5E1AFE,
        GROUP_NAME,
        "count_rust_n_0_35_n_a62e85ca4b5e1afe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a62e85ca4b5e1afe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a62e85ca4b5e1afe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a62e85ca4b5e1afe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a62e85ca4b5e1afe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a62e85ca4b5e1afe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a62e85ca4b5e1afe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a62e85ca4b5e1afe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a62e85ca4b5e1afe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a62e85ca4b5e1afe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a62e85ca4b5e1afe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a62e85ca4b5e1afe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a62e85ca4b5e1afe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a62e85ca4b5e1afe)]
    fn rust_a62e85ca4b5e1afe(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a62e85ca4b5e1afe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a62e85ca4b5e1afe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A62E85CA4B5E1AFE,
        GROUP_NAME,
        "count_rust_n_0_35_n_a62e85ca4b5e1afe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a62e85ca4b5e1afe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a62e85ca4b5e1afe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a62e85ca4b5e1afe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a62e85ca4b5e1afe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a62e85ca4b5e1afe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a62e85ca4b5e1afe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a62e85ca4b5e1afe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a62e85ca4b5e1afe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a62e85ca4b5e1afe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a62e85ca4b5e1afe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a62e85ca4b5e1afe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a62e85ca4b5e1afe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a62e85ca4b5e1afe)]
    fn reference_a62e85ca4b5e1afe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a62e85ca4b5e1afe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8f0f3fd0f3d48ad6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8F0F3FD0F3D48AD6,
        GROUP_NAME,
        "count_python_d_a_z_8f0f3fd0f3d48ad6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8f0f3fd0f3d48ad6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8f0f3fd0f3d48ad6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8f0f3fd0f3d48ad6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8f0f3fd0f3d48ad6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8f0f3fd0f3d48ad6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8f0f3fd0f3d48ad6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8f0f3fd0f3d48ad6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8f0f3fd0f3d48ad6)]
    #[bench::space_run(args = (8usize), setup = setup_native_8f0f3fd0f3d48ad6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8f0f3fd0f3d48ad6)]
    #[bench::alternating(args = (10usize), setup = setup_native_8f0f3fd0f3d48ad6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8f0f3fd0f3d48ad6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8f0f3fd0f3d48ad6)]
    fn native_8f0f3fd0f3d48ad6(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8f0f3fd0f3d48ad6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f0f3fd0f3d48ad6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8F0F3FD0F3D48AD6, GROUP_NAME, "count_rust_d_a_z_8f0f3fd0f3d48ad6")]
    #[bench::empty(args = (0usize), setup = setup_rust_8f0f3fd0f3d48ad6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f0f3fd0f3d48ad6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f0f3fd0f3d48ad6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f0f3fd0f3d48ad6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f0f3fd0f3d48ad6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f0f3fd0f3d48ad6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f0f3fd0f3d48ad6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f0f3fd0f3d48ad6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f0f3fd0f3d48ad6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f0f3fd0f3d48ad6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f0f3fd0f3d48ad6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f0f3fd0f3d48ad6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f0f3fd0f3d48ad6)]
    fn rust_8f0f3fd0f3d48ad6(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f0f3fd0f3d48ad6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f0f3fd0f3d48ad6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F0F3FD0F3D48AD6,
        GROUP_NAME,
        "count_rust_d_a_z_8f0f3fd0f3d48ad6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f0f3fd0f3d48ad6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f0f3fd0f3d48ad6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f0f3fd0f3d48ad6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f0f3fd0f3d48ad6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f0f3fd0f3d48ad6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f0f3fd0f3d48ad6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f0f3fd0f3d48ad6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f0f3fd0f3d48ad6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f0f3fd0f3d48ad6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f0f3fd0f3d48ad6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f0f3fd0f3d48ad6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f0f3fd0f3d48ad6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f0f3fd0f3d48ad6)]
    fn reference_8f0f3fd0f3d48ad6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f0f3fd0f3d48ad6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b9e90028093548d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B9E90028093548D,
        GROUP_NAME,
        "count_python_d_a_z_0b9e90028093548d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b9e90028093548d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b9e90028093548d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b9e90028093548d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b9e90028093548d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b9e90028093548d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b9e90028093548d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b9e90028093548d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b9e90028093548d)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b9e90028093548d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b9e90028093548d)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b9e90028093548d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b9e90028093548d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b9e90028093548d)]
    fn native_0b9e90028093548d(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b9e90028093548d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b9e90028093548d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0B9E90028093548D, GROUP_NAME, "count_rust_d_a_z_0b9e90028093548d")]
    #[bench::empty(args = (0usize), setup = setup_rust_0b9e90028093548d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b9e90028093548d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b9e90028093548d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b9e90028093548d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b9e90028093548d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b9e90028093548d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b9e90028093548d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b9e90028093548d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b9e90028093548d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b9e90028093548d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b9e90028093548d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b9e90028093548d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b9e90028093548d)]
    fn rust_0b9e90028093548d(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b9e90028093548d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b9e90028093548d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B9E90028093548D,
        GROUP_NAME,
        "count_rust_d_a_z_0b9e90028093548d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b9e90028093548d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b9e90028093548d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b9e90028093548d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b9e90028093548d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b9e90028093548d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b9e90028093548d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b9e90028093548d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b9e90028093548d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b9e90028093548d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b9e90028093548d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b9e90028093548d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b9e90028093548d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b9e90028093548d)]
    fn reference_0b9e90028093548d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b9e90028093548d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eac31de1762e1e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EAC31DE1762E1E63,
        GROUP_NAME,
        "count_python_ix_summary_finding_critical_eac31de1762e1e63"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eac31de1762e1e63)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eac31de1762e1e63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eac31de1762e1e63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eac31de1762e1e63)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eac31de1762e1e63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eac31de1762e1e63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eac31de1762e1e63)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eac31de1762e1e63)]
    #[bench::space_run(args = (8usize), setup = setup_native_eac31de1762e1e63)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eac31de1762e1e63)]
    #[bench::alternating(args = (10usize), setup = setup_native_eac31de1762e1e63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eac31de1762e1e63)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eac31de1762e1e63)]
    fn native_eac31de1762e1e63(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eac31de1762e1e63"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eac31de1762e1e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAC31DE1762E1E63,
        GROUP_NAME,
        "count_rust_ix_summary_finding_critical_eac31de1762e1e63"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eac31de1762e1e63)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eac31de1762e1e63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eac31de1762e1e63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eac31de1762e1e63)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eac31de1762e1e63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eac31de1762e1e63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eac31de1762e1e63)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eac31de1762e1e63)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eac31de1762e1e63)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eac31de1762e1e63)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eac31de1762e1e63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eac31de1762e1e63)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eac31de1762e1e63)]
    fn rust_eac31de1762e1e63(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eac31de1762e1e63"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eac31de1762e1e63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAC31DE1762E1E63,
        GROUP_NAME,
        "count_rust_ix_summary_finding_critical_eac31de1762e1e63"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eac31de1762e1e63)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eac31de1762e1e63)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eac31de1762e1e63)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eac31de1762e1e63)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eac31de1762e1e63)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eac31de1762e1e63)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eac31de1762e1e63)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eac31de1762e1e63)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eac31de1762e1e63)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eac31de1762e1e63)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eac31de1762e1e63)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eac31de1762e1e63)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eac31de1762e1e63)]
    fn reference_eac31de1762e1e63(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eac31de1762e1e63"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2eab58512fc5bbfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2EAB58512FC5BBFC,
        GROUP_NAME,
        "count_python_pattern_2eab58512fc5bbfc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2eab58512fc5bbfc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2eab58512fc5bbfc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2eab58512fc5bbfc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2eab58512fc5bbfc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2eab58512fc5bbfc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2eab58512fc5bbfc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2eab58512fc5bbfc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2eab58512fc5bbfc)]
    #[bench::space_run(args = (8usize), setup = setup_native_2eab58512fc5bbfc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2eab58512fc5bbfc)]
    #[bench::alternating(args = (10usize), setup = setup_native_2eab58512fc5bbfc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2eab58512fc5bbfc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2eab58512fc5bbfc)]
    fn native_2eab58512fc5bbfc(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2eab58512fc5bbfc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2eab58512fc5bbfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2EAB58512FC5BBFC,
        GROUP_NAME,
        "count_rust_pattern_2eab58512fc5bbfc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2eab58512fc5bbfc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2eab58512fc5bbfc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2eab58512fc5bbfc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2eab58512fc5bbfc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2eab58512fc5bbfc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2eab58512fc5bbfc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2eab58512fc5bbfc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2eab58512fc5bbfc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2eab58512fc5bbfc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2eab58512fc5bbfc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2eab58512fc5bbfc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2eab58512fc5bbfc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2eab58512fc5bbfc)]
    fn rust_2eab58512fc5bbfc(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2eab58512fc5bbfc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2eab58512fc5bbfc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2EAB58512FC5BBFC,
        GROUP_NAME,
        "count_rust_pattern_2eab58512fc5bbfc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2eab58512fc5bbfc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2eab58512fc5bbfc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2eab58512fc5bbfc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2eab58512fc5bbfc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2eab58512fc5bbfc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2eab58512fc5bbfc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2eab58512fc5bbfc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2eab58512fc5bbfc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2eab58512fc5bbfc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2eab58512fc5bbfc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2eab58512fc5bbfc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2eab58512fc5bbfc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2eab58512fc5bbfc)]
    fn reference_2eab58512fc5bbfc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2eab58512fc5bbfc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d0c237b4359bd816(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D0C237B4359BD816,
        GROUP_NAME,
        "count_python_pattern_d0c237b4359bd816"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d0c237b4359bd816)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d0c237b4359bd816)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d0c237b4359bd816)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d0c237b4359bd816)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d0c237b4359bd816)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d0c237b4359bd816)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d0c237b4359bd816)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d0c237b4359bd816)]
    #[bench::space_run(args = (8usize), setup = setup_native_d0c237b4359bd816)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d0c237b4359bd816)]
    #[bench::alternating(args = (10usize), setup = setup_native_d0c237b4359bd816)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d0c237b4359bd816)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d0c237b4359bd816)]
    fn native_d0c237b4359bd816(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d0c237b4359bd816"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d0c237b4359bd816(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D0C237B4359BD816,
        GROUP_NAME,
        "count_rust_pattern_d0c237b4359bd816"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d0c237b4359bd816)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0c237b4359bd816)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0c237b4359bd816)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0c237b4359bd816)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0c237b4359bd816)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0c237b4359bd816)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0c237b4359bd816)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0c237b4359bd816)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0c237b4359bd816)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0c237b4359bd816)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0c237b4359bd816)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0c237b4359bd816)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0c237b4359bd816)]
    fn rust_d0c237b4359bd816(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0c237b4359bd816"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0c237b4359bd816(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0C237B4359BD816,
        GROUP_NAME,
        "count_rust_pattern_d0c237b4359bd816"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0c237b4359bd816)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0c237b4359bd816)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0c237b4359bd816)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0c237b4359bd816)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0c237b4359bd816)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0c237b4359bd816)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0c237b4359bd816)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0c237b4359bd816)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0c237b4359bd816)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0c237b4359bd816)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0c237b4359bd816)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0c237b4359bd816)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0c237b4359bd816)]
    fn reference_d0c237b4359bd816(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0c237b4359bd816"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc5d8c5e1617308c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC5D8C5E1617308C,
        GROUP_NAME,
        "count_python_sor_s_sor_s_cc5d8c5e1617308c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc5d8c5e1617308c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc5d8c5e1617308c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc5d8c5e1617308c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc5d8c5e1617308c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc5d8c5e1617308c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc5d8c5e1617308c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc5d8c5e1617308c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc5d8c5e1617308c)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc5d8c5e1617308c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc5d8c5e1617308c)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc5d8c5e1617308c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc5d8c5e1617308c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc5d8c5e1617308c)]
    fn native_cc5d8c5e1617308c(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc5d8c5e1617308c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc5d8c5e1617308c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC5D8C5E1617308C,
        GROUP_NAME,
        "count_rust_sor_s_sor_s_cc5d8c5e1617308c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc5d8c5e1617308c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc5d8c5e1617308c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc5d8c5e1617308c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc5d8c5e1617308c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc5d8c5e1617308c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc5d8c5e1617308c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc5d8c5e1617308c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc5d8c5e1617308c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc5d8c5e1617308c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc5d8c5e1617308c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc5d8c5e1617308c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc5d8c5e1617308c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc5d8c5e1617308c)]
    fn rust_cc5d8c5e1617308c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc5d8c5e1617308c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc5d8c5e1617308c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC5D8C5E1617308C,
        GROUP_NAME,
        "count_rust_sor_s_sor_s_cc5d8c5e1617308c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc5d8c5e1617308c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc5d8c5e1617308c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc5d8c5e1617308c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc5d8c5e1617308c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc5d8c5e1617308c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc5d8c5e1617308c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc5d8c5e1617308c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc5d8c5e1617308c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc5d8c5e1617308c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc5d8c5e1617308c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc5d8c5e1617308c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc5d8c5e1617308c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc5d8c5e1617308c)]
    fn reference_cc5d8c5e1617308c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc5d8c5e1617308c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c0f1235f52686629(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C0F1235F52686629,
        GROUP_NAME,
        "count_python_a_za_z0_9_c0f1235f52686629"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c0f1235f52686629)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c0f1235f52686629)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c0f1235f52686629)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c0f1235f52686629)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c0f1235f52686629)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c0f1235f52686629)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c0f1235f52686629)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c0f1235f52686629)]
    #[bench::space_run(args = (8usize), setup = setup_native_c0f1235f52686629)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c0f1235f52686629)]
    #[bench::alternating(args = (10usize), setup = setup_native_c0f1235f52686629)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c0f1235f52686629)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c0f1235f52686629)]
    fn native_c0f1235f52686629(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c0f1235f52686629"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0f1235f52686629(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0F1235F52686629,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c0f1235f52686629"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0f1235f52686629)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0f1235f52686629)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0f1235f52686629)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0f1235f52686629)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0f1235f52686629)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0f1235f52686629)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0f1235f52686629)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0f1235f52686629)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0f1235f52686629)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0f1235f52686629)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0f1235f52686629)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0f1235f52686629)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0f1235f52686629)]
    fn rust_c0f1235f52686629(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0f1235f52686629"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0f1235f52686629(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0F1235F52686629,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c0f1235f52686629"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0f1235f52686629)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0f1235f52686629)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0f1235f52686629)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0f1235f52686629)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0f1235f52686629)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0f1235f52686629)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0f1235f52686629)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0f1235f52686629)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0f1235f52686629)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0f1235f52686629)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0f1235f52686629)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0f1235f52686629)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0f1235f52686629)]
    fn reference_c0f1235f52686629(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0f1235f52686629"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ceca0a05f5bdd933(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CECA0A05F5BDD933,
        GROUP_NAME,
        "count_python_s_s_ceca0a05f5bdd933"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ceca0a05f5bdd933)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ceca0a05f5bdd933)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ceca0a05f5bdd933)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ceca0a05f5bdd933)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ceca0a05f5bdd933)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ceca0a05f5bdd933)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ceca0a05f5bdd933)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ceca0a05f5bdd933)]
    #[bench::space_run(args = (8usize), setup = setup_native_ceca0a05f5bdd933)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ceca0a05f5bdd933)]
    #[bench::alternating(args = (10usize), setup = setup_native_ceca0a05f5bdd933)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ceca0a05f5bdd933)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ceca0a05f5bdd933)]
    fn native_ceca0a05f5bdd933(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ceca0a05f5bdd933"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ceca0a05f5bdd933(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CECA0A05F5BDD933, GROUP_NAME, "count_rust_s_s_ceca0a05f5bdd933")]
    #[bench::empty(args = (0usize), setup = setup_rust_ceca0a05f5bdd933)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ceca0a05f5bdd933)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ceca0a05f5bdd933)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ceca0a05f5bdd933)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ceca0a05f5bdd933)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ceca0a05f5bdd933)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ceca0a05f5bdd933)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ceca0a05f5bdd933)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ceca0a05f5bdd933)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ceca0a05f5bdd933)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ceca0a05f5bdd933)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ceca0a05f5bdd933)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ceca0a05f5bdd933)]
    fn rust_ceca0a05f5bdd933(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ceca0a05f5bdd933"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ceca0a05f5bdd933(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CECA0A05F5BDD933,
        GROUP_NAME,
        "count_rust_s_s_ceca0a05f5bdd933"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ceca0a05f5bdd933)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ceca0a05f5bdd933)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ceca0a05f5bdd933)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ceca0a05f5bdd933)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ceca0a05f5bdd933)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ceca0a05f5bdd933)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ceca0a05f5bdd933)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ceca0a05f5bdd933)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ceca0a05f5bdd933)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ceca0a05f5bdd933)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ceca0a05f5bdd933)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ceca0a05f5bdd933)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ceca0a05f5bdd933)]
    fn reference_ceca0a05f5bdd933(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ceca0a05f5bdd933"
        );
        std::hint::black_box(result)
    }
    fn setup_native_248b3bedd7c0f716(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_248B3BEDD7C0F716,
        GROUP_NAME,
        "count_python_gkr_pam_pam_kwallet_248b3bedd7c0f716"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_248b3bedd7c0f716)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_248b3bedd7c0f716)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_248b3bedd7c0f716)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_248b3bedd7c0f716)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_248b3bedd7c0f716)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_248b3bedd7c0f716)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_248b3bedd7c0f716)]
    #[bench::zero_run(args = (7usize), setup = setup_native_248b3bedd7c0f716)]
    #[bench::space_run(args = (8usize), setup = setup_native_248b3bedd7c0f716)]
    #[bench::newline_run(args = (9usize), setup = setup_native_248b3bedd7c0f716)]
    #[bench::alternating(args = (10usize), setup = setup_native_248b3bedd7c0f716)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_248b3bedd7c0f716)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_248b3bedd7c0f716)]
    fn native_248b3bedd7c0f716(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_248b3bedd7c0f716"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_248b3bedd7c0f716(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_248B3BEDD7C0F716,
        GROUP_NAME,
        "count_rust_gkr_pam_pam_kwallet_248b3bedd7c0f716"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_248b3bedd7c0f716)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_248b3bedd7c0f716)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_248b3bedd7c0f716)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_248b3bedd7c0f716)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_248b3bedd7c0f716)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_248b3bedd7c0f716)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_248b3bedd7c0f716)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_248b3bedd7c0f716)]
    #[bench::space_run(args = (8usize), setup = setup_rust_248b3bedd7c0f716)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_248b3bedd7c0f716)]
    #[bench::alternating(args = (10usize), setup = setup_rust_248b3bedd7c0f716)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_248b3bedd7c0f716)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_248b3bedd7c0f716)]
    fn rust_248b3bedd7c0f716(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_248b3bedd7c0f716"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_248b3bedd7c0f716(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_248B3BEDD7C0F716,
        GROUP_NAME,
        "count_rust_gkr_pam_pam_kwallet_248b3bedd7c0f716"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_248b3bedd7c0f716)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_248b3bedd7c0f716)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_248b3bedd7c0f716)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_248b3bedd7c0f716)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_248b3bedd7c0f716)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_248b3bedd7c0f716)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_248b3bedd7c0f716)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_248b3bedd7c0f716)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_248b3bedd7c0f716)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_248b3bedd7c0f716)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_248b3bedd7c0f716)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_248b3bedd7c0f716)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_248b3bedd7c0f716)]
    fn reference_248b3bedd7c0f716(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_248b3bedd7c0f716"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a12f952b530fc368(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A12F952B530FC368,
        GROUP_NAME,
        "count_python_txtuid_username_user_name_a12f952b530fc368"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a12f952b530fc368)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a12f952b530fc368)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a12f952b530fc368)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a12f952b530fc368)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a12f952b530fc368)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a12f952b530fc368)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a12f952b530fc368)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a12f952b530fc368)]
    #[bench::space_run(args = (8usize), setup = setup_native_a12f952b530fc368)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a12f952b530fc368)]
    #[bench::alternating(args = (10usize), setup = setup_native_a12f952b530fc368)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a12f952b530fc368)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a12f952b530fc368)]
    fn native_a12f952b530fc368(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a12f952b530fc368"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a12f952b530fc368(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A12F952B530FC368,
        GROUP_NAME,
        "count_rust_txtuid_username_user_name_a12f952b530fc368"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a12f952b530fc368)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a12f952b530fc368)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a12f952b530fc368)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a12f952b530fc368)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a12f952b530fc368)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a12f952b530fc368)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a12f952b530fc368)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a12f952b530fc368)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a12f952b530fc368)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a12f952b530fc368)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a12f952b530fc368)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a12f952b530fc368)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a12f952b530fc368)]
    fn rust_a12f952b530fc368(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a12f952b530fc368"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a12f952b530fc368(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A12F952B530FC368,
        GROUP_NAME,
        "count_rust_txtuid_username_user_name_a12f952b530fc368"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a12f952b530fc368)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a12f952b530fc368)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a12f952b530fc368)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a12f952b530fc368)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a12f952b530fc368)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a12f952b530fc368)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a12f952b530fc368)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a12f952b530fc368)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a12f952b530fc368)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a12f952b530fc368)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a12f952b530fc368)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a12f952b530fc368)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a12f952b530fc368)]
    fn reference_a12f952b530fc368(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a12f952b530fc368"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a65acf4c8787cabf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A65ACF4C8787CABF,
        GROUP_NAME,
        "count_python_txtpwd_password_pwd_passwd_a65acf4c8787cabf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a65acf4c8787cabf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a65acf4c8787cabf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a65acf4c8787cabf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a65acf4c8787cabf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a65acf4c8787cabf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a65acf4c8787cabf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a65acf4c8787cabf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a65acf4c8787cabf)]
    #[bench::space_run(args = (8usize), setup = setup_native_a65acf4c8787cabf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a65acf4c8787cabf)]
    #[bench::alternating(args = (10usize), setup = setup_native_a65acf4c8787cabf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a65acf4c8787cabf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a65acf4c8787cabf)]
    fn native_a65acf4c8787cabf(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a65acf4c8787cabf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a65acf4c8787cabf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A65ACF4C8787CABF,
        GROUP_NAME,
        "count_rust_txtpwd_password_pwd_passwd_a65acf4c8787cabf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a65acf4c8787cabf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a65acf4c8787cabf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a65acf4c8787cabf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a65acf4c8787cabf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a65acf4c8787cabf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a65acf4c8787cabf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a65acf4c8787cabf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a65acf4c8787cabf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a65acf4c8787cabf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a65acf4c8787cabf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a65acf4c8787cabf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a65acf4c8787cabf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a65acf4c8787cabf)]
    fn rust_a65acf4c8787cabf(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a65acf4c8787cabf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a65acf4c8787cabf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A65ACF4C8787CABF,
        GROUP_NAME,
        "count_rust_txtpwd_password_pwd_passwd_a65acf4c8787cabf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a65acf4c8787cabf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a65acf4c8787cabf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a65acf4c8787cabf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a65acf4c8787cabf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a65acf4c8787cabf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a65acf4c8787cabf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a65acf4c8787cabf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a65acf4c8787cabf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a65acf4c8787cabf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a65acf4c8787cabf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a65acf4c8787cabf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a65acf4c8787cabf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a65acf4c8787cabf)]
    fn reference_a65acf4c8787cabf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a65acf4c8787cabf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_13fa18842800abc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_13FA18842800ABC3,
        GROUP_NAME,
        "count_python_s_s_13fa18842800abc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_13fa18842800abc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_13fa18842800abc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_13fa18842800abc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_13fa18842800abc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_13fa18842800abc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_13fa18842800abc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_13fa18842800abc3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_13fa18842800abc3)]
    #[bench::space_run(args = (8usize), setup = setup_native_13fa18842800abc3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_13fa18842800abc3)]
    #[bench::alternating(args = (10usize), setup = setup_native_13fa18842800abc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_13fa18842800abc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_13fa18842800abc3)]
    fn native_13fa18842800abc3(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_13fa18842800abc3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_13fa18842800abc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_13FA18842800ABC3, GROUP_NAME, "count_rust_s_s_13fa18842800abc3")]
    #[bench::empty(args = (0usize), setup = setup_rust_13fa18842800abc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_13fa18842800abc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_13fa18842800abc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_13fa18842800abc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_13fa18842800abc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_13fa18842800abc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_13fa18842800abc3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_13fa18842800abc3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_13fa18842800abc3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_13fa18842800abc3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_13fa18842800abc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_13fa18842800abc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_13fa18842800abc3)]
    fn rust_13fa18842800abc3(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_13fa18842800abc3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_13fa18842800abc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_13FA18842800ABC3,
        GROUP_NAME,
        "count_rust_s_s_13fa18842800abc3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_13fa18842800abc3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_13fa18842800abc3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_13fa18842800abc3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_13fa18842800abc3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_13fa18842800abc3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_13fa18842800abc3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_13fa18842800abc3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_13fa18842800abc3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_13fa18842800abc3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_13fa18842800abc3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_13fa18842800abc3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_13fa18842800abc3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_13fa18842800abc3)]
    fn reference_13fa18842800abc3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_13fa18842800abc3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_76f16dd947c40046(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_76F16DD947C40046,
        GROUP_NAME,
        "count_python_s_s_d_x_76f16dd947c40046"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_76f16dd947c40046)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_76f16dd947c40046)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_76f16dd947c40046)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_76f16dd947c40046)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_76f16dd947c40046)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_76f16dd947c40046)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_76f16dd947c40046)]
    #[bench::zero_run(args = (7usize), setup = setup_native_76f16dd947c40046)]
    #[bench::space_run(args = (8usize), setup = setup_native_76f16dd947c40046)]
    #[bench::newline_run(args = (9usize), setup = setup_native_76f16dd947c40046)]
    #[bench::alternating(args = (10usize), setup = setup_native_76f16dd947c40046)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_76f16dd947c40046)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_76f16dd947c40046)]
    fn native_76f16dd947c40046(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_76f16dd947c40046"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76f16dd947c40046(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76F16DD947C40046,
        GROUP_NAME,
        "count_rust_s_s_d_x_76f16dd947c40046"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76f16dd947c40046)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76f16dd947c40046)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76f16dd947c40046)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76f16dd947c40046)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76f16dd947c40046)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76f16dd947c40046)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76f16dd947c40046)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76f16dd947c40046)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76f16dd947c40046)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76f16dd947c40046)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76f16dd947c40046)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76f16dd947c40046)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76f16dd947c40046)]
    fn rust_76f16dd947c40046(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76f16dd947c40046"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76f16dd947c40046(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76F16DD947C40046,
        GROUP_NAME,
        "count_rust_s_s_d_x_76f16dd947c40046"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76f16dd947c40046)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76f16dd947c40046)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76f16dd947c40046)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76f16dd947c40046)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76f16dd947c40046)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76f16dd947c40046)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76f16dd947c40046)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76f16dd947c40046)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76f16dd947c40046)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76f16dd947c40046)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76f16dd947c40046)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76f16dd947c40046)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76f16dd947c40046)]
    fn reference_76f16dd947c40046(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76f16dd947c40046"
        );
        std::hint::black_box(result)
    }
    fn setup_native_065df9f1732a1a87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_065DF9F1732A1A87,
        GROUP_NAME,
        "count_python_source_lightbox_media_065df9f1732a1a87"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_065df9f1732a1a87)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_065df9f1732a1a87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_065df9f1732a1a87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_065df9f1732a1a87)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_065df9f1732a1a87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_065df9f1732a1a87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_065df9f1732a1a87)]
    #[bench::zero_run(args = (7usize), setup = setup_native_065df9f1732a1a87)]
    #[bench::space_run(args = (8usize), setup = setup_native_065df9f1732a1a87)]
    #[bench::newline_run(args = (9usize), setup = setup_native_065df9f1732a1a87)]
    #[bench::alternating(args = (10usize), setup = setup_native_065df9f1732a1a87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_065df9f1732a1a87)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_065df9f1732a1a87)]
    fn native_065df9f1732a1a87(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_065df9f1732a1a87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_065df9f1732a1a87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_065DF9F1732A1A87,
        GROUP_NAME,
        "count_rust_source_lightbox_media_065df9f1732a1a87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_065df9f1732a1a87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_065df9f1732a1a87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_065df9f1732a1a87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_065df9f1732a1a87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_065df9f1732a1a87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_065df9f1732a1a87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_065df9f1732a1a87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_065df9f1732a1a87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_065df9f1732a1a87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_065df9f1732a1a87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_065df9f1732a1a87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_065df9f1732a1a87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_065df9f1732a1a87)]
    fn rust_065df9f1732a1a87(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_065df9f1732a1a87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_065df9f1732a1a87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_065DF9F1732A1A87,
        GROUP_NAME,
        "count_rust_source_lightbox_media_065df9f1732a1a87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_065df9f1732a1a87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_065df9f1732a1a87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_065df9f1732a1a87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_065df9f1732a1a87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_065df9f1732a1a87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_065df9f1732a1a87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_065df9f1732a1a87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_065df9f1732a1a87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_065df9f1732a1a87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_065df9f1732a1a87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_065df9f1732a1a87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_065df9f1732a1a87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_065df9f1732a1a87)]
    fn reference_065df9f1732a1a87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_065df9f1732a1a87"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c8607736d8b9d7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C8607736D8B9D7E,
        GROUP_NAME,
        "count_python_w_release_version_7c8607736d8b9d7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c8607736d8b9d7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c8607736d8b9d7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c8607736d8b9d7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c8607736d8b9d7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c8607736d8b9d7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c8607736d8b9d7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c8607736d8b9d7e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c8607736d8b9d7e)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c8607736d8b9d7e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c8607736d8b9d7e)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c8607736d8b9d7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c8607736d8b9d7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c8607736d8b9d7e)]
    fn native_7c8607736d8b9d7e(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c8607736d8b9d7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c8607736d8b9d7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C8607736D8B9D7E,
        GROUP_NAME,
        "count_rust_w_release_version_7c8607736d8b9d7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c8607736d8b9d7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c8607736d8b9d7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c8607736d8b9d7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c8607736d8b9d7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c8607736d8b9d7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c8607736d8b9d7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c8607736d8b9d7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c8607736d8b9d7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c8607736d8b9d7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c8607736d8b9d7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c8607736d8b9d7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c8607736d8b9d7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c8607736d8b9d7e)]
    fn rust_7c8607736d8b9d7e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c8607736d8b9d7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c8607736d8b9d7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C8607736D8B9D7E,
        GROUP_NAME,
        "count_rust_w_release_version_7c8607736d8b9d7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c8607736d8b9d7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c8607736d8b9d7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c8607736d8b9d7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c8607736d8b9d7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c8607736d8b9d7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c8607736d8b9d7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c8607736d8b9d7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c8607736d8b9d7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c8607736d8b9d7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c8607736d8b9d7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c8607736d8b9d7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c8607736d8b9d7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c8607736d8b9d7e)]
    fn reference_7c8607736d8b9d7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c8607736d8b9d7e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94695f4d787211a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94695F4D787211A7,
        GROUP_NAME,
        "count_python_s_attention_self_key_94695f4d787211a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94695f4d787211a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94695f4d787211a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94695f4d787211a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94695f4d787211a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94695f4d787211a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94695f4d787211a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94695f4d787211a7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94695f4d787211a7)]
    #[bench::space_run(args = (8usize), setup = setup_native_94695f4d787211a7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94695f4d787211a7)]
    #[bench::alternating(args = (10usize), setup = setup_native_94695f4d787211a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94695f4d787211a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94695f4d787211a7)]
    fn native_94695f4d787211a7(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94695f4d787211a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94695f4d787211a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94695F4D787211A7,
        GROUP_NAME,
        "count_rust_s_attention_self_key_94695f4d787211a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94695f4d787211a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94695f4d787211a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94695f4d787211a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94695f4d787211a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94695f4d787211a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94695f4d787211a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94695f4d787211a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94695f4d787211a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94695f4d787211a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94695f4d787211a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94695f4d787211a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94695f4d787211a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94695f4d787211a7)]
    fn rust_94695f4d787211a7(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94695f4d787211a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94695f4d787211a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94695F4D787211A7,
        GROUP_NAME,
        "count_rust_s_attention_self_key_94695f4d787211a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94695f4d787211a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94695f4d787211a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94695f4d787211a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94695f4d787211a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94695f4d787211a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94695f4d787211a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94695f4d787211a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94695f4d787211a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94695f4d787211a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94695f4d787211a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94695f4d787211a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94695f4d787211a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94695f4d787211a7)]
    fn reference_94695f4d787211a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94695f4d787211a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e40bc8203c9ed639(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E40BC8203C9ED639,
        GROUP_NAME,
        "count_python_p_hour_d_1_e40bc8203c9ed639"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e40bc8203c9ed639)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e40bc8203c9ed639)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e40bc8203c9ed639)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e40bc8203c9ed639)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e40bc8203c9ed639)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e40bc8203c9ed639)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e40bc8203c9ed639)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e40bc8203c9ed639)]
    #[bench::space_run(args = (8usize), setup = setup_native_e40bc8203c9ed639)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e40bc8203c9ed639)]
    #[bench::alternating(args = (10usize), setup = setup_native_e40bc8203c9ed639)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e40bc8203c9ed639)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e40bc8203c9ed639)]
    fn native_e40bc8203c9ed639(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e40bc8203c9ed639"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e40bc8203c9ed639(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E40BC8203C9ED639,
        GROUP_NAME,
        "count_rust_p_hour_d_1_e40bc8203c9ed639"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e40bc8203c9ed639)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e40bc8203c9ed639)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e40bc8203c9ed639)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e40bc8203c9ed639)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e40bc8203c9ed639)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e40bc8203c9ed639)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e40bc8203c9ed639)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e40bc8203c9ed639)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e40bc8203c9ed639)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e40bc8203c9ed639)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e40bc8203c9ed639)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e40bc8203c9ed639)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e40bc8203c9ed639)]
    fn rust_e40bc8203c9ed639(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e40bc8203c9ed639"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e40bc8203c9ed639(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E40BC8203C9ED639,
        GROUP_NAME,
        "count_rust_p_hour_d_1_e40bc8203c9ed639"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e40bc8203c9ed639)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e40bc8203c9ed639)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e40bc8203c9ed639)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e40bc8203c9ed639)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e40bc8203c9ed639)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e40bc8203c9ed639)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e40bc8203c9ed639)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e40bc8203c9ed639)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e40bc8203c9ed639)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e40bc8203c9ed639)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e40bc8203c9ed639)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e40bc8203c9ed639)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e40bc8203c9ed639)]
    fn reference_e40bc8203c9ed639(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e40bc8203c9ed639"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dedca87851b43ca5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DEDCA87851B43CA5,
        GROUP_NAME,
        "count_python_p_type_sources_files_dedca87851b43ca5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dedca87851b43ca5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dedca87851b43ca5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dedca87851b43ca5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dedca87851b43ca5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dedca87851b43ca5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dedca87851b43ca5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dedca87851b43ca5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dedca87851b43ca5)]
    #[bench::space_run(args = (8usize), setup = setup_native_dedca87851b43ca5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dedca87851b43ca5)]
    #[bench::alternating(args = (10usize), setup = setup_native_dedca87851b43ca5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dedca87851b43ca5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dedca87851b43ca5)]
    fn native_dedca87851b43ca5(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dedca87851b43ca5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dedca87851b43ca5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DEDCA87851B43CA5,
        GROUP_NAME,
        "count_rust_p_type_sources_files_dedca87851b43ca5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dedca87851b43ca5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dedca87851b43ca5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dedca87851b43ca5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dedca87851b43ca5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dedca87851b43ca5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dedca87851b43ca5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dedca87851b43ca5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dedca87851b43ca5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dedca87851b43ca5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dedca87851b43ca5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dedca87851b43ca5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dedca87851b43ca5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dedca87851b43ca5)]
    fn rust_dedca87851b43ca5(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dedca87851b43ca5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dedca87851b43ca5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DEDCA87851B43CA5,
        GROUP_NAME,
        "count_rust_p_type_sources_files_dedca87851b43ca5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dedca87851b43ca5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dedca87851b43ca5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dedca87851b43ca5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dedca87851b43ca5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dedca87851b43ca5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dedca87851b43ca5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dedca87851b43ca5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dedca87851b43ca5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dedca87851b43ca5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dedca87851b43ca5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dedca87851b43ca5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dedca87851b43ca5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dedca87851b43ca5)]
    fn reference_dedca87851b43ca5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dedca87851b43ca5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e55abb2285652729(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E55ABB2285652729,
        GROUP_NAME,
        "count_python_http_ftp_s_www_e55abb2285652729"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e55abb2285652729)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e55abb2285652729)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e55abb2285652729)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e55abb2285652729)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e55abb2285652729)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e55abb2285652729)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e55abb2285652729)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e55abb2285652729)]
    #[bench::space_run(args = (8usize), setup = setup_native_e55abb2285652729)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e55abb2285652729)]
    #[bench::alternating(args = (10usize), setup = setup_native_e55abb2285652729)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e55abb2285652729)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e55abb2285652729)]
    fn native_e55abb2285652729(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e55abb2285652729"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e55abb2285652729(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E55ABB2285652729,
        GROUP_NAME,
        "count_rust_http_ftp_s_www_e55abb2285652729"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e55abb2285652729)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e55abb2285652729)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e55abb2285652729)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e55abb2285652729)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e55abb2285652729)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e55abb2285652729)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e55abb2285652729)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e55abb2285652729)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e55abb2285652729)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e55abb2285652729)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e55abb2285652729)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e55abb2285652729)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e55abb2285652729)]
    fn rust_e55abb2285652729(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e55abb2285652729"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e55abb2285652729(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E55ABB2285652729,
        GROUP_NAME,
        "count_rust_http_ftp_s_www_e55abb2285652729"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e55abb2285652729)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e55abb2285652729)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e55abb2285652729)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e55abb2285652729)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e55abb2285652729)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e55abb2285652729)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e55abb2285652729)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e55abb2285652729)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e55abb2285652729)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e55abb2285652729)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e55abb2285652729)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e55abb2285652729)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e55abb2285652729)]
    fn reference_e55abb2285652729(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e55abb2285652729"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a1858470489feee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A1858470489FEEE,
        GROUP_NAME,
        "count_python_p_message_request_response_9a1858470489feee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a1858470489feee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a1858470489feee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a1858470489feee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a1858470489feee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a1858470489feee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a1858470489feee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a1858470489feee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a1858470489feee)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a1858470489feee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a1858470489feee)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a1858470489feee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a1858470489feee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a1858470489feee)]
    fn native_9a1858470489feee(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a1858470489feee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a1858470489feee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A1858470489FEEE,
        GROUP_NAME,
        "count_rust_p_message_request_response_9a1858470489feee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a1858470489feee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a1858470489feee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a1858470489feee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a1858470489feee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a1858470489feee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a1858470489feee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a1858470489feee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a1858470489feee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a1858470489feee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a1858470489feee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a1858470489feee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a1858470489feee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a1858470489feee)]
    fn rust_9a1858470489feee(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a1858470489feee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a1858470489feee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A1858470489FEEE,
        GROUP_NAME,
        "count_rust_p_message_request_response_9a1858470489feee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a1858470489feee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a1858470489feee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a1858470489feee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a1858470489feee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a1858470489feee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a1858470489feee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a1858470489feee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a1858470489feee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a1858470489feee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a1858470489feee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a1858470489feee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a1858470489feee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a1858470489feee)]
    fn reference_9a1858470489feee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a1858470489feee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a780bf93d700fc9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A780BF93D700FC9B,
        GROUP_NAME,
        "count_python_s_p_line_a780bf93d700fc9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a780bf93d700fc9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a780bf93d700fc9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a780bf93d700fc9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a780bf93d700fc9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a780bf93d700fc9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a780bf93d700fc9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a780bf93d700fc9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a780bf93d700fc9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a780bf93d700fc9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a780bf93d700fc9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a780bf93d700fc9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a780bf93d700fc9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a780bf93d700fc9b)]
    fn native_a780bf93d700fc9b(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a780bf93d700fc9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a780bf93d700fc9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A780BF93D700FC9B,
        GROUP_NAME,
        "count_rust_s_p_line_a780bf93d700fc9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a780bf93d700fc9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a780bf93d700fc9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a780bf93d700fc9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a780bf93d700fc9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a780bf93d700fc9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a780bf93d700fc9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a780bf93d700fc9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a780bf93d700fc9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a780bf93d700fc9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a780bf93d700fc9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a780bf93d700fc9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a780bf93d700fc9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a780bf93d700fc9b)]
    fn rust_a780bf93d700fc9b(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a780bf93d700fc9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a780bf93d700fc9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A780BF93D700FC9B,
        GROUP_NAME,
        "count_rust_s_p_line_a780bf93d700fc9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a780bf93d700fc9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a780bf93d700fc9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a780bf93d700fc9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a780bf93d700fc9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a780bf93d700fc9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a780bf93d700fc9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a780bf93d700fc9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a780bf93d700fc9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a780bf93d700fc9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a780bf93d700fc9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a780bf93d700fc9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a780bf93d700fc9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a780bf93d700fc9b)]
    fn reference_a780bf93d700fc9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a780bf93d700fc9b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d51566316a0c73e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D51566316A0C73E6, GROUP_NAME, "count_python_s_d51566316a0c73e6")]
    #[bench::empty(args = (0usize), setup = setup_native_d51566316a0c73e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d51566316a0c73e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d51566316a0c73e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d51566316a0c73e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d51566316a0c73e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d51566316a0c73e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d51566316a0c73e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d51566316a0c73e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_d51566316a0c73e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d51566316a0c73e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_d51566316a0c73e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d51566316a0c73e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d51566316a0c73e6)]
    fn native_d51566316a0c73e6(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d51566316a0c73e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d51566316a0c73e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D51566316A0C73E6, GROUP_NAME, "count_rust_s_d51566316a0c73e6")]
    #[bench::empty(args = (0usize), setup = setup_rust_d51566316a0c73e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d51566316a0c73e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d51566316a0c73e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d51566316a0c73e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d51566316a0c73e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d51566316a0c73e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d51566316a0c73e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d51566316a0c73e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d51566316a0c73e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d51566316a0c73e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d51566316a0c73e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d51566316a0c73e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d51566316a0c73e6)]
    fn rust_d51566316a0c73e6(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d51566316a0c73e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d51566316a0c73e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D51566316A0C73E6,
        GROUP_NAME,
        "count_rust_s_d51566316a0c73e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d51566316a0c73e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d51566316a0c73e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d51566316a0c73e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d51566316a0c73e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d51566316a0c73e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d51566316a0c73e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d51566316a0c73e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d51566316a0c73e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d51566316a0c73e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d51566316a0c73e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d51566316a0c73e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d51566316a0c73e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d51566316a0c73e6)]
    fn reference_d51566316a0c73e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d51566316a0c73e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b9593246ac4e9c20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B9593246AC4E9C20,
        GROUP_NAME,
        "count_python_token_bearer_s_b9593246ac4e9c20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b9593246ac4e9c20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b9593246ac4e9c20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b9593246ac4e9c20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b9593246ac4e9c20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b9593246ac4e9c20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b9593246ac4e9c20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b9593246ac4e9c20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b9593246ac4e9c20)]
    #[bench::space_run(args = (8usize), setup = setup_native_b9593246ac4e9c20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b9593246ac4e9c20)]
    #[bench::alternating(args = (10usize), setup = setup_native_b9593246ac4e9c20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b9593246ac4e9c20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b9593246ac4e9c20)]
    fn native_b9593246ac4e9c20(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b9593246ac4e9c20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b9593246ac4e9c20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B9593246AC4E9C20,
        GROUP_NAME,
        "count_rust_token_bearer_s_b9593246ac4e9c20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b9593246ac4e9c20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b9593246ac4e9c20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b9593246ac4e9c20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b9593246ac4e9c20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b9593246ac4e9c20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b9593246ac4e9c20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b9593246ac4e9c20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b9593246ac4e9c20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b9593246ac4e9c20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b9593246ac4e9c20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b9593246ac4e9c20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b9593246ac4e9c20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b9593246ac4e9c20)]
    fn rust_b9593246ac4e9c20(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b9593246ac4e9c20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b9593246ac4e9c20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B9593246AC4E9C20,
        GROUP_NAME,
        "count_rust_token_bearer_s_b9593246ac4e9c20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b9593246ac4e9c20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b9593246ac4e9c20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b9593246ac4e9c20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b9593246ac4e9c20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b9593246ac4e9c20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b9593246ac4e9c20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b9593246ac4e9c20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b9593246ac4e9c20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b9593246ac4e9c20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b9593246ac4e9c20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b9593246ac4e9c20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b9593246ac4e9c20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b9593246ac4e9c20)]
    fn reference_b9593246ac4e9c20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b9593246ac4e9c20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b28c68a79063fe6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B28C68A79063FE6,
        GROUP_NAME,
        "count_python_datetime64_m8_p_unit_1b28c68a79063fe6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b28c68a79063fe6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b28c68a79063fe6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b28c68a79063fe6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b28c68a79063fe6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b28c68a79063fe6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b28c68a79063fe6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b28c68a79063fe6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b28c68a79063fe6)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b28c68a79063fe6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b28c68a79063fe6)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b28c68a79063fe6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b28c68a79063fe6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b28c68a79063fe6)]
    fn native_1b28c68a79063fe6(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b28c68a79063fe6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b28c68a79063fe6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B28C68A79063FE6,
        GROUP_NAME,
        "count_rust_datetime64_m8_p_unit_1b28c68a79063fe6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b28c68a79063fe6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b28c68a79063fe6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b28c68a79063fe6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b28c68a79063fe6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b28c68a79063fe6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b28c68a79063fe6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b28c68a79063fe6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b28c68a79063fe6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b28c68a79063fe6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b28c68a79063fe6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b28c68a79063fe6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b28c68a79063fe6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b28c68a79063fe6)]
    fn rust_1b28c68a79063fe6(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b28c68a79063fe6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b28c68a79063fe6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B28C68A79063FE6,
        GROUP_NAME,
        "count_rust_datetime64_m8_p_unit_1b28c68a79063fe6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b28c68a79063fe6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b28c68a79063fe6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b28c68a79063fe6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b28c68a79063fe6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b28c68a79063fe6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b28c68a79063fe6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b28c68a79063fe6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b28c68a79063fe6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b28c68a79063fe6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b28c68a79063fe6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b28c68a79063fe6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b28c68a79063fe6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b28c68a79063fe6)]
    fn reference_1b28c68a79063fe6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b28c68a79063fe6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_881d2080fb415ca3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_881D2080FB415CA3,
        GROUP_NAME,
        "count_python_blacker_whiter_w_s_881d2080fb415ca3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_881d2080fb415ca3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_881d2080fb415ca3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_881d2080fb415ca3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_881d2080fb415ca3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_881d2080fb415ca3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_881d2080fb415ca3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_881d2080fb415ca3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_881d2080fb415ca3)]
    #[bench::space_run(args = (8usize), setup = setup_native_881d2080fb415ca3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_881d2080fb415ca3)]
    #[bench::alternating(args = (10usize), setup = setup_native_881d2080fb415ca3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_881d2080fb415ca3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_881d2080fb415ca3)]
    fn native_881d2080fb415ca3(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_881d2080fb415ca3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_881d2080fb415ca3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_881D2080FB415CA3,
        GROUP_NAME,
        "count_rust_blacker_whiter_w_s_881d2080fb415ca3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_881d2080fb415ca3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_881d2080fb415ca3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_881d2080fb415ca3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_881d2080fb415ca3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_881d2080fb415ca3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_881d2080fb415ca3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_881d2080fb415ca3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_881d2080fb415ca3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_881d2080fb415ca3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_881d2080fb415ca3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_881d2080fb415ca3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_881d2080fb415ca3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_881d2080fb415ca3)]
    fn rust_881d2080fb415ca3(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_881d2080fb415ca3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_881d2080fb415ca3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_881D2080FB415CA3,
        GROUP_NAME,
        "count_rust_blacker_whiter_w_s_881d2080fb415ca3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_881d2080fb415ca3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_881d2080fb415ca3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_881d2080fb415ca3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_881d2080fb415ca3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_881d2080fb415ca3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_881d2080fb415ca3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_881d2080fb415ca3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_881d2080fb415ca3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_881d2080fb415ca3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_881d2080fb415ca3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_881d2080fb415ca3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_881d2080fb415ca3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_881d2080fb415ca3)]
    fn reference_881d2080fb415ca3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_881d2080fb415ca3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20d0426f7236225d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20D0426F7236225D,
        GROUP_NAME,
        "count_python_personal_regular_large_small_20d0426f7236225d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20d0426f7236225d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20d0426f7236225d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20d0426f7236225d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20d0426f7236225d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20d0426f7236225d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20d0426f7236225d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20d0426f7236225d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20d0426f7236225d)]
    #[bench::space_run(args = (8usize), setup = setup_native_20d0426f7236225d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20d0426f7236225d)]
    #[bench::alternating(args = (10usize), setup = setup_native_20d0426f7236225d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20d0426f7236225d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20d0426f7236225d)]
    fn native_20d0426f7236225d(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20d0426f7236225d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20d0426f7236225d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20D0426F7236225D,
        GROUP_NAME,
        "count_rust_personal_regular_large_small_20d0426f7236225d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20d0426f7236225d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20d0426f7236225d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20d0426f7236225d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20d0426f7236225d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20d0426f7236225d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20d0426f7236225d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20d0426f7236225d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20d0426f7236225d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20d0426f7236225d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20d0426f7236225d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20d0426f7236225d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20d0426f7236225d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20d0426f7236225d)]
    fn rust_20d0426f7236225d(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20d0426f7236225d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20d0426f7236225d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20D0426F7236225D,
        GROUP_NAME,
        "count_rust_personal_regular_large_small_20d0426f7236225d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20d0426f7236225d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20d0426f7236225d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20d0426f7236225d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20d0426f7236225d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20d0426f7236225d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20d0426f7236225d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20d0426f7236225d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20d0426f7236225d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20d0426f7236225d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20d0426f7236225d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20d0426f7236225d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20d0426f7236225d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20d0426f7236225d)]
    fn reference_20d0426f7236225d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20d0426f7236225d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df61fea2f53172be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF61FEA2F53172BE,
        GROUP_NAME,
        "count_python_mapperprop_mapper_mapper_sel_df61fea2f53172be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df61fea2f53172be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df61fea2f53172be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df61fea2f53172be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df61fea2f53172be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df61fea2f53172be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df61fea2f53172be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df61fea2f53172be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df61fea2f53172be)]
    #[bench::space_run(args = (8usize), setup = setup_native_df61fea2f53172be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df61fea2f53172be)]
    #[bench::alternating(args = (10usize), setup = setup_native_df61fea2f53172be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df61fea2f53172be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df61fea2f53172be)]
    fn native_df61fea2f53172be(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df61fea2f53172be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df61fea2f53172be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF61FEA2F53172BE,
        GROUP_NAME,
        "count_rust_mapperprop_mapper_mapper_sel_df61fea2f53172be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df61fea2f53172be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df61fea2f53172be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df61fea2f53172be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df61fea2f53172be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df61fea2f53172be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df61fea2f53172be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df61fea2f53172be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df61fea2f53172be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df61fea2f53172be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df61fea2f53172be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df61fea2f53172be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df61fea2f53172be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df61fea2f53172be)]
    fn rust_df61fea2f53172be(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df61fea2f53172be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df61fea2f53172be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF61FEA2F53172BE,
        GROUP_NAME,
        "count_rust_mapperprop_mapper_mapper_sel_df61fea2f53172be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df61fea2f53172be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df61fea2f53172be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df61fea2f53172be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df61fea2f53172be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df61fea2f53172be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df61fea2f53172be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df61fea2f53172be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df61fea2f53172be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df61fea2f53172be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df61fea2f53172be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df61fea2f53172be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df61fea2f53172be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df61fea2f53172be)]
    fn reference_df61fea2f53172be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df61fea2f53172be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33fc6b55c956fa85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33FC6B55C956FA85,
        GROUP_NAME,
        "count_python_s_o_ib_s_33fc6b55c956fa85"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33fc6b55c956fa85)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33fc6b55c956fa85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33fc6b55c956fa85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33fc6b55c956fa85)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33fc6b55c956fa85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33fc6b55c956fa85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33fc6b55c956fa85)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33fc6b55c956fa85)]
    #[bench::space_run(args = (8usize), setup = setup_native_33fc6b55c956fa85)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33fc6b55c956fa85)]
    #[bench::alternating(args = (10usize), setup = setup_native_33fc6b55c956fa85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33fc6b55c956fa85)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33fc6b55c956fa85)]
    fn native_33fc6b55c956fa85(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33fc6b55c956fa85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33fc6b55c956fa85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_33FC6B55C956FA85,
        GROUP_NAME,
        "count_rust_s_o_ib_s_33fc6b55c956fa85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_33fc6b55c956fa85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33fc6b55c956fa85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33fc6b55c956fa85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33fc6b55c956fa85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33fc6b55c956fa85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33fc6b55c956fa85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33fc6b55c956fa85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33fc6b55c956fa85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33fc6b55c956fa85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33fc6b55c956fa85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33fc6b55c956fa85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33fc6b55c956fa85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33fc6b55c956fa85)]
    fn rust_33fc6b55c956fa85(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33fc6b55c956fa85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33fc6b55c956fa85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33FC6B55C956FA85,
        GROUP_NAME,
        "count_rust_s_o_ib_s_33fc6b55c956fa85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33fc6b55c956fa85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33fc6b55c956fa85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33fc6b55c956fa85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33fc6b55c956fa85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33fc6b55c956fa85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33fc6b55c956fa85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33fc6b55c956fa85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33fc6b55c956fa85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33fc6b55c956fa85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33fc6b55c956fa85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33fc6b55c956fa85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33fc6b55c956fa85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33fc6b55c956fa85)]
    fn reference_33fc6b55c956fa85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33fc6b55c956fa85"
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
                criterion::BenchmarkId::new(NATIVE_8D967698E36AB077.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d967698e36ab077(regime);
                    bencher.iter(|| native_8d967698e36ab077(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D967698E36AB077.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d967698e36ab077(regime);
                    bencher.iter(|| rust_8d967698e36ab077(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D967698E36AB077.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d967698e36ab077(regime);
                    bencher.iter(|| reference_8d967698e36ab077(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E1899767BBCD15B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1899767bbcd15b0(regime);
                    bencher.iter(|| native_e1899767bbcd15b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1899767BBCD15B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1899767bbcd15b0(regime);
                    bencher.iter(|| rust_e1899767bbcd15b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1899767BBCD15B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1899767bbcd15b0(regime);
                    bencher.iter(|| reference_e1899767bbcd15b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF017A3AF1853DE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef017a3af1853de7(regime);
                    bencher.iter(|| native_ef017a3af1853de7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF017A3AF1853DE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef017a3af1853de7(regime);
                    bencher.iter(|| rust_ef017a3af1853de7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF017A3AF1853DE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef017a3af1853de7(regime);
                    bencher.iter(|| reference_ef017a3af1853de7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A62E85CA4B5E1AFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a62e85ca4b5e1afe(regime);
                    bencher.iter(|| native_a62e85ca4b5e1afe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A62E85CA4B5E1AFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a62e85ca4b5e1afe(regime);
                    bencher.iter(|| rust_a62e85ca4b5e1afe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A62E85CA4B5E1AFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a62e85ca4b5e1afe(regime);
                    bencher.iter(|| reference_a62e85ca4b5e1afe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8F0F3FD0F3D48AD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8f0f3fd0f3d48ad6(regime);
                    bencher.iter(|| native_8f0f3fd0f3d48ad6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F0F3FD0F3D48AD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f0f3fd0f3d48ad6(regime);
                    bencher.iter(|| rust_8f0f3fd0f3d48ad6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F0F3FD0F3D48AD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f0f3fd0f3d48ad6(regime);
                    bencher.iter(|| reference_8f0f3fd0f3d48ad6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B9E90028093548D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b9e90028093548d(regime);
                    bencher.iter(|| native_0b9e90028093548d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B9E90028093548D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b9e90028093548d(regime);
                    bencher.iter(|| rust_0b9e90028093548d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B9E90028093548D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b9e90028093548d(regime);
                    bencher.iter(|| reference_0b9e90028093548d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EAC31DE1762E1E63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eac31de1762e1e63(regime);
                    bencher.iter(|| native_eac31de1762e1e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EAC31DE1762E1E63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eac31de1762e1e63(regime);
                    bencher.iter(|| rust_eac31de1762e1e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAC31DE1762E1E63.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eac31de1762e1e63(regime);
                    bencher.iter(|| reference_eac31de1762e1e63(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2EAB58512FC5BBFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2eab58512fc5bbfc(regime);
                    bencher.iter(|| native_2eab58512fc5bbfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2EAB58512FC5BBFC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2eab58512fc5bbfc(regime);
                    bencher.iter(|| rust_2eab58512fc5bbfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2EAB58512FC5BBFC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2eab58512fc5bbfc(regime);
                    bencher.iter(|| reference_2eab58512fc5bbfc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D0C237B4359BD816.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d0c237b4359bd816(regime);
                    bencher.iter(|| native_d0c237b4359bd816(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D0C237B4359BD816.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0c237b4359bd816(regime);
                    bencher.iter(|| rust_d0c237b4359bd816(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0C237B4359BD816.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0c237b4359bd816(regime);
                    bencher.iter(|| reference_d0c237b4359bd816(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC5D8C5E1617308C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc5d8c5e1617308c(regime);
                    bencher.iter(|| native_cc5d8c5e1617308c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC5D8C5E1617308C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc5d8c5e1617308c(regime);
                    bencher.iter(|| rust_cc5d8c5e1617308c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC5D8C5E1617308C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc5d8c5e1617308c(regime);
                    bencher.iter(|| reference_cc5d8c5e1617308c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C0F1235F52686629.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c0f1235f52686629(regime);
                    bencher.iter(|| native_c0f1235f52686629(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0F1235F52686629.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0f1235f52686629(regime);
                    bencher.iter(|| rust_c0f1235f52686629(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0F1235F52686629.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0f1235f52686629(regime);
                    bencher.iter(|| reference_c0f1235f52686629(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CECA0A05F5BDD933.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ceca0a05f5bdd933(regime);
                    bencher.iter(|| native_ceca0a05f5bdd933(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CECA0A05F5BDD933.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ceca0a05f5bdd933(regime);
                    bencher.iter(|| rust_ceca0a05f5bdd933(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CECA0A05F5BDD933.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ceca0a05f5bdd933(regime);
                    bencher.iter(|| reference_ceca0a05f5bdd933(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_248B3BEDD7C0F716.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_248b3bedd7c0f716(regime);
                    bencher.iter(|| native_248b3bedd7c0f716(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_248B3BEDD7C0F716.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_248b3bedd7c0f716(regime);
                    bencher.iter(|| rust_248b3bedd7c0f716(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_248B3BEDD7C0F716.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_248b3bedd7c0f716(regime);
                    bencher.iter(|| reference_248b3bedd7c0f716(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A12F952B530FC368.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a12f952b530fc368(regime);
                    bencher.iter(|| native_a12f952b530fc368(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A12F952B530FC368.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a12f952b530fc368(regime);
                    bencher.iter(|| rust_a12f952b530fc368(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A12F952B530FC368.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a12f952b530fc368(regime);
                    bencher.iter(|| reference_a12f952b530fc368(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A65ACF4C8787CABF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a65acf4c8787cabf(regime);
                    bencher.iter(|| native_a65acf4c8787cabf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A65ACF4C8787CABF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a65acf4c8787cabf(regime);
                    bencher.iter(|| rust_a65acf4c8787cabf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A65ACF4C8787CABF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a65acf4c8787cabf(regime);
                    bencher.iter(|| reference_a65acf4c8787cabf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_13FA18842800ABC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_13fa18842800abc3(regime);
                    bencher.iter(|| native_13fa18842800abc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_13FA18842800ABC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_13fa18842800abc3(regime);
                    bencher.iter(|| rust_13fa18842800abc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_13FA18842800ABC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_13fa18842800abc3(regime);
                    bencher.iter(|| reference_13fa18842800abc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_76F16DD947C40046.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_76f16dd947c40046(regime);
                    bencher.iter(|| native_76f16dd947c40046(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76F16DD947C40046.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76f16dd947c40046(regime);
                    bencher.iter(|| rust_76f16dd947c40046(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76F16DD947C40046.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76f16dd947c40046(regime);
                    bencher.iter(|| reference_76f16dd947c40046(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_065DF9F1732A1A87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_065df9f1732a1a87(regime);
                    bencher.iter(|| native_065df9f1732a1a87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_065DF9F1732A1A87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_065df9f1732a1a87(regime);
                    bencher.iter(|| rust_065df9f1732a1a87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_065DF9F1732A1A87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_065df9f1732a1a87(regime);
                    bencher.iter(|| reference_065df9f1732a1a87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C8607736D8B9D7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c8607736d8b9d7e(regime);
                    bencher.iter(|| native_7c8607736d8b9d7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C8607736D8B9D7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c8607736d8b9d7e(regime);
                    bencher.iter(|| rust_7c8607736d8b9d7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C8607736D8B9D7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c8607736d8b9d7e(regime);
                    bencher.iter(|| reference_7c8607736d8b9d7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94695F4D787211A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94695f4d787211a7(regime);
                    bencher.iter(|| native_94695f4d787211a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94695F4D787211A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94695f4d787211a7(regime);
                    bencher.iter(|| rust_94695f4d787211a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94695F4D787211A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94695f4d787211a7(regime);
                    bencher.iter(|| reference_94695f4d787211a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E40BC8203C9ED639.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e40bc8203c9ed639(regime);
                    bencher.iter(|| native_e40bc8203c9ed639(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E40BC8203C9ED639.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e40bc8203c9ed639(regime);
                    bencher.iter(|| rust_e40bc8203c9ed639(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E40BC8203C9ED639.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e40bc8203c9ed639(regime);
                    bencher.iter(|| reference_e40bc8203c9ed639(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DEDCA87851B43CA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dedca87851b43ca5(regime);
                    bencher.iter(|| native_dedca87851b43ca5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DEDCA87851B43CA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dedca87851b43ca5(regime);
                    bencher.iter(|| rust_dedca87851b43ca5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DEDCA87851B43CA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dedca87851b43ca5(regime);
                    bencher.iter(|| reference_dedca87851b43ca5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E55ABB2285652729.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e55abb2285652729(regime);
                    bencher.iter(|| native_e55abb2285652729(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E55ABB2285652729.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e55abb2285652729(regime);
                    bencher.iter(|| rust_e55abb2285652729(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E55ABB2285652729.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e55abb2285652729(regime);
                    bencher.iter(|| reference_e55abb2285652729(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A1858470489FEEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a1858470489feee(regime);
                    bencher.iter(|| native_9a1858470489feee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A1858470489FEEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a1858470489feee(regime);
                    bencher.iter(|| rust_9a1858470489feee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A1858470489FEEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a1858470489feee(regime);
                    bencher.iter(|| reference_9a1858470489feee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A780BF93D700FC9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a780bf93d700fc9b(regime);
                    bencher.iter(|| native_a780bf93d700fc9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A780BF93D700FC9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a780bf93d700fc9b(regime);
                    bencher.iter(|| rust_a780bf93d700fc9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A780BF93D700FC9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a780bf93d700fc9b(regime);
                    bencher.iter(|| reference_a780bf93d700fc9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D51566316A0C73E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d51566316a0c73e6(regime);
                    bencher.iter(|| native_d51566316a0c73e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D51566316A0C73E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d51566316a0c73e6(regime);
                    bencher.iter(|| rust_d51566316a0c73e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D51566316A0C73E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d51566316a0c73e6(regime);
                    bencher.iter(|| reference_d51566316a0c73e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B9593246AC4E9C20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b9593246ac4e9c20(regime);
                    bencher.iter(|| native_b9593246ac4e9c20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B9593246AC4E9C20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b9593246ac4e9c20(regime);
                    bencher.iter(|| rust_b9593246ac4e9c20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B9593246AC4E9C20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b9593246ac4e9c20(regime);
                    bencher.iter(|| reference_b9593246ac4e9c20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B28C68A79063FE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b28c68a79063fe6(regime);
                    bencher.iter(|| native_1b28c68a79063fe6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B28C68A79063FE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b28c68a79063fe6(regime);
                    bencher.iter(|| rust_1b28c68a79063fe6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B28C68A79063FE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b28c68a79063fe6(regime);
                    bencher.iter(|| reference_1b28c68a79063fe6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_881D2080FB415CA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_881d2080fb415ca3(regime);
                    bencher.iter(|| native_881d2080fb415ca3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_881D2080FB415CA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_881d2080fb415ca3(regime);
                    bencher.iter(|| rust_881d2080fb415ca3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_881D2080FB415CA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_881d2080fb415ca3(regime);
                    bencher.iter(|| reference_881d2080fb415ca3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20D0426F7236225D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20d0426f7236225d(regime);
                    bencher.iter(|| native_20d0426f7236225d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20D0426F7236225D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20d0426f7236225d(regime);
                    bencher.iter(|| rust_20d0426f7236225d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20D0426F7236225D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20d0426f7236225d(regime);
                    bencher.iter(|| reference_20d0426f7236225d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF61FEA2F53172BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df61fea2f53172be(regime);
                    bencher.iter(|| native_df61fea2f53172be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF61FEA2F53172BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df61fea2f53172be(regime);
                    bencher.iter(|| rust_df61fea2f53172be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF61FEA2F53172BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df61fea2f53172be(regime);
                    bencher.iter(|| reference_df61fea2f53172be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33FC6B55C956FA85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33fc6b55c956fa85(regime);
                    bencher.iter(|| native_33fc6b55c956fa85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33FC6B55C956FA85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33fc6b55c956fa85(regime);
                    bencher.iter(|| rust_33fc6b55c956fa85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33FC6B55C956FA85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33fc6b55c956fa85(regime);
                    bencher.iter(|| reference_33fc6b55c956fa85(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_8D967698E36AB077 , RUST_8D967698E36AB077 , REFERENCE_8D967698E36AB077 , NATIVE_E1899767BBCD15B0 , RUST_E1899767BBCD15B0 , REFERENCE_E1899767BBCD15B0 , NATIVE_EF017A3AF1853DE7 , RUST_EF017A3AF1853DE7 , REFERENCE_EF017A3AF1853DE7 , NATIVE_A62E85CA4B5E1AFE , RUST_A62E85CA4B5E1AFE , REFERENCE_A62E85CA4B5E1AFE , NATIVE_8F0F3FD0F3D48AD6 , RUST_8F0F3FD0F3D48AD6 , REFERENCE_8F0F3FD0F3D48AD6 , NATIVE_0B9E90028093548D , RUST_0B9E90028093548D , REFERENCE_0B9E90028093548D , NATIVE_EAC31DE1762E1E63 , RUST_EAC31DE1762E1E63 , REFERENCE_EAC31DE1762E1E63 , NATIVE_2EAB58512FC5BBFC , RUST_2EAB58512FC5BBFC , REFERENCE_2EAB58512FC5BBFC , NATIVE_D0C237B4359BD816 , RUST_D0C237B4359BD816 , REFERENCE_D0C237B4359BD816 , NATIVE_CC5D8C5E1617308C , RUST_CC5D8C5E1617308C , REFERENCE_CC5D8C5E1617308C , NATIVE_C0F1235F52686629 , RUST_C0F1235F52686629 , REFERENCE_C0F1235F52686629 , NATIVE_CECA0A05F5BDD933 , RUST_CECA0A05F5BDD933 , REFERENCE_CECA0A05F5BDD933 , NATIVE_248B3BEDD7C0F716 , RUST_248B3BEDD7C0F716 , REFERENCE_248B3BEDD7C0F716 , NATIVE_A12F952B530FC368 , RUST_A12F952B530FC368 , REFERENCE_A12F952B530FC368 , NATIVE_A65ACF4C8787CABF , RUST_A65ACF4C8787CABF , REFERENCE_A65ACF4C8787CABF , NATIVE_13FA18842800ABC3 , RUST_13FA18842800ABC3 , REFERENCE_13FA18842800ABC3 , NATIVE_76F16DD947C40046 , RUST_76F16DD947C40046 , REFERENCE_76F16DD947C40046 , NATIVE_065DF9F1732A1A87 , RUST_065DF9F1732A1A87 , REFERENCE_065DF9F1732A1A87 , NATIVE_7C8607736D8B9D7E , RUST_7C8607736D8B9D7E , REFERENCE_7C8607736D8B9D7E , NATIVE_94695F4D787211A7 , RUST_94695F4D787211A7 , REFERENCE_94695F4D787211A7 , NATIVE_E40BC8203C9ED639 , RUST_E40BC8203C9ED639 , REFERENCE_E40BC8203C9ED639 , NATIVE_DEDCA87851B43CA5 , RUST_DEDCA87851B43CA5 , REFERENCE_DEDCA87851B43CA5 , NATIVE_E55ABB2285652729 , RUST_E55ABB2285652729 , REFERENCE_E55ABB2285652729 , NATIVE_9A1858470489FEEE , RUST_9A1858470489FEEE , REFERENCE_9A1858470489FEEE , NATIVE_A780BF93D700FC9B , RUST_A780BF93D700FC9B , REFERENCE_A780BF93D700FC9B , NATIVE_D51566316A0C73E6 , RUST_D51566316A0C73E6 , REFERENCE_D51566316A0C73E6 , NATIVE_B9593246AC4E9C20 , RUST_B9593246AC4E9C20 , REFERENCE_B9593246AC4E9C20 , NATIVE_1B28C68A79063FE6 , RUST_1B28C68A79063FE6 , REFERENCE_1B28C68A79063FE6 , NATIVE_881D2080FB415CA3 , RUST_881D2080FB415CA3 , REFERENCE_881D2080FB415CA3 , NATIVE_20D0426F7236225D , RUST_20D0426F7236225D , REFERENCE_20D0426F7236225D , NATIVE_DF61FEA2F53172BE , RUST_DF61FEA2F53172BE , REFERENCE_DF61FEA2F53172BE , NATIVE_33FC6B55C956FA85 , RUST_33FC6B55C956FA85 , REFERENCE_33FC6B55C956FA85] , } , } ,);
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
