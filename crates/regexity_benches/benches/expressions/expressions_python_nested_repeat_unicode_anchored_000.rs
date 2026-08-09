//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_nested_repeat_unicode_anchored_000";
regexity::regex!(
    Native0,
    "(?x)\n(?P<location>^.*)(?:^|/)\n(?P<name>\n    (?P<shortname>\\w+?)\n    (?:\\.(?P<version>[^._]+))?\n    (?:_(?P<suffix>[^._]+))?\n    \\.dylib$\n)\n",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?x)\n(?P<location>^.*)(?:^|/)\n(?P<name>\n    (?P<shortname>\\w+?)\n    (?:\\.(?P<version>[^._]+))?\n    (?:_(?P<suffix>[^._]+))?\n    \\.dylib$\n)\n",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?P<dir>[a-zA-Z_]\\w*)[ \\t]*(?:[ \\t]+(?P<param>[^ \\t].*))?$",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?P<dir>[a-zA-Z_]\\w*)[ \\t]*(?:[ \\t]+(?P<param>[^ \\t].*))?$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?P<callname>[a-zA-Z_][\\w.]*)[ \\t]*\\((?P<callparams>.+?)?\\)$",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?P<callname>[a-zA-Z_][\\w.]*)[ \\t]*\\((?P<callparams>.+?)?\\)$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "( *</?[\\w:]+)(.*?)(/?>)([^<]*</[\\w:]+>)?$",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "( *</?[\\w:]+)(.*?)(/?>)([^<]*</[\\w:]+>)?$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(?isx)\n                    (<video(?:-js)?\\s+[^>]*\\bdata-video-id\\s*=\\s*['\"]?[^>]+>)\n                    (?:.*?\n                        (<script[^>]+\n                            src=[\"\\'](?:https?:)?//players\\.brightcove\\.net/\n                            (\\d+)/([^/]+)_([^/]+)/index(?:\\.min)?\\.js\n                        )\n                    )?\n                ",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(?isx)\n                    (<video(?:-js)?\\s+[^>]*\\bdata-video-id\\s*=\\s*['\"]?[^>]+>)\n                    (?:.*?\n                        (<script[^>]+\n                            src=[\"\\'](?:https?:)?//players\\.brightcove\\.net/\n                            (\\d+)/([^/]+)_([^/]+)/index(?:\\.min)?\\.js\n                        )\n                    )?\n                ",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?P<hour>\\d{1,2}):(?P<minute>\\d{1,2})(?::(?P<second>\\d{1,2})(?:\\.(?P<microsecond>\\d{1,6})\\d{0,6})?)?(?P<tzinfo>Z|[+-]\\d{2}(?::?\\d{2})?)?$",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(?P<hour>\\d{1,2}):(?P<minute>\\d{1,2})(?::(?P<second>\\d{1,2})(?:\\.(?P<microsecond>\\d{1,6})\\d{0,6})?)?(?P<tzinfo>Z|[+-]\\d{2}(?::?\\d{2})?)?$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "((?: COLLATE.*)?)$", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "((?: COLLATE.*)?)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(exit|quit)(\\s*\\(.*\\))?$", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(exit|quit)(\\s*\\(.*\\))?$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?P<bw>best|worst|b|w)(?P<type>video|audio|v|a)?(?P<mod>\\*)?(?:\\.(?P<n>[1-9]\\d*))?$",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(?P<bw>best|worst|b|w)(?P<type>video|audio|v|a)?(?P<mod>\\*)?(?:\\.(?P<n>[1-9]\\d*))?$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(?P<sun>(sunrise|sunset))(\\s*(?P<sign>[-+])\\s*(?P<offset>.*?))?$",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(?P<sun>(sunrise|sunset))(\\s*(?P<sign>[-+])\\s*(?P<offset>.*?))?$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(?P<namever>(?P<name>.+?)-(?P<ver>\\d[^-]*))(-(?P<build>\\d[^-]*))?-(?P<pyver>[^-]+)-(?P<abi>[^-]+)-(?P<plat>[^-]+)\\.whl$",
    dialect = Python
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(?P<namever>(?P<name>.+?)-(?P<ver>\\d[^-]*))(-(?P<build>\\d[^-]*))?-(?P<pyver>[^-]+)-(?P<abi>[^-]+)-(?P<plat>[^-]+)\\.whl$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(?P<path>(?P<page>.+)[(.](?P<section>[1-9]\\w*)?\\)?)$",
    dialect = Python
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(?P<path>(?P<page>.+)[(.](?P<section>[1-9]\\w*)?\\)?)$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(([^!=<>~ ]+)(?:[!=<>~ ].*)?$)",
    dialect = Python
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(([^!=<>~ ]+)(?:[!=<>~ ].*)?$)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^([a-zA-Z_:][a-zA-Z0-9_:]*)(\\{.*\\})? (-?[0-9.eE+]+)$",
    dialect = Python
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^([a-zA-Z_:][a-zA-Z0-9_:]*)(\\{.*\\})? (-?[0-9.eE+]+)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(?P<name>[a-zA-Z_][\\w.]*)[ \\t]*(?:\\([ \\t]*(?P<args>.*)[ \\t]*\\))?$",
    dialect = Python
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(?P<name>[a-zA-Z_][\\w.]*)[ \\t]*(?:\\([ \\t]*(?P<args>.*)[ \\t]*\\))?$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(?P<name>[a-zA-Z_]\\w*)[ \\t]*\\(\\s*(?P<args>.+)?\\s*\\)$",
    dialect = Python
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^(?P<name>[a-zA-Z_]\\w*)[ \\t]*\\(\\s*(?P<args>.+)?\\s*\\)$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^(?P<loopexpr>[a-zA-Z_]\\w*(\\s*,\\s*[a-zA-Z_]\\w*)*)\\s+in\\s+(?P<iter>.+)$",
    dialect = Python
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^(?P<loopexpr>[a-zA-Z_]\\w*(\\s*,\\s*[a-zA-Z_]\\w*)*)\\s+in\\s+(?P<iter>.+)$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(.+?:(?:\\d+)?): \\((DEBUG|INFO|WARNING|ERROR|SEVERE)/(\\d+)?\\) ",
    dialect = Python
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^(.+?:(?:\\d+)?): \\((DEBUG|INFO|WARNING|ERROR|SEVERE)/(\\d+)?\\) ",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^(?P<N>\\d+(?:\\.\\d+)?)\\s+deg\\s+(?P<dir>rising|setting)$",
    dialect = Python
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^(?P<N>\\d+(?:\\.\\d+)?)\\s+deg\\s+(?P<dir>rising|setting)$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^([0-9]*\\.?[0-9]+)(?:\\s*([A-Za-z]+))?\\s*$",
    dialect = Python
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^([0-9]*\\.?[0-9]+)(?:\\s*([A-Za-z]+))?\\s*$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^((?:\\[[^]]+\\]: )?PS[^>]*> ?)(.*\\n?)",
    dialect = Python
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^((?:\\[[^]]+\\]: )?PS[^>]*> ?)(.*\\n?)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^(?P<name>(?:[(]\\s*)?[a-zA-Z_]\\w*(?:\\s*,\\s*[a-zA-Z_]\\w*)*(?:\\s*[)])?)\\s*(?:=\\s*(?P<expr>.*))?$",
    dialect = Python
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^(?P<name>(?:[(]\\s*)?[a-zA-Z_]\\w*(?:\\s*,\\s*[a-zA-Z_]\\w*)*(?:\\s*[)])?)\\s*(?:=\\s*(?P<expr>.*))?$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(?P<bucket>projects/[^/]+/buckets/[^/]+)(?:/.*)?$",
    dialect = Python
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(?P<bucket>projects/[^/]+/buckets/[^/]+)(?:/.*)?$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(?P<bucket>projects/[^/]+/buckets/[^/]+)/managedFolders(?:/.*)?$",
    dialect = Python
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^(?P<bucket>projects/[^/]+/buckets/[^/]+)/managedFolders(?:/.*)?$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(?P<bucket>projects/[^/]+/buckets/[^/]+)/objects(?:/.*)?$",
    dialect = Python
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^(?P<bucket>projects/[^/]+/buckets/[^/]+)/objects(?:/.*)?$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(/[^?#]*)(?:\\?([^#]*))?(?:#.*)?$",
    dialect = Python
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(/[^?#]*)(?:\\?([^#]*))?(?:#.*)?$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^((?:(?:\\[.*?\\])|(?:\\(\\S+\\))?(?:| |sh\\S*?|\\w+\\S+[@:]\\S+(?:\\s+\\S+)?|\\[\\S+[@:][^\\n]+\\].+))\\s*[$#%]\\s*)(.*\\n?)",
    dialect = Python
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^((?:(?:\\[.*?\\])|(?:\\(\\S+\\))?(?:| |sh\\S*?|\\w+\\S+[@:]\\S+(?:\\s+\\S+)?|\\[\\S+[@:][^\\n]+\\].+))\\s*[$#%]\\s*)(.*\\n?)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^(.+?)(?:\\[(.+?)])?(?:\\s+\\((.+)\\))?$",
    dialect = Python
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^(.+?)(?:\\[(.+?)])?(?:\\s+\\((.+)\\))?$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(?sx)\n                    ^(.+?)(?:\n                        アニメの動画を無料で見るならABEMA！| # anime\n                        等、.+ # applies for most of categories\n                    )?\n                ",
    dialect = Python
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(?sx)\n                    ^(.+?)(?:\n                        アニメの動画を無料で見るならABEMA！| # anime\n                        等、.+ # applies for most of categories\n                    )?\n                ",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^(\\w+)\\s*=\\s*(\\w+(?:\\.\\w+)+)\\s*$",
    dialect = Python
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^(\\w+)\\s*=\\s*(\\w+(?:\\.\\w+)+)\\s*$",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^(\\d+)\\.(\\d+)\\.(\\d+((a|b|rc)\\d+)?)(\\.post\\d+)?(\\.dev\\d*)?$",
    dialect = Python
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^(\\d+)\\.(\\d+)\\.(\\d+((a|b|rc)\\d+)?)(\\.post\\d+)?(\\.dev\\d*)?$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^(\\d+) \\. (\\d+) (\\. (\\d+))? ([ab](\\d+))?$",
    dialect = Python
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^(\\d+) \\. (\\d+) (\\. (\\d+))? ([ab](\\d+))?$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1763usize,
        id: "f468ccaf24b863c4",
        pattern: "(?x)\n(?P<location>^.*)(?:^|/)\n(?P<name>\n    (?P<shortname>\\w+?)\n    (?:\\.(?P<version>[^._]+))?\n    (?:_(?P<suffix>[^._]+))?\n    \\.dylib$\n)\n",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/ctypes/macholib/dylib.py#L9",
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
        index: 15022usize,
        id: "eaf0b1851a8cbb91",
        pattern: "(?P<dir>[a-zA-Z_]\\w*)[ \\t]*(?:[ \\t]+(?P<param>[^ \\t].*))?$",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L100",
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
        index: 15023usize,
        id: "cc4cad64bbff8252",
        pattern: "(?P<callname>[a-zA-Z_][\\w.]*)[ \\t]*\\((?P<callparams>.+?)?\\)$",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L103",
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
        index: 14913usize,
        id: "a39ac5b816b6a4f0",
        pattern: "( *</?[\\w:]+)(.*?)(/?>)([^<]*</[\\w:]+>)?$",
        engine: "Python re",
        url: "https://github.com/python-openxml/python-docx/blob/e45454602b53e8e572b179ccf1c91093ec9f4ed7/src/docx/oxml/xmlchemy.py#L41",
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
        index: 1635usize,
        id: "5a1e18f3ca72e410",
        pattern: "(?isx)\n                    (<video(?:-js)?\\s+[^>]*\\bdata-video-id\\s*=\\s*['\"]?[^>]+>)\n                    (?:.*?\n                        (<script[^>]+\n                            src=[\"\\'](?:https?:)?//players\\.brightcove\\.net/\n                            (\\d+)/([^/]+)_([^/]+)/index(?:\\.min)?\\.js\n                        )\n                    )?\n                ",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/brightcove.py#L800",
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
        index: 1396usize,
        id: "89c5c2d6f8a58bb2",
        pattern: "(?P<hour>\\d{1,2}):(?P<minute>\\d{1,2})(?::(?P<second>\\d{1,2})(?:\\.(?P<microsecond>\\d{1,6})\\d{0,6})?)?(?P<tzinfo>Z|[+-]\\d{2}(?::?\\d{2})?)?$",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/v1/datetime_parse.py#L31",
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
        index: 544usize,
        id: "eb3368774bc53b4f",
        pattern: "((?: COLLATE.*)?)$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/dialects/postgresql/base.py#L3249",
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
        index: 3049usize,
        id: "3dbfa0c1bb743475",
        pattern: "(exit|quit)(\\s*\\(.*\\))?$",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/history.py#L774",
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
        index: 1392usize,
        id: "c27088263be096e0",
        pattern: "(?P<bw>best|worst|b|w)(?P<type>video|audio|v|a)?(?P<mod>\\*)?(?:\\.(?P<n>[1-9]\\d*))?$",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/YoutubeDL.py#L2592",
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
        index: 14938usize,
        id: "7a1797edc60f989e",
        pattern: "^(?P<sun>(sunrise|sunset))(\\s*(?P<sign>[-+])\\s*(?P<offset>.*?))?$",
        engine: "Python re",
        url: "https://github.com/AppDaemon/appdaemon/blob/b8b06ba7e39b19674c49c2e0d196f10f422a107c/appdaemon/utils/parse.py#L96",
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
        index: 9492usize,
        id: "1992645b30c09eca",
        pattern: "^(?P<namever>(?P<name>.+?)-(?P<ver>\\d[^-]*))(-(?P<build>\\d[^-]*))?-(?P<pyver>[^-]+)-(?P<abi>[^-]+)-(?P<plat>[^-]+)\\.whl$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/utils/patterns.py#L6",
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
        index: 9497usize,
        id: "41cf672319298ef4",
        pattern: "^(?P<path>(?P<page>.+)[(.](?P<section>[1-9]\\w*)?\\)?)$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/roles.py#L532",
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
        index: 8802usize,
        id: "4db680a34e7d0e7b",
        pattern: "^(([^!=<>~ ]+)(?:[!=<>~ ].*)?$)",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/setup.py#L168",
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
        index: 15274usize,
        id: "4b6cb1c1dac24375",
        pattern: "^([a-zA-Z_:][a-zA-Z0-9_:]*)(\\{.*\\})? (-?[0-9.eE+]+)$",
        engine: "Python re",
        url: "https://github.com/pawelkwaczynski/coffee-paladin/blob/a34409d2cac60762645c6e2bb8fc47533f28a004/tests/test_metryki.py#L95",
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
        index: 15026usize,
        id: "98c50d3ca8560e71",
        pattern: "^(?P<name>[a-zA-Z_][\\w.]*)[ \\t]*(?:\\([ \\t]*(?P<args>.*)[ \\t]*\\))?$",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L112",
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
        index: 15025usize,
        id: "66ea5ad3eb1320f4",
        pattern: "^(?P<name>[a-zA-Z_]\\w*)[ \\t]*\\(\\s*(?P<args>.+)?\\s*\\)$",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L109",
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
        index: 15031usize,
        id: "8fbd659dccf7f975",
        pattern: "^(?P<loopexpr>[a-zA-Z_]\\w*(\\s*,\\s*[a-zA-Z_]\\w*)*)\\s+in\\s+(?P<iter>.+)$",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L126",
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
        index: 8951usize,
        id: "6480425c7cf4428d",
        pattern: "^(.+?:(?:\\d+)?): \\((DEBUG|INFO|WARNING|ERROR|SEVERE)/(\\d+)?\\) ",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/docutils.py#L31",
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
        index: 14964usize,
        id: "8b230399ab9ecd45",
        pattern: "^(?P<N>\\d+(?:\\.\\d+)?)\\s+deg\\s+(?P<dir>rising|setting)$",
        engine: "Python re",
        url: "https://github.com/AppDaemon/appdaemon/blob/b8b06ba7e39b19674c49c2e0d196f10f422a107c/appdaemon/scheduler.py#L40",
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
        index: 9655usize,
        id: "043d3a3841b42199",
        pattern: "^([0-9]*\\.?[0-9]+)(?:\\s*([A-Za-z]+))?\\s*$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/common/text/formatters.py#L68",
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
        index: 15504usize,
        id: "caa3cc0dad19f0f5",
        pattern: "^((?:\\[[^]]+\\]: )?PS[^>]*> ?)(.*\\n?)",
        engine: "Python re",
        url: "https://github.com/zekriHichem/IloveFlask/blob/2cda9782244847ef5b4f8bbdb5eda66d35498b2f/venv/Lib/site-packages/pygments/lexers/shell.py#L779",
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
        index: 15029usize,
        id: "aa2dd410d0d1ec86",
        pattern: "^(?P<name>(?:[(]\\s*)?[a-zA-Z_]\\w*(?:\\s*,\\s*[a-zA-Z_]\\w*)*(?:\\s*[)])?)\\s*(?:=\\s*(?P<expr>.*))?$",
        engine: "Python re",
        url: "https://github.com/aradi/fypp/blob/fc255be56ee2b0ad5833ecb567a477db2cc61167/src/fypp.py#L119",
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
        index: 15174usize,
        id: "d9535833f7e193d5",
        pattern: "^(?P<bucket>projects/[^/]+/buckets/[^/]+)(?:/.*)?$",
        engine: "Python re",
        url: "https://github.com/taha-0007/projet-dev-mobile-a7san-7issa/blob/53754eedaae311cbdc93f4b74fefe806cdf92179/edu_backend/venv/Lib/site-packages/google/cloud/_storage_v2/services/storage/async_client.py#L1145",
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
        index: 15176usize,
        id: "e3c0c54258119f06",
        pattern: "^(?P<bucket>projects/[^/]+/buckets/[^/]+)/managedFolders(?:/.*)?$",
        engine: "Python re",
        url: "https://github.com/taha-0007/projet-dev-mobile-a7san-7issa/blob/53754eedaae311cbdc93f4b74fefe806cdf92179/edu_backend/venv/Lib/site-packages/google/cloud/_storage_v2/services/storage/async_client.py#L1448",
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
        index: 15175usize,
        id: "fc9db7badf5795e8",
        pattern: "^(?P<bucket>projects/[^/]+/buckets/[^/]+)/objects(?:/.*)?$",
        engine: "Python re",
        url: "https://github.com/taha-0007/projet-dev-mobile-a7san-7issa/blob/53754eedaae311cbdc93f4b74fefe806cdf92179/edu_backend/venv/Lib/site-packages/google/cloud/_storage_v2/services/storage/async_client.py#L1441",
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
        index: 15044usize,
        id: "acc5ca7929e00557",
        pattern: "^(/[^?#]*)(?:\\?([^#]*))?(?:#.*)?$",
        engine: "Python re",
        url: "https://github.com/ndg63276/alexa-sky-hd/blob/cc657a9199ea2191d6ec320a36798f556eae2306/urllib3/util/url.py#L58",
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
        index: 15501usize,
        id: "9358b36e6c96c74b",
        pattern: "^((?:(?:\\[.*?\\])|(?:\\(\\S+\\))?(?:| |sh\\S*?|\\w+\\S+[@:]\\S+(?:\\s+\\S+)?|\\[\\S+[@:][^\\n]+\\].+))\\s*[$#%]\\s*)(.*\\n?)",
        engine: "Python re",
        url: "https://github.com/zekriHichem/IloveFlask/blob/2cda9782244847ef5b4f8bbdb5eda66d35498b2f/venv/Lib/site-packages/pygments/lexers/shell.py#L231",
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
        index: 8929usize,
        id: "ccf144fc502adeaa",
        pattern: "^(.+?)(?:\\[(.+?)])?(?:\\s+\\((.+)\\))?$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/packages/locker.py#L460",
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
        index: 1750usize,
        id: "0c9f7864d10be0a7",
        pattern: "(?sx)\n                    ^(.+?)(?:\n                        アニメの動画を無料で見るならABEMA！| # anime\n                        等、.+ # applies for most of categories\n                    )?\n                ",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/abematv.py#L342",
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
        index: 15532usize,
        id: "a916edec9a8dc50e",
        pattern: "^(\\w+)\\s*=\\s*(\\w+(?:\\.\\w+)+)\\s*$",
        engine: "Python re",
        url: "https://github.com/Yukun-Cui/baai-internship/blob/715c24a7702cf210e436ef08f0e82d27c46df10b/skills/flaggems-pr-submit/scripts/check_operator.py#L1488",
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
        index: 9969usize,
        id: "66e7e4ecdf739b8d",
        pattern: "^(\\d+)\\.(\\d+)\\.(\\d+((a|b|rc)\\d+)?)(\\.post\\d+)?(\\.dev\\d*)?$",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/setupbase.py#L168",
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
        index: 9952usize,
        id: "e115b59dbaafc160",
        pattern: "^(\\d+) \\. (\\d+) (\\. (\\d+))? ([ab](\\d+))?$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/compat/version.py#L136",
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
    fn setup_native_f468ccaf24b863c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F468CCAF24B863C4,
        GROUP_NAME,
        "count_python_x_p_location_p_f468ccaf24b863c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f468ccaf24b863c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f468ccaf24b863c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f468ccaf24b863c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f468ccaf24b863c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f468ccaf24b863c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f468ccaf24b863c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f468ccaf24b863c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f468ccaf24b863c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_f468ccaf24b863c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f468ccaf24b863c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_f468ccaf24b863c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f468ccaf24b863c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f468ccaf24b863c4)]
    fn native_f468ccaf24b863c4(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f468ccaf24b863c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f468ccaf24b863c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F468CCAF24B863C4,
        GROUP_NAME,
        "count_rust_x_p_location_p_f468ccaf24b863c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f468ccaf24b863c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f468ccaf24b863c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f468ccaf24b863c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f468ccaf24b863c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f468ccaf24b863c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f468ccaf24b863c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f468ccaf24b863c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f468ccaf24b863c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f468ccaf24b863c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f468ccaf24b863c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f468ccaf24b863c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f468ccaf24b863c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f468ccaf24b863c4)]
    fn rust_f468ccaf24b863c4(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f468ccaf24b863c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f468ccaf24b863c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F468CCAF24B863C4,
        GROUP_NAME,
        "count_rust_x_p_location_p_f468ccaf24b863c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f468ccaf24b863c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f468ccaf24b863c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f468ccaf24b863c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f468ccaf24b863c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f468ccaf24b863c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f468ccaf24b863c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f468ccaf24b863c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f468ccaf24b863c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f468ccaf24b863c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f468ccaf24b863c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f468ccaf24b863c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f468ccaf24b863c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f468ccaf24b863c4)]
    fn reference_f468ccaf24b863c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f468ccaf24b863c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eaf0b1851a8cbb91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EAF0B1851A8CBB91,
        GROUP_NAME,
        "count_python_p_dir_a_za_eaf0b1851a8cbb91"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eaf0b1851a8cbb91)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eaf0b1851a8cbb91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eaf0b1851a8cbb91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eaf0b1851a8cbb91)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eaf0b1851a8cbb91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eaf0b1851a8cbb91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eaf0b1851a8cbb91)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eaf0b1851a8cbb91)]
    #[bench::space_run(args = (8usize), setup = setup_native_eaf0b1851a8cbb91)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eaf0b1851a8cbb91)]
    #[bench::alternating(args = (10usize), setup = setup_native_eaf0b1851a8cbb91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eaf0b1851a8cbb91)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eaf0b1851a8cbb91)]
    fn native_eaf0b1851a8cbb91(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eaf0b1851a8cbb91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eaf0b1851a8cbb91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAF0B1851A8CBB91,
        GROUP_NAME,
        "count_rust_p_dir_a_za_eaf0b1851a8cbb91"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eaf0b1851a8cbb91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eaf0b1851a8cbb91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eaf0b1851a8cbb91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eaf0b1851a8cbb91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eaf0b1851a8cbb91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eaf0b1851a8cbb91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eaf0b1851a8cbb91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eaf0b1851a8cbb91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eaf0b1851a8cbb91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eaf0b1851a8cbb91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eaf0b1851a8cbb91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eaf0b1851a8cbb91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eaf0b1851a8cbb91)]
    fn rust_eaf0b1851a8cbb91(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eaf0b1851a8cbb91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eaf0b1851a8cbb91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAF0B1851A8CBB91,
        GROUP_NAME,
        "count_rust_p_dir_a_za_eaf0b1851a8cbb91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eaf0b1851a8cbb91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eaf0b1851a8cbb91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eaf0b1851a8cbb91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eaf0b1851a8cbb91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eaf0b1851a8cbb91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eaf0b1851a8cbb91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eaf0b1851a8cbb91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eaf0b1851a8cbb91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eaf0b1851a8cbb91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eaf0b1851a8cbb91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eaf0b1851a8cbb91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eaf0b1851a8cbb91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eaf0b1851a8cbb91)]
    fn reference_eaf0b1851a8cbb91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eaf0b1851a8cbb91"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc4cad64bbff8252(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC4CAD64BBFF8252,
        GROUP_NAME,
        "count_python_p_callname_a_za_cc4cad64bbff8252"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc4cad64bbff8252)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc4cad64bbff8252)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc4cad64bbff8252)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc4cad64bbff8252)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc4cad64bbff8252)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc4cad64bbff8252)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc4cad64bbff8252)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc4cad64bbff8252)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc4cad64bbff8252)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc4cad64bbff8252)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc4cad64bbff8252)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc4cad64bbff8252)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc4cad64bbff8252)]
    fn native_cc4cad64bbff8252(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc4cad64bbff8252"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc4cad64bbff8252(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC4CAD64BBFF8252,
        GROUP_NAME,
        "count_rust_p_callname_a_za_cc4cad64bbff8252"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc4cad64bbff8252)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc4cad64bbff8252)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc4cad64bbff8252)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc4cad64bbff8252)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc4cad64bbff8252)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc4cad64bbff8252)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc4cad64bbff8252)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc4cad64bbff8252)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc4cad64bbff8252)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc4cad64bbff8252)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc4cad64bbff8252)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc4cad64bbff8252)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc4cad64bbff8252)]
    fn rust_cc4cad64bbff8252(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc4cad64bbff8252"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc4cad64bbff8252(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC4CAD64BBFF8252,
        GROUP_NAME,
        "count_rust_p_callname_a_za_cc4cad64bbff8252"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc4cad64bbff8252)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc4cad64bbff8252)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc4cad64bbff8252)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc4cad64bbff8252)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc4cad64bbff8252)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc4cad64bbff8252)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc4cad64bbff8252)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc4cad64bbff8252)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc4cad64bbff8252)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc4cad64bbff8252)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc4cad64bbff8252)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc4cad64bbff8252)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc4cad64bbff8252)]
    fn reference_cc4cad64bbff8252(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc4cad64bbff8252"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a39ac5b816b6a4f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A39AC5B816B6A4F0,
        GROUP_NAME,
        "count_python_w_w_a39ac5b816b6a4f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a39ac5b816b6a4f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a39ac5b816b6a4f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a39ac5b816b6a4f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a39ac5b816b6a4f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a39ac5b816b6a4f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a39ac5b816b6a4f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a39ac5b816b6a4f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a39ac5b816b6a4f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_a39ac5b816b6a4f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a39ac5b816b6a4f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_a39ac5b816b6a4f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a39ac5b816b6a4f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a39ac5b816b6a4f0)]
    fn native_a39ac5b816b6a4f0(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a39ac5b816b6a4f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a39ac5b816b6a4f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A39AC5B816B6A4F0, GROUP_NAME, "count_rust_w_w_a39ac5b816b6a4f0")]
    #[bench::empty(args = (0usize), setup = setup_rust_a39ac5b816b6a4f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a39ac5b816b6a4f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a39ac5b816b6a4f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a39ac5b816b6a4f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a39ac5b816b6a4f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a39ac5b816b6a4f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a39ac5b816b6a4f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a39ac5b816b6a4f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a39ac5b816b6a4f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a39ac5b816b6a4f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a39ac5b816b6a4f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a39ac5b816b6a4f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a39ac5b816b6a4f0)]
    fn rust_a39ac5b816b6a4f0(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a39ac5b816b6a4f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a39ac5b816b6a4f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A39AC5B816B6A4F0,
        GROUP_NAME,
        "count_rust_w_w_a39ac5b816b6a4f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a39ac5b816b6a4f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a39ac5b816b6a4f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a39ac5b816b6a4f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a39ac5b816b6a4f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a39ac5b816b6a4f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a39ac5b816b6a4f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a39ac5b816b6a4f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a39ac5b816b6a4f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a39ac5b816b6a4f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a39ac5b816b6a4f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a39ac5b816b6a4f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a39ac5b816b6a4f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a39ac5b816b6a4f0)]
    fn reference_a39ac5b816b6a4f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a39ac5b816b6a4f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a1e18f3ca72e410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A1E18F3CA72E410,
        GROUP_NAME,
        "count_python_isx_video_js_s_5a1e18f3ca72e410"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a1e18f3ca72e410)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a1e18f3ca72e410)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a1e18f3ca72e410)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a1e18f3ca72e410)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a1e18f3ca72e410)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a1e18f3ca72e410)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a1e18f3ca72e410)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a1e18f3ca72e410)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a1e18f3ca72e410)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a1e18f3ca72e410)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a1e18f3ca72e410)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a1e18f3ca72e410)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a1e18f3ca72e410)]
    fn native_5a1e18f3ca72e410(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a1e18f3ca72e410"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a1e18f3ca72e410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A1E18F3CA72E410,
        GROUP_NAME,
        "count_rust_isx_video_js_s_5a1e18f3ca72e410"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a1e18f3ca72e410)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a1e18f3ca72e410)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a1e18f3ca72e410)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a1e18f3ca72e410)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a1e18f3ca72e410)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a1e18f3ca72e410)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a1e18f3ca72e410)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a1e18f3ca72e410)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a1e18f3ca72e410)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a1e18f3ca72e410)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a1e18f3ca72e410)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a1e18f3ca72e410)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a1e18f3ca72e410)]
    fn rust_5a1e18f3ca72e410(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a1e18f3ca72e410"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a1e18f3ca72e410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A1E18F3CA72E410,
        GROUP_NAME,
        "count_rust_isx_video_js_s_5a1e18f3ca72e410"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a1e18f3ca72e410)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a1e18f3ca72e410)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a1e18f3ca72e410)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a1e18f3ca72e410)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a1e18f3ca72e410)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a1e18f3ca72e410)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a1e18f3ca72e410)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a1e18f3ca72e410)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a1e18f3ca72e410)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a1e18f3ca72e410)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a1e18f3ca72e410)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a1e18f3ca72e410)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a1e18f3ca72e410)]
    fn reference_5a1e18f3ca72e410(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a1e18f3ca72e410"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89c5c2d6f8a58bb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_89C5C2D6F8A58BB2,
        GROUP_NAME,
        "count_python_p_hour_d_1_89c5c2d6f8a58bb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_89c5c2d6f8a58bb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89c5c2d6f8a58bb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89c5c2d6f8a58bb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89c5c2d6f8a58bb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89c5c2d6f8a58bb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89c5c2d6f8a58bb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89c5c2d6f8a58bb2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89c5c2d6f8a58bb2)]
    #[bench::space_run(args = (8usize), setup = setup_native_89c5c2d6f8a58bb2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89c5c2d6f8a58bb2)]
    #[bench::alternating(args = (10usize), setup = setup_native_89c5c2d6f8a58bb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89c5c2d6f8a58bb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89c5c2d6f8a58bb2)]
    fn native_89c5c2d6f8a58bb2(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89c5c2d6f8a58bb2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89c5c2d6f8a58bb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89C5C2D6F8A58BB2,
        GROUP_NAME,
        "count_rust_p_hour_d_1_89c5c2d6f8a58bb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89c5c2d6f8a58bb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89c5c2d6f8a58bb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89c5c2d6f8a58bb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89c5c2d6f8a58bb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89c5c2d6f8a58bb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89c5c2d6f8a58bb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89c5c2d6f8a58bb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89c5c2d6f8a58bb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89c5c2d6f8a58bb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89c5c2d6f8a58bb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89c5c2d6f8a58bb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89c5c2d6f8a58bb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89c5c2d6f8a58bb2)]
    fn rust_89c5c2d6f8a58bb2(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89c5c2d6f8a58bb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89c5c2d6f8a58bb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89C5C2D6F8A58BB2,
        GROUP_NAME,
        "count_rust_p_hour_d_1_89c5c2d6f8a58bb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89c5c2d6f8a58bb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89c5c2d6f8a58bb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89c5c2d6f8a58bb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89c5c2d6f8a58bb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89c5c2d6f8a58bb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89c5c2d6f8a58bb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89c5c2d6f8a58bb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89c5c2d6f8a58bb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89c5c2d6f8a58bb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89c5c2d6f8a58bb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89c5c2d6f8a58bb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89c5c2d6f8a58bb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89c5c2d6f8a58bb2)]
    fn reference_89c5c2d6f8a58bb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89c5c2d6f8a58bb2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb3368774bc53b4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB3368774BC53B4F,
        GROUP_NAME,
        "count_python_collate_eb3368774bc53b4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb3368774bc53b4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb3368774bc53b4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb3368774bc53b4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb3368774bc53b4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb3368774bc53b4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb3368774bc53b4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb3368774bc53b4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb3368774bc53b4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb3368774bc53b4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb3368774bc53b4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb3368774bc53b4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb3368774bc53b4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb3368774bc53b4f)]
    fn native_eb3368774bc53b4f(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb3368774bc53b4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb3368774bc53b4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB3368774BC53B4F,
        GROUP_NAME,
        "count_rust_collate_eb3368774bc53b4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb3368774bc53b4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb3368774bc53b4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb3368774bc53b4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb3368774bc53b4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb3368774bc53b4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb3368774bc53b4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb3368774bc53b4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb3368774bc53b4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb3368774bc53b4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb3368774bc53b4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb3368774bc53b4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb3368774bc53b4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb3368774bc53b4f)]
    fn rust_eb3368774bc53b4f(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb3368774bc53b4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb3368774bc53b4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB3368774BC53B4F,
        GROUP_NAME,
        "count_rust_collate_eb3368774bc53b4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb3368774bc53b4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb3368774bc53b4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb3368774bc53b4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb3368774bc53b4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb3368774bc53b4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb3368774bc53b4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb3368774bc53b4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb3368774bc53b4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb3368774bc53b4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb3368774bc53b4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb3368774bc53b4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb3368774bc53b4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb3368774bc53b4f)]
    fn reference_eb3368774bc53b4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb3368774bc53b4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3dbfa0c1bb743475(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3DBFA0C1BB743475,
        GROUP_NAME,
        "count_python_exit_quit_s_3dbfa0c1bb743475"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3dbfa0c1bb743475)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3dbfa0c1bb743475)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3dbfa0c1bb743475)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3dbfa0c1bb743475)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3dbfa0c1bb743475)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3dbfa0c1bb743475)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3dbfa0c1bb743475)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3dbfa0c1bb743475)]
    #[bench::space_run(args = (8usize), setup = setup_native_3dbfa0c1bb743475)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3dbfa0c1bb743475)]
    #[bench::alternating(args = (10usize), setup = setup_native_3dbfa0c1bb743475)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3dbfa0c1bb743475)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3dbfa0c1bb743475)]
    fn native_3dbfa0c1bb743475(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3dbfa0c1bb743475"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3dbfa0c1bb743475(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3DBFA0C1BB743475,
        GROUP_NAME,
        "count_rust_exit_quit_s_3dbfa0c1bb743475"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3dbfa0c1bb743475)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3dbfa0c1bb743475)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3dbfa0c1bb743475)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3dbfa0c1bb743475)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3dbfa0c1bb743475)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3dbfa0c1bb743475)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3dbfa0c1bb743475)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3dbfa0c1bb743475)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3dbfa0c1bb743475)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3dbfa0c1bb743475)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3dbfa0c1bb743475)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3dbfa0c1bb743475)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3dbfa0c1bb743475)]
    fn rust_3dbfa0c1bb743475(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3dbfa0c1bb743475"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3dbfa0c1bb743475(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DBFA0C1BB743475,
        GROUP_NAME,
        "count_rust_exit_quit_s_3dbfa0c1bb743475"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3dbfa0c1bb743475)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3dbfa0c1bb743475)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3dbfa0c1bb743475)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3dbfa0c1bb743475)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3dbfa0c1bb743475)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3dbfa0c1bb743475)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3dbfa0c1bb743475)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3dbfa0c1bb743475)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3dbfa0c1bb743475)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3dbfa0c1bb743475)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3dbfa0c1bb743475)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3dbfa0c1bb743475)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3dbfa0c1bb743475)]
    fn reference_3dbfa0c1bb743475(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3dbfa0c1bb743475"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c27088263be096e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C27088263BE096E0,
        GROUP_NAME,
        "count_python_p_bw_best_worst_c27088263be096e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c27088263be096e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c27088263be096e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c27088263be096e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c27088263be096e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c27088263be096e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c27088263be096e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c27088263be096e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c27088263be096e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_c27088263be096e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c27088263be096e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_c27088263be096e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c27088263be096e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c27088263be096e0)]
    fn native_c27088263be096e0(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c27088263be096e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c27088263be096e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C27088263BE096E0,
        GROUP_NAME,
        "count_rust_p_bw_best_worst_c27088263be096e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c27088263be096e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c27088263be096e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c27088263be096e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c27088263be096e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c27088263be096e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c27088263be096e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c27088263be096e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c27088263be096e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c27088263be096e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c27088263be096e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c27088263be096e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c27088263be096e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c27088263be096e0)]
    fn rust_c27088263be096e0(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c27088263be096e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c27088263be096e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C27088263BE096E0,
        GROUP_NAME,
        "count_rust_p_bw_best_worst_c27088263be096e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c27088263be096e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c27088263be096e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c27088263be096e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c27088263be096e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c27088263be096e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c27088263be096e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c27088263be096e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c27088263be096e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c27088263be096e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c27088263be096e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c27088263be096e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c27088263be096e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c27088263be096e0)]
    fn reference_c27088263be096e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c27088263be096e0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a1797edc60f989e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A1797EDC60F989E,
        GROUP_NAME,
        "count_python_p_sun_sunrise_sunset_7a1797edc60f989e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a1797edc60f989e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a1797edc60f989e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a1797edc60f989e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a1797edc60f989e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a1797edc60f989e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a1797edc60f989e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a1797edc60f989e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a1797edc60f989e)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a1797edc60f989e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a1797edc60f989e)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a1797edc60f989e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a1797edc60f989e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a1797edc60f989e)]
    fn native_7a1797edc60f989e(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a1797edc60f989e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a1797edc60f989e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A1797EDC60F989E,
        GROUP_NAME,
        "count_rust_p_sun_sunrise_sunset_7a1797edc60f989e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a1797edc60f989e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a1797edc60f989e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a1797edc60f989e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a1797edc60f989e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a1797edc60f989e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a1797edc60f989e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a1797edc60f989e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a1797edc60f989e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a1797edc60f989e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a1797edc60f989e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a1797edc60f989e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a1797edc60f989e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a1797edc60f989e)]
    fn rust_7a1797edc60f989e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a1797edc60f989e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a1797edc60f989e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A1797EDC60F989E,
        GROUP_NAME,
        "count_rust_p_sun_sunrise_sunset_7a1797edc60f989e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a1797edc60f989e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a1797edc60f989e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a1797edc60f989e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a1797edc60f989e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a1797edc60f989e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a1797edc60f989e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a1797edc60f989e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a1797edc60f989e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a1797edc60f989e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a1797edc60f989e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a1797edc60f989e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a1797edc60f989e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a1797edc60f989e)]
    fn reference_7a1797edc60f989e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a1797edc60f989e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1992645b30c09eca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1992645B30C09ECA,
        GROUP_NAME,
        "count_python_p_namever_p_name_1992645b30c09eca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1992645b30c09eca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1992645b30c09eca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1992645b30c09eca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1992645b30c09eca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1992645b30c09eca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1992645b30c09eca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1992645b30c09eca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1992645b30c09eca)]
    #[bench::space_run(args = (8usize), setup = setup_native_1992645b30c09eca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1992645b30c09eca)]
    #[bench::alternating(args = (10usize), setup = setup_native_1992645b30c09eca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1992645b30c09eca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1992645b30c09eca)]
    fn native_1992645b30c09eca(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1992645b30c09eca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1992645b30c09eca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1992645B30C09ECA,
        GROUP_NAME,
        "count_rust_p_namever_p_name_1992645b30c09eca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1992645b30c09eca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1992645b30c09eca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1992645b30c09eca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1992645b30c09eca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1992645b30c09eca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1992645b30c09eca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1992645b30c09eca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1992645b30c09eca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1992645b30c09eca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1992645b30c09eca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1992645b30c09eca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1992645b30c09eca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1992645b30c09eca)]
    fn rust_1992645b30c09eca(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1992645b30c09eca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1992645b30c09eca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1992645B30C09ECA,
        GROUP_NAME,
        "count_rust_p_namever_p_name_1992645b30c09eca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1992645b30c09eca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1992645b30c09eca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1992645b30c09eca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1992645b30c09eca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1992645b30c09eca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1992645b30c09eca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1992645b30c09eca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1992645b30c09eca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1992645b30c09eca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1992645b30c09eca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1992645b30c09eca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1992645b30c09eca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1992645b30c09eca)]
    fn reference_1992645b30c09eca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1992645b30c09eca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41cf672319298ef4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41CF672319298EF4,
        GROUP_NAME,
        "count_python_p_path_p_page_41cf672319298ef4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41cf672319298ef4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41cf672319298ef4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41cf672319298ef4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41cf672319298ef4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41cf672319298ef4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41cf672319298ef4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41cf672319298ef4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41cf672319298ef4)]
    #[bench::space_run(args = (8usize), setup = setup_native_41cf672319298ef4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41cf672319298ef4)]
    #[bench::alternating(args = (10usize), setup = setup_native_41cf672319298ef4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41cf672319298ef4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41cf672319298ef4)]
    fn native_41cf672319298ef4(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41cf672319298ef4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41cf672319298ef4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41CF672319298EF4,
        GROUP_NAME,
        "count_rust_p_path_p_page_41cf672319298ef4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41cf672319298ef4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41cf672319298ef4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41cf672319298ef4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41cf672319298ef4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41cf672319298ef4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41cf672319298ef4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41cf672319298ef4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41cf672319298ef4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41cf672319298ef4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41cf672319298ef4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41cf672319298ef4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41cf672319298ef4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41cf672319298ef4)]
    fn rust_41cf672319298ef4(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41cf672319298ef4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41cf672319298ef4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41CF672319298EF4,
        GROUP_NAME,
        "count_rust_p_path_p_page_41cf672319298ef4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41cf672319298ef4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41cf672319298ef4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41cf672319298ef4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41cf672319298ef4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41cf672319298ef4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41cf672319298ef4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41cf672319298ef4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41cf672319298ef4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41cf672319298ef4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41cf672319298ef4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41cf672319298ef4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41cf672319298ef4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41cf672319298ef4)]
    fn reference_41cf672319298ef4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41cf672319298ef4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4db680a34e7d0e7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4DB680A34E7D0E7B,
        GROUP_NAME,
        "count_python_pattern_4db680a34e7d0e7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4db680a34e7d0e7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4db680a34e7d0e7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4db680a34e7d0e7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4db680a34e7d0e7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4db680a34e7d0e7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4db680a34e7d0e7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4db680a34e7d0e7b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4db680a34e7d0e7b)]
    #[bench::space_run(args = (8usize), setup = setup_native_4db680a34e7d0e7b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4db680a34e7d0e7b)]
    #[bench::alternating(args = (10usize), setup = setup_native_4db680a34e7d0e7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4db680a34e7d0e7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4db680a34e7d0e7b)]
    fn native_4db680a34e7d0e7b(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4db680a34e7d0e7b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4db680a34e7d0e7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DB680A34E7D0E7B,
        GROUP_NAME,
        "count_rust_pattern_4db680a34e7d0e7b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4db680a34e7d0e7b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4db680a34e7d0e7b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4db680a34e7d0e7b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4db680a34e7d0e7b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4db680a34e7d0e7b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4db680a34e7d0e7b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4db680a34e7d0e7b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4db680a34e7d0e7b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4db680a34e7d0e7b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4db680a34e7d0e7b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4db680a34e7d0e7b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4db680a34e7d0e7b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4db680a34e7d0e7b)]
    fn rust_4db680a34e7d0e7b(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4db680a34e7d0e7b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4db680a34e7d0e7b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DB680A34E7D0E7B,
        GROUP_NAME,
        "count_rust_pattern_4db680a34e7d0e7b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4db680a34e7d0e7b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4db680a34e7d0e7b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4db680a34e7d0e7b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4db680a34e7d0e7b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4db680a34e7d0e7b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4db680a34e7d0e7b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4db680a34e7d0e7b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4db680a34e7d0e7b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4db680a34e7d0e7b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4db680a34e7d0e7b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4db680a34e7d0e7b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4db680a34e7d0e7b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4db680a34e7d0e7b)]
    fn reference_4db680a34e7d0e7b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4db680a34e7d0e7b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b6cb1c1dac24375(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B6CB1C1DAC24375,
        GROUP_NAME,
        "count_python_a_za_z_a_4b6cb1c1dac24375"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b6cb1c1dac24375)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b6cb1c1dac24375)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b6cb1c1dac24375)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b6cb1c1dac24375)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b6cb1c1dac24375)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b6cb1c1dac24375)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b6cb1c1dac24375)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b6cb1c1dac24375)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b6cb1c1dac24375)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b6cb1c1dac24375)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b6cb1c1dac24375)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b6cb1c1dac24375)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b6cb1c1dac24375)]
    fn native_4b6cb1c1dac24375(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b6cb1c1dac24375"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b6cb1c1dac24375(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B6CB1C1DAC24375,
        GROUP_NAME,
        "count_rust_a_za_z_a_4b6cb1c1dac24375"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b6cb1c1dac24375)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b6cb1c1dac24375)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b6cb1c1dac24375)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b6cb1c1dac24375)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b6cb1c1dac24375)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b6cb1c1dac24375)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b6cb1c1dac24375)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b6cb1c1dac24375)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b6cb1c1dac24375)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b6cb1c1dac24375)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b6cb1c1dac24375)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b6cb1c1dac24375)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b6cb1c1dac24375)]
    fn rust_4b6cb1c1dac24375(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b6cb1c1dac24375"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b6cb1c1dac24375(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B6CB1C1DAC24375,
        GROUP_NAME,
        "count_rust_a_za_z_a_4b6cb1c1dac24375"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b6cb1c1dac24375)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b6cb1c1dac24375)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b6cb1c1dac24375)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b6cb1c1dac24375)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b6cb1c1dac24375)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b6cb1c1dac24375)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b6cb1c1dac24375)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b6cb1c1dac24375)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b6cb1c1dac24375)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b6cb1c1dac24375)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b6cb1c1dac24375)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b6cb1c1dac24375)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b6cb1c1dac24375)]
    fn reference_4b6cb1c1dac24375(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b6cb1c1dac24375"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98c50d3ca8560e71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98C50D3CA8560E71,
        GROUP_NAME,
        "count_python_p_name_a_za_98c50d3ca8560e71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98c50d3ca8560e71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98c50d3ca8560e71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98c50d3ca8560e71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98c50d3ca8560e71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98c50d3ca8560e71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98c50d3ca8560e71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98c50d3ca8560e71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98c50d3ca8560e71)]
    #[bench::space_run(args = (8usize), setup = setup_native_98c50d3ca8560e71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98c50d3ca8560e71)]
    #[bench::alternating(args = (10usize), setup = setup_native_98c50d3ca8560e71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98c50d3ca8560e71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98c50d3ca8560e71)]
    fn native_98c50d3ca8560e71(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98c50d3ca8560e71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98c50d3ca8560e71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98C50D3CA8560E71,
        GROUP_NAME,
        "count_rust_p_name_a_za_98c50d3ca8560e71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98c50d3ca8560e71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98c50d3ca8560e71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98c50d3ca8560e71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98c50d3ca8560e71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98c50d3ca8560e71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98c50d3ca8560e71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98c50d3ca8560e71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98c50d3ca8560e71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98c50d3ca8560e71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98c50d3ca8560e71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98c50d3ca8560e71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98c50d3ca8560e71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98c50d3ca8560e71)]
    fn rust_98c50d3ca8560e71(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98c50d3ca8560e71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98c50d3ca8560e71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98C50D3CA8560E71,
        GROUP_NAME,
        "count_rust_p_name_a_za_98c50d3ca8560e71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98c50d3ca8560e71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98c50d3ca8560e71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98c50d3ca8560e71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98c50d3ca8560e71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98c50d3ca8560e71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98c50d3ca8560e71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98c50d3ca8560e71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98c50d3ca8560e71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98c50d3ca8560e71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98c50d3ca8560e71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98c50d3ca8560e71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98c50d3ca8560e71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98c50d3ca8560e71)]
    fn reference_98c50d3ca8560e71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98c50d3ca8560e71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_66ea5ad3eb1320f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66EA5AD3EB1320F4,
        GROUP_NAME,
        "count_python_p_name_a_za_66ea5ad3eb1320f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66ea5ad3eb1320f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66ea5ad3eb1320f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66ea5ad3eb1320f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66ea5ad3eb1320f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66ea5ad3eb1320f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66ea5ad3eb1320f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66ea5ad3eb1320f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66ea5ad3eb1320f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_66ea5ad3eb1320f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66ea5ad3eb1320f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_66ea5ad3eb1320f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66ea5ad3eb1320f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66ea5ad3eb1320f4)]
    fn native_66ea5ad3eb1320f4(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66ea5ad3eb1320f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66ea5ad3eb1320f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66EA5AD3EB1320F4,
        GROUP_NAME,
        "count_rust_p_name_a_za_66ea5ad3eb1320f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66ea5ad3eb1320f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66ea5ad3eb1320f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66ea5ad3eb1320f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66ea5ad3eb1320f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66ea5ad3eb1320f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66ea5ad3eb1320f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66ea5ad3eb1320f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66ea5ad3eb1320f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66ea5ad3eb1320f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66ea5ad3eb1320f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66ea5ad3eb1320f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66ea5ad3eb1320f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66ea5ad3eb1320f4)]
    fn rust_66ea5ad3eb1320f4(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66ea5ad3eb1320f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66ea5ad3eb1320f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66EA5AD3EB1320F4,
        GROUP_NAME,
        "count_rust_p_name_a_za_66ea5ad3eb1320f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66ea5ad3eb1320f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66ea5ad3eb1320f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66ea5ad3eb1320f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66ea5ad3eb1320f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66ea5ad3eb1320f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66ea5ad3eb1320f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66ea5ad3eb1320f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66ea5ad3eb1320f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66ea5ad3eb1320f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66ea5ad3eb1320f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66ea5ad3eb1320f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66ea5ad3eb1320f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66ea5ad3eb1320f4)]
    fn reference_66ea5ad3eb1320f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66ea5ad3eb1320f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fbd659dccf7f975(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FBD659DCCF7F975,
        GROUP_NAME,
        "count_python_p_loopexpr_a_za_8fbd659dccf7f975"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8fbd659dccf7f975)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fbd659dccf7f975)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fbd659dccf7f975)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fbd659dccf7f975)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fbd659dccf7f975)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fbd659dccf7f975)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fbd659dccf7f975)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fbd659dccf7f975)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fbd659dccf7f975)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fbd659dccf7f975)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fbd659dccf7f975)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fbd659dccf7f975)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fbd659dccf7f975)]
    fn native_8fbd659dccf7f975(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fbd659dccf7f975"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fbd659dccf7f975(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FBD659DCCF7F975,
        GROUP_NAME,
        "count_rust_p_loopexpr_a_za_8fbd659dccf7f975"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8fbd659dccf7f975)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fbd659dccf7f975)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fbd659dccf7f975)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fbd659dccf7f975)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fbd659dccf7f975)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fbd659dccf7f975)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fbd659dccf7f975)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fbd659dccf7f975)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fbd659dccf7f975)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fbd659dccf7f975)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fbd659dccf7f975)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fbd659dccf7f975)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fbd659dccf7f975)]
    fn rust_8fbd659dccf7f975(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fbd659dccf7f975"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fbd659dccf7f975(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FBD659DCCF7F975,
        GROUP_NAME,
        "count_rust_p_loopexpr_a_za_8fbd659dccf7f975"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fbd659dccf7f975)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fbd659dccf7f975)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fbd659dccf7f975)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fbd659dccf7f975)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fbd659dccf7f975)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fbd659dccf7f975)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fbd659dccf7f975)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fbd659dccf7f975)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fbd659dccf7f975)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fbd659dccf7f975)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fbd659dccf7f975)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fbd659dccf7f975)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fbd659dccf7f975)]
    fn reference_8fbd659dccf7f975(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fbd659dccf7f975"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6480425c7cf4428d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6480425C7CF4428D,
        GROUP_NAME,
        "count_python_d_debug_info_warning_6480425c7cf4428d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6480425c7cf4428d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6480425c7cf4428d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6480425c7cf4428d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6480425c7cf4428d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6480425c7cf4428d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6480425c7cf4428d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6480425c7cf4428d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6480425c7cf4428d)]
    #[bench::space_run(args = (8usize), setup = setup_native_6480425c7cf4428d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6480425c7cf4428d)]
    #[bench::alternating(args = (10usize), setup = setup_native_6480425c7cf4428d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6480425c7cf4428d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6480425c7cf4428d)]
    fn native_6480425c7cf4428d(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6480425c7cf4428d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6480425c7cf4428d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6480425C7CF4428D,
        GROUP_NAME,
        "count_rust_d_debug_info_warning_6480425c7cf4428d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6480425c7cf4428d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6480425c7cf4428d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6480425c7cf4428d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6480425c7cf4428d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6480425c7cf4428d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6480425c7cf4428d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6480425c7cf4428d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6480425c7cf4428d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6480425c7cf4428d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6480425c7cf4428d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6480425c7cf4428d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6480425c7cf4428d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6480425c7cf4428d)]
    fn rust_6480425c7cf4428d(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6480425c7cf4428d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6480425c7cf4428d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6480425C7CF4428D,
        GROUP_NAME,
        "count_rust_d_debug_info_warning_6480425c7cf4428d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6480425c7cf4428d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6480425c7cf4428d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6480425c7cf4428d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6480425c7cf4428d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6480425c7cf4428d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6480425c7cf4428d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6480425c7cf4428d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6480425c7cf4428d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6480425c7cf4428d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6480425c7cf4428d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6480425c7cf4428d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6480425c7cf4428d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6480425c7cf4428d)]
    fn reference_6480425c7cf4428d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6480425c7cf4428d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b230399ab9ecd45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B230399AB9ECD45,
        GROUP_NAME,
        "count_python_p_n_d_d_8b230399ab9ecd45"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b230399ab9ecd45)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b230399ab9ecd45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b230399ab9ecd45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b230399ab9ecd45)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b230399ab9ecd45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b230399ab9ecd45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b230399ab9ecd45)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b230399ab9ecd45)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b230399ab9ecd45)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b230399ab9ecd45)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b230399ab9ecd45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b230399ab9ecd45)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b230399ab9ecd45)]
    fn native_8b230399ab9ecd45(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b230399ab9ecd45"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b230399ab9ecd45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B230399AB9ECD45,
        GROUP_NAME,
        "count_rust_p_n_d_d_8b230399ab9ecd45"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b230399ab9ecd45)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b230399ab9ecd45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b230399ab9ecd45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b230399ab9ecd45)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b230399ab9ecd45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b230399ab9ecd45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b230399ab9ecd45)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b230399ab9ecd45)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b230399ab9ecd45)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b230399ab9ecd45)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b230399ab9ecd45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b230399ab9ecd45)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b230399ab9ecd45)]
    fn rust_8b230399ab9ecd45(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b230399ab9ecd45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b230399ab9ecd45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B230399AB9ECD45,
        GROUP_NAME,
        "count_rust_p_n_d_d_8b230399ab9ecd45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b230399ab9ecd45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b230399ab9ecd45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b230399ab9ecd45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b230399ab9ecd45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b230399ab9ecd45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b230399ab9ecd45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b230399ab9ecd45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b230399ab9ecd45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b230399ab9ecd45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b230399ab9ecd45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b230399ab9ecd45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b230399ab9ecd45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b230399ab9ecd45)]
    fn reference_8b230399ab9ecd45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b230399ab9ecd45"
        );
        std::hint::black_box(result)
    }
    fn setup_native_043d3a3841b42199(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_043D3A3841B42199,
        GROUP_NAME,
        "count_python_0_9_0_9_043d3a3841b42199"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_043d3a3841b42199)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_043d3a3841b42199)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_043d3a3841b42199)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_043d3a3841b42199)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_043d3a3841b42199)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_043d3a3841b42199)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_043d3a3841b42199)]
    #[bench::zero_run(args = (7usize), setup = setup_native_043d3a3841b42199)]
    #[bench::space_run(args = (8usize), setup = setup_native_043d3a3841b42199)]
    #[bench::newline_run(args = (9usize), setup = setup_native_043d3a3841b42199)]
    #[bench::alternating(args = (10usize), setup = setup_native_043d3a3841b42199)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_043d3a3841b42199)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_043d3a3841b42199)]
    fn native_043d3a3841b42199(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_043d3a3841b42199"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_043d3a3841b42199(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_043D3A3841B42199,
        GROUP_NAME,
        "count_rust_0_9_0_9_043d3a3841b42199"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_043d3a3841b42199)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_043d3a3841b42199)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_043d3a3841b42199)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_043d3a3841b42199)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_043d3a3841b42199)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_043d3a3841b42199)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_043d3a3841b42199)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_043d3a3841b42199)]
    #[bench::space_run(args = (8usize), setup = setup_rust_043d3a3841b42199)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_043d3a3841b42199)]
    #[bench::alternating(args = (10usize), setup = setup_rust_043d3a3841b42199)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_043d3a3841b42199)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_043d3a3841b42199)]
    fn rust_043d3a3841b42199(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_043d3a3841b42199"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_043d3a3841b42199(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_043D3A3841B42199,
        GROUP_NAME,
        "count_rust_0_9_0_9_043d3a3841b42199"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_043d3a3841b42199)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_043d3a3841b42199)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_043d3a3841b42199)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_043d3a3841b42199)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_043d3a3841b42199)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_043d3a3841b42199)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_043d3a3841b42199)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_043d3a3841b42199)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_043d3a3841b42199)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_043d3a3841b42199)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_043d3a3841b42199)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_043d3a3841b42199)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_043d3a3841b42199)]
    fn reference_043d3a3841b42199(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_043d3a3841b42199"
        );
        std::hint::black_box(result)
    }
    fn setup_native_caa3cc0dad19f0f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CAA3CC0DAD19F0F5,
        GROUP_NAME,
        "count_python_ps_n_caa3cc0dad19f0f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_caa3cc0dad19f0f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_caa3cc0dad19f0f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_caa3cc0dad19f0f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_caa3cc0dad19f0f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_caa3cc0dad19f0f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_caa3cc0dad19f0f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_caa3cc0dad19f0f5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_caa3cc0dad19f0f5)]
    #[bench::space_run(args = (8usize), setup = setup_native_caa3cc0dad19f0f5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_caa3cc0dad19f0f5)]
    #[bench::alternating(args = (10usize), setup = setup_native_caa3cc0dad19f0f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_caa3cc0dad19f0f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_caa3cc0dad19f0f5)]
    fn native_caa3cc0dad19f0f5(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_caa3cc0dad19f0f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_caa3cc0dad19f0f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CAA3CC0DAD19F0F5, GROUP_NAME, "count_rust_ps_n_caa3cc0dad19f0f5")]
    #[bench::empty(args = (0usize), setup = setup_rust_caa3cc0dad19f0f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_caa3cc0dad19f0f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_caa3cc0dad19f0f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_caa3cc0dad19f0f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_caa3cc0dad19f0f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_caa3cc0dad19f0f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_caa3cc0dad19f0f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_caa3cc0dad19f0f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_caa3cc0dad19f0f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_caa3cc0dad19f0f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_caa3cc0dad19f0f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_caa3cc0dad19f0f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_caa3cc0dad19f0f5)]
    fn rust_caa3cc0dad19f0f5(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_caa3cc0dad19f0f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_caa3cc0dad19f0f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CAA3CC0DAD19F0F5,
        GROUP_NAME,
        "count_rust_ps_n_caa3cc0dad19f0f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_caa3cc0dad19f0f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_caa3cc0dad19f0f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_caa3cc0dad19f0f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_caa3cc0dad19f0f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_caa3cc0dad19f0f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_caa3cc0dad19f0f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_caa3cc0dad19f0f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_caa3cc0dad19f0f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_caa3cc0dad19f0f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_caa3cc0dad19f0f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_caa3cc0dad19f0f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_caa3cc0dad19f0f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_caa3cc0dad19f0f5)]
    fn reference_caa3cc0dad19f0f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_caa3cc0dad19f0f5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa2dd410d0d1ec86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA2DD410D0D1EC86,
        GROUP_NAME,
        "count_python_p_name_s_a_aa2dd410d0d1ec86"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa2dd410d0d1ec86)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa2dd410d0d1ec86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa2dd410d0d1ec86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa2dd410d0d1ec86)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa2dd410d0d1ec86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa2dd410d0d1ec86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa2dd410d0d1ec86)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa2dd410d0d1ec86)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa2dd410d0d1ec86)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa2dd410d0d1ec86)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa2dd410d0d1ec86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa2dd410d0d1ec86)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa2dd410d0d1ec86)]
    fn native_aa2dd410d0d1ec86(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa2dd410d0d1ec86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa2dd410d0d1ec86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA2DD410D0D1EC86,
        GROUP_NAME,
        "count_rust_p_name_s_a_aa2dd410d0d1ec86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa2dd410d0d1ec86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa2dd410d0d1ec86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa2dd410d0d1ec86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa2dd410d0d1ec86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa2dd410d0d1ec86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa2dd410d0d1ec86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa2dd410d0d1ec86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa2dd410d0d1ec86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa2dd410d0d1ec86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa2dd410d0d1ec86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa2dd410d0d1ec86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa2dd410d0d1ec86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa2dd410d0d1ec86)]
    fn rust_aa2dd410d0d1ec86(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa2dd410d0d1ec86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa2dd410d0d1ec86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA2DD410D0D1EC86,
        GROUP_NAME,
        "count_rust_p_name_s_a_aa2dd410d0d1ec86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa2dd410d0d1ec86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa2dd410d0d1ec86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa2dd410d0d1ec86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa2dd410d0d1ec86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa2dd410d0d1ec86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa2dd410d0d1ec86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa2dd410d0d1ec86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa2dd410d0d1ec86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa2dd410d0d1ec86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa2dd410d0d1ec86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa2dd410d0d1ec86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa2dd410d0d1ec86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa2dd410d0d1ec86)]
    fn reference_aa2dd410d0d1ec86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa2dd410d0d1ec86"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9535833f7e193d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9535833F7E193D5,
        GROUP_NAME,
        "count_python_p_bucket_projects_buckets_d9535833f7e193d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9535833f7e193d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9535833f7e193d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9535833f7e193d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9535833f7e193d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9535833f7e193d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9535833f7e193d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9535833f7e193d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9535833f7e193d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9535833f7e193d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9535833f7e193d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9535833f7e193d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9535833f7e193d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9535833f7e193d5)]
    fn native_d9535833f7e193d5(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9535833f7e193d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9535833f7e193d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9535833F7E193D5,
        GROUP_NAME,
        "count_rust_p_bucket_projects_buckets_d9535833f7e193d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9535833f7e193d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9535833f7e193d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9535833f7e193d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9535833f7e193d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9535833f7e193d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9535833f7e193d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9535833f7e193d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9535833f7e193d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9535833f7e193d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9535833f7e193d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9535833f7e193d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9535833f7e193d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9535833f7e193d5)]
    fn rust_d9535833f7e193d5(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9535833f7e193d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9535833f7e193d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9535833F7E193D5,
        GROUP_NAME,
        "count_rust_p_bucket_projects_buckets_d9535833f7e193d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9535833f7e193d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9535833f7e193d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9535833f7e193d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9535833f7e193d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9535833f7e193d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9535833f7e193d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9535833f7e193d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9535833f7e193d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9535833f7e193d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9535833f7e193d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9535833f7e193d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9535833f7e193d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9535833f7e193d5)]
    fn reference_d9535833f7e193d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9535833f7e193d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3c0c54258119f06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3C0C54258119F06,
        GROUP_NAME,
        "count_python_p_bucket_projects_buckets_e3c0c54258119f06"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3c0c54258119f06)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3c0c54258119f06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3c0c54258119f06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3c0c54258119f06)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3c0c54258119f06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3c0c54258119f06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3c0c54258119f06)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3c0c54258119f06)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3c0c54258119f06)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3c0c54258119f06)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3c0c54258119f06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3c0c54258119f06)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3c0c54258119f06)]
    fn native_e3c0c54258119f06(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3c0c54258119f06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3c0c54258119f06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3C0C54258119F06,
        GROUP_NAME,
        "count_rust_p_bucket_projects_buckets_e3c0c54258119f06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3c0c54258119f06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3c0c54258119f06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3c0c54258119f06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3c0c54258119f06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3c0c54258119f06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3c0c54258119f06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3c0c54258119f06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3c0c54258119f06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3c0c54258119f06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3c0c54258119f06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3c0c54258119f06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3c0c54258119f06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3c0c54258119f06)]
    fn rust_e3c0c54258119f06(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3c0c54258119f06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3c0c54258119f06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3C0C54258119F06,
        GROUP_NAME,
        "count_rust_p_bucket_projects_buckets_e3c0c54258119f06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3c0c54258119f06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3c0c54258119f06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3c0c54258119f06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3c0c54258119f06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3c0c54258119f06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3c0c54258119f06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3c0c54258119f06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3c0c54258119f06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3c0c54258119f06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3c0c54258119f06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3c0c54258119f06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3c0c54258119f06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3c0c54258119f06)]
    fn reference_e3c0c54258119f06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3c0c54258119f06"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc9db7badf5795e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC9DB7BADF5795E8,
        GROUP_NAME,
        "count_python_p_bucket_projects_buckets_fc9db7badf5795e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc9db7badf5795e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc9db7badf5795e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc9db7badf5795e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc9db7badf5795e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc9db7badf5795e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc9db7badf5795e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc9db7badf5795e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc9db7badf5795e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc9db7badf5795e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc9db7badf5795e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc9db7badf5795e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc9db7badf5795e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc9db7badf5795e8)]
    fn native_fc9db7badf5795e8(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc9db7badf5795e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc9db7badf5795e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC9DB7BADF5795E8,
        GROUP_NAME,
        "count_rust_p_bucket_projects_buckets_fc9db7badf5795e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc9db7badf5795e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc9db7badf5795e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc9db7badf5795e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc9db7badf5795e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc9db7badf5795e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc9db7badf5795e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc9db7badf5795e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc9db7badf5795e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc9db7badf5795e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc9db7badf5795e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc9db7badf5795e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc9db7badf5795e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc9db7badf5795e8)]
    fn rust_fc9db7badf5795e8(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc9db7badf5795e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc9db7badf5795e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC9DB7BADF5795E8,
        GROUP_NAME,
        "count_rust_p_bucket_projects_buckets_fc9db7badf5795e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc9db7badf5795e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc9db7badf5795e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc9db7badf5795e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc9db7badf5795e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc9db7badf5795e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc9db7badf5795e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc9db7badf5795e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc9db7badf5795e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc9db7badf5795e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc9db7badf5795e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc9db7badf5795e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc9db7badf5795e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc9db7badf5795e8)]
    fn reference_fc9db7badf5795e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc9db7badf5795e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_acc5ca7929e00557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ACC5CA7929E00557,
        GROUP_NAME,
        "count_python_pattern_acc5ca7929e00557"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_acc5ca7929e00557)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_acc5ca7929e00557)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_acc5ca7929e00557)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_acc5ca7929e00557)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_acc5ca7929e00557)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_acc5ca7929e00557)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_acc5ca7929e00557)]
    #[bench::zero_run(args = (7usize), setup = setup_native_acc5ca7929e00557)]
    #[bench::space_run(args = (8usize), setup = setup_native_acc5ca7929e00557)]
    #[bench::newline_run(args = (9usize), setup = setup_native_acc5ca7929e00557)]
    #[bench::alternating(args = (10usize), setup = setup_native_acc5ca7929e00557)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_acc5ca7929e00557)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_acc5ca7929e00557)]
    fn native_acc5ca7929e00557(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_acc5ca7929e00557"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acc5ca7929e00557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACC5CA7929E00557,
        GROUP_NAME,
        "count_rust_pattern_acc5ca7929e00557"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_acc5ca7929e00557)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acc5ca7929e00557)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acc5ca7929e00557)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acc5ca7929e00557)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acc5ca7929e00557)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acc5ca7929e00557)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acc5ca7929e00557)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acc5ca7929e00557)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acc5ca7929e00557)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acc5ca7929e00557)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acc5ca7929e00557)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acc5ca7929e00557)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acc5ca7929e00557)]
    fn rust_acc5ca7929e00557(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acc5ca7929e00557"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acc5ca7929e00557(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACC5CA7929E00557,
        GROUP_NAME,
        "count_rust_pattern_acc5ca7929e00557"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acc5ca7929e00557)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acc5ca7929e00557)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acc5ca7929e00557)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acc5ca7929e00557)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acc5ca7929e00557)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acc5ca7929e00557)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acc5ca7929e00557)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acc5ca7929e00557)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acc5ca7929e00557)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acc5ca7929e00557)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acc5ca7929e00557)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acc5ca7929e00557)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acc5ca7929e00557)]
    fn reference_acc5ca7929e00557(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acc5ca7929e00557"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9358b36e6c96c74b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9358B36E6C96C74B,
        GROUP_NAME,
        "count_python_s_sh_s_w_9358b36e6c96c74b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9358b36e6c96c74b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9358b36e6c96c74b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9358b36e6c96c74b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9358b36e6c96c74b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9358b36e6c96c74b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9358b36e6c96c74b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9358b36e6c96c74b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9358b36e6c96c74b)]
    #[bench::space_run(args = (8usize), setup = setup_native_9358b36e6c96c74b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9358b36e6c96c74b)]
    #[bench::alternating(args = (10usize), setup = setup_native_9358b36e6c96c74b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9358b36e6c96c74b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9358b36e6c96c74b)]
    fn native_9358b36e6c96c74b(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9358b36e6c96c74b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9358b36e6c96c74b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9358B36E6C96C74B,
        GROUP_NAME,
        "count_rust_s_sh_s_w_9358b36e6c96c74b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9358b36e6c96c74b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9358b36e6c96c74b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9358b36e6c96c74b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9358b36e6c96c74b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9358b36e6c96c74b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9358b36e6c96c74b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9358b36e6c96c74b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9358b36e6c96c74b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9358b36e6c96c74b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9358b36e6c96c74b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9358b36e6c96c74b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9358b36e6c96c74b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9358b36e6c96c74b)]
    fn rust_9358b36e6c96c74b(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9358b36e6c96c74b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9358b36e6c96c74b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9358B36E6C96C74B,
        GROUP_NAME,
        "count_rust_s_sh_s_w_9358b36e6c96c74b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9358b36e6c96c74b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9358b36e6c96c74b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9358b36e6c96c74b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9358b36e6c96c74b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9358b36e6c96c74b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9358b36e6c96c74b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9358b36e6c96c74b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9358b36e6c96c74b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9358b36e6c96c74b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9358b36e6c96c74b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9358b36e6c96c74b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9358b36e6c96c74b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9358b36e6c96c74b)]
    fn reference_9358b36e6c96c74b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9358b36e6c96c74b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ccf144fc502adeaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_CCF144FC502ADEAA, GROUP_NAME, "count_python_s_ccf144fc502adeaa")]
    #[bench::empty(args = (0usize), setup = setup_native_ccf144fc502adeaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ccf144fc502adeaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ccf144fc502adeaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ccf144fc502adeaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ccf144fc502adeaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ccf144fc502adeaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ccf144fc502adeaa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ccf144fc502adeaa)]
    #[bench::space_run(args = (8usize), setup = setup_native_ccf144fc502adeaa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ccf144fc502adeaa)]
    #[bench::alternating(args = (10usize), setup = setup_native_ccf144fc502adeaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ccf144fc502adeaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ccf144fc502adeaa)]
    fn native_ccf144fc502adeaa(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ccf144fc502adeaa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ccf144fc502adeaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CCF144FC502ADEAA, GROUP_NAME, "count_rust_s_ccf144fc502adeaa")]
    #[bench::empty(args = (0usize), setup = setup_rust_ccf144fc502adeaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ccf144fc502adeaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ccf144fc502adeaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ccf144fc502adeaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ccf144fc502adeaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ccf144fc502adeaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ccf144fc502adeaa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ccf144fc502adeaa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ccf144fc502adeaa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ccf144fc502adeaa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ccf144fc502adeaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ccf144fc502adeaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ccf144fc502adeaa)]
    fn rust_ccf144fc502adeaa(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ccf144fc502adeaa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccf144fc502adeaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCF144FC502ADEAA,
        GROUP_NAME,
        "count_rust_s_ccf144fc502adeaa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccf144fc502adeaa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccf144fc502adeaa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccf144fc502adeaa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccf144fc502adeaa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccf144fc502adeaa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccf144fc502adeaa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccf144fc502adeaa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccf144fc502adeaa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccf144fc502adeaa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccf144fc502adeaa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccf144fc502adeaa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccf144fc502adeaa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccf144fc502adeaa)]
    fn reference_ccf144fc502adeaa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccf144fc502adeaa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c9f7864d10be0a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C9F7864D10BE0A7,
        GROUP_NAME,
        "count_python_sx_abema_anime_applies_0c9f7864d10be0a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c9f7864d10be0a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c9f7864d10be0a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c9f7864d10be0a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c9f7864d10be0a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c9f7864d10be0a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c9f7864d10be0a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c9f7864d10be0a7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c9f7864d10be0a7)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c9f7864d10be0a7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c9f7864d10be0a7)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c9f7864d10be0a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c9f7864d10be0a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c9f7864d10be0a7)]
    fn native_0c9f7864d10be0a7(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c9f7864d10be0a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c9f7864d10be0a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C9F7864D10BE0A7,
        GROUP_NAME,
        "count_rust_sx_abema_anime_applies_0c9f7864d10be0a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c9f7864d10be0a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c9f7864d10be0a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c9f7864d10be0a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c9f7864d10be0a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c9f7864d10be0a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c9f7864d10be0a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c9f7864d10be0a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c9f7864d10be0a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c9f7864d10be0a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c9f7864d10be0a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c9f7864d10be0a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c9f7864d10be0a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c9f7864d10be0a7)]
    fn rust_0c9f7864d10be0a7(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c9f7864d10be0a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c9f7864d10be0a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C9F7864D10BE0A7,
        GROUP_NAME,
        "count_rust_sx_abema_anime_applies_0c9f7864d10be0a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c9f7864d10be0a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c9f7864d10be0a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c9f7864d10be0a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c9f7864d10be0a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c9f7864d10be0a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c9f7864d10be0a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c9f7864d10be0a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c9f7864d10be0a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c9f7864d10be0a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c9f7864d10be0a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c9f7864d10be0a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c9f7864d10be0a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c9f7864d10be0a7)]
    fn reference_0c9f7864d10be0a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c9f7864d10be0a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a916edec9a8dc50e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A916EDEC9A8DC50E,
        GROUP_NAME,
        "count_python_w_s_s_w_a916edec9a8dc50e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a916edec9a8dc50e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a916edec9a8dc50e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a916edec9a8dc50e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a916edec9a8dc50e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a916edec9a8dc50e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a916edec9a8dc50e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a916edec9a8dc50e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a916edec9a8dc50e)]
    #[bench::space_run(args = (8usize), setup = setup_native_a916edec9a8dc50e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a916edec9a8dc50e)]
    #[bench::alternating(args = (10usize), setup = setup_native_a916edec9a8dc50e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a916edec9a8dc50e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a916edec9a8dc50e)]
    fn native_a916edec9a8dc50e(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a916edec9a8dc50e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a916edec9a8dc50e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A916EDEC9A8DC50E,
        GROUP_NAME,
        "count_rust_w_s_s_w_a916edec9a8dc50e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a916edec9a8dc50e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a916edec9a8dc50e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a916edec9a8dc50e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a916edec9a8dc50e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a916edec9a8dc50e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a916edec9a8dc50e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a916edec9a8dc50e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a916edec9a8dc50e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a916edec9a8dc50e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a916edec9a8dc50e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a916edec9a8dc50e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a916edec9a8dc50e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a916edec9a8dc50e)]
    fn rust_a916edec9a8dc50e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a916edec9a8dc50e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a916edec9a8dc50e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A916EDEC9A8DC50E,
        GROUP_NAME,
        "count_rust_w_s_s_w_a916edec9a8dc50e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a916edec9a8dc50e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a916edec9a8dc50e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a916edec9a8dc50e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a916edec9a8dc50e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a916edec9a8dc50e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a916edec9a8dc50e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a916edec9a8dc50e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a916edec9a8dc50e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a916edec9a8dc50e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a916edec9a8dc50e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a916edec9a8dc50e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a916edec9a8dc50e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a916edec9a8dc50e)]
    fn reference_a916edec9a8dc50e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a916edec9a8dc50e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_66e7e4ecdf739b8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66E7E4ECDF739B8D,
        GROUP_NAME,
        "count_python_d_d_d_a_66e7e4ecdf739b8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66e7e4ecdf739b8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66e7e4ecdf739b8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66e7e4ecdf739b8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66e7e4ecdf739b8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66e7e4ecdf739b8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66e7e4ecdf739b8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66e7e4ecdf739b8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66e7e4ecdf739b8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_66e7e4ecdf739b8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66e7e4ecdf739b8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_66e7e4ecdf739b8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66e7e4ecdf739b8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66e7e4ecdf739b8d)]
    fn native_66e7e4ecdf739b8d(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66e7e4ecdf739b8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66e7e4ecdf739b8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66E7E4ECDF739B8D,
        GROUP_NAME,
        "count_rust_d_d_d_a_66e7e4ecdf739b8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66e7e4ecdf739b8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66e7e4ecdf739b8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66e7e4ecdf739b8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66e7e4ecdf739b8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66e7e4ecdf739b8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66e7e4ecdf739b8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66e7e4ecdf739b8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66e7e4ecdf739b8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66e7e4ecdf739b8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66e7e4ecdf739b8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66e7e4ecdf739b8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66e7e4ecdf739b8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66e7e4ecdf739b8d)]
    fn rust_66e7e4ecdf739b8d(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66e7e4ecdf739b8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66e7e4ecdf739b8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66E7E4ECDF739B8D,
        GROUP_NAME,
        "count_rust_d_d_d_a_66e7e4ecdf739b8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66e7e4ecdf739b8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66e7e4ecdf739b8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66e7e4ecdf739b8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66e7e4ecdf739b8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66e7e4ecdf739b8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66e7e4ecdf739b8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66e7e4ecdf739b8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66e7e4ecdf739b8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66e7e4ecdf739b8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66e7e4ecdf739b8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66e7e4ecdf739b8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66e7e4ecdf739b8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66e7e4ecdf739b8d)]
    fn reference_66e7e4ecdf739b8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66e7e4ecdf739b8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e115b59dbaafc160(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E115B59DBAAFC160,
        GROUP_NAME,
        "count_python_d_d_d_ab_e115b59dbaafc160"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e115b59dbaafc160)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e115b59dbaafc160)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e115b59dbaafc160)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e115b59dbaafc160)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e115b59dbaafc160)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e115b59dbaafc160)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e115b59dbaafc160)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e115b59dbaafc160)]
    #[bench::space_run(args = (8usize), setup = setup_native_e115b59dbaafc160)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e115b59dbaafc160)]
    #[bench::alternating(args = (10usize), setup = setup_native_e115b59dbaafc160)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e115b59dbaafc160)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e115b59dbaafc160)]
    fn native_e115b59dbaafc160(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e115b59dbaafc160"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e115b59dbaafc160(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E115B59DBAAFC160,
        GROUP_NAME,
        "count_rust_d_d_d_ab_e115b59dbaafc160"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e115b59dbaafc160)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e115b59dbaafc160)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e115b59dbaafc160)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e115b59dbaafc160)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e115b59dbaafc160)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e115b59dbaafc160)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e115b59dbaafc160)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e115b59dbaafc160)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e115b59dbaafc160)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e115b59dbaafc160)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e115b59dbaafc160)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e115b59dbaafc160)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e115b59dbaafc160)]
    fn rust_e115b59dbaafc160(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e115b59dbaafc160"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e115b59dbaafc160(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E115B59DBAAFC160,
        GROUP_NAME,
        "count_rust_d_d_d_ab_e115b59dbaafc160"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e115b59dbaafc160)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e115b59dbaafc160)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e115b59dbaafc160)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e115b59dbaafc160)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e115b59dbaafc160)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e115b59dbaafc160)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e115b59dbaafc160)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e115b59dbaafc160)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e115b59dbaafc160)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e115b59dbaafc160)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e115b59dbaafc160)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e115b59dbaafc160)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e115b59dbaafc160)]
    fn reference_e115b59dbaafc160(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e115b59dbaafc160"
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
                criterion::BenchmarkId::new(NATIVE_F468CCAF24B863C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f468ccaf24b863c4(regime);
                    bencher.iter(|| native_f468ccaf24b863c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F468CCAF24B863C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f468ccaf24b863c4(regime);
                    bencher.iter(|| rust_f468ccaf24b863c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F468CCAF24B863C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f468ccaf24b863c4(regime);
                    bencher.iter(|| reference_f468ccaf24b863c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EAF0B1851A8CBB91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eaf0b1851a8cbb91(regime);
                    bencher.iter(|| native_eaf0b1851a8cbb91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EAF0B1851A8CBB91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eaf0b1851a8cbb91(regime);
                    bencher.iter(|| rust_eaf0b1851a8cbb91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAF0B1851A8CBB91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eaf0b1851a8cbb91(regime);
                    bencher.iter(|| reference_eaf0b1851a8cbb91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC4CAD64BBFF8252.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc4cad64bbff8252(regime);
                    bencher.iter(|| native_cc4cad64bbff8252(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC4CAD64BBFF8252.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc4cad64bbff8252(regime);
                    bencher.iter(|| rust_cc4cad64bbff8252(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC4CAD64BBFF8252.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc4cad64bbff8252(regime);
                    bencher.iter(|| reference_cc4cad64bbff8252(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A39AC5B816B6A4F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a39ac5b816b6a4f0(regime);
                    bencher.iter(|| native_a39ac5b816b6a4f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A39AC5B816B6A4F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a39ac5b816b6a4f0(regime);
                    bencher.iter(|| rust_a39ac5b816b6a4f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A39AC5B816B6A4F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a39ac5b816b6a4f0(regime);
                    bencher.iter(|| reference_a39ac5b816b6a4f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A1E18F3CA72E410.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a1e18f3ca72e410(regime);
                    bencher.iter(|| native_5a1e18f3ca72e410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A1E18F3CA72E410.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a1e18f3ca72e410(regime);
                    bencher.iter(|| rust_5a1e18f3ca72e410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A1E18F3CA72E410.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a1e18f3ca72e410(regime);
                    bencher.iter(|| reference_5a1e18f3ca72e410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89C5C2D6F8A58BB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89c5c2d6f8a58bb2(regime);
                    bencher.iter(|| native_89c5c2d6f8a58bb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89C5C2D6F8A58BB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89c5c2d6f8a58bb2(regime);
                    bencher.iter(|| rust_89c5c2d6f8a58bb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89C5C2D6F8A58BB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89c5c2d6f8a58bb2(regime);
                    bencher.iter(|| reference_89c5c2d6f8a58bb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB3368774BC53B4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb3368774bc53b4f(regime);
                    bencher.iter(|| native_eb3368774bc53b4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB3368774BC53B4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb3368774bc53b4f(regime);
                    bencher.iter(|| rust_eb3368774bc53b4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB3368774BC53B4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb3368774bc53b4f(regime);
                    bencher.iter(|| reference_eb3368774bc53b4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DBFA0C1BB743475.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3dbfa0c1bb743475(regime);
                    bencher.iter(|| native_3dbfa0c1bb743475(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DBFA0C1BB743475.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3dbfa0c1bb743475(regime);
                    bencher.iter(|| rust_3dbfa0c1bb743475(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DBFA0C1BB743475.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3dbfa0c1bb743475(regime);
                    bencher.iter(|| reference_3dbfa0c1bb743475(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C27088263BE096E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c27088263be096e0(regime);
                    bencher.iter(|| native_c27088263be096e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C27088263BE096E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c27088263be096e0(regime);
                    bencher.iter(|| rust_c27088263be096e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C27088263BE096E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c27088263be096e0(regime);
                    bencher.iter(|| reference_c27088263be096e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A1797EDC60F989E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a1797edc60f989e(regime);
                    bencher.iter(|| native_7a1797edc60f989e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A1797EDC60F989E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a1797edc60f989e(regime);
                    bencher.iter(|| rust_7a1797edc60f989e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A1797EDC60F989E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a1797edc60f989e(regime);
                    bencher.iter(|| reference_7a1797edc60f989e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1992645B30C09ECA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1992645b30c09eca(regime);
                    bencher.iter(|| native_1992645b30c09eca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1992645B30C09ECA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1992645b30c09eca(regime);
                    bencher.iter(|| rust_1992645b30c09eca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1992645B30C09ECA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1992645b30c09eca(regime);
                    bencher.iter(|| reference_1992645b30c09eca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41CF672319298EF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41cf672319298ef4(regime);
                    bencher.iter(|| native_41cf672319298ef4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41CF672319298EF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41cf672319298ef4(regime);
                    bencher.iter(|| rust_41cf672319298ef4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41CF672319298EF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41cf672319298ef4(regime);
                    bencher.iter(|| reference_41cf672319298ef4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4DB680A34E7D0E7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4db680a34e7d0e7b(regime);
                    bencher.iter(|| native_4db680a34e7d0e7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DB680A34E7D0E7B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4db680a34e7d0e7b(regime);
                    bencher.iter(|| rust_4db680a34e7d0e7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DB680A34E7D0E7B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4db680a34e7d0e7b(regime);
                    bencher.iter(|| reference_4db680a34e7d0e7b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B6CB1C1DAC24375.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b6cb1c1dac24375(regime);
                    bencher.iter(|| native_4b6cb1c1dac24375(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B6CB1C1DAC24375.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b6cb1c1dac24375(regime);
                    bencher.iter(|| rust_4b6cb1c1dac24375(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B6CB1C1DAC24375.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b6cb1c1dac24375(regime);
                    bencher.iter(|| reference_4b6cb1c1dac24375(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98C50D3CA8560E71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98c50d3ca8560e71(regime);
                    bencher.iter(|| native_98c50d3ca8560e71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98C50D3CA8560E71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98c50d3ca8560e71(regime);
                    bencher.iter(|| rust_98c50d3ca8560e71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98C50D3CA8560E71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98c50d3ca8560e71(regime);
                    bencher.iter(|| reference_98c50d3ca8560e71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_66EA5AD3EB1320F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66ea5ad3eb1320f4(regime);
                    bencher.iter(|| native_66ea5ad3eb1320f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66EA5AD3EB1320F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66ea5ad3eb1320f4(regime);
                    bencher.iter(|| rust_66ea5ad3eb1320f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66EA5AD3EB1320F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66ea5ad3eb1320f4(regime);
                    bencher.iter(|| reference_66ea5ad3eb1320f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FBD659DCCF7F975.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fbd659dccf7f975(regime);
                    bencher.iter(|| native_8fbd659dccf7f975(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FBD659DCCF7F975.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fbd659dccf7f975(regime);
                    bencher.iter(|| rust_8fbd659dccf7f975(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FBD659DCCF7F975.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fbd659dccf7f975(regime);
                    bencher.iter(|| reference_8fbd659dccf7f975(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6480425C7CF4428D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6480425c7cf4428d(regime);
                    bencher.iter(|| native_6480425c7cf4428d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6480425C7CF4428D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6480425c7cf4428d(regime);
                    bencher.iter(|| rust_6480425c7cf4428d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6480425C7CF4428D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6480425c7cf4428d(regime);
                    bencher.iter(|| reference_6480425c7cf4428d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B230399AB9ECD45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b230399ab9ecd45(regime);
                    bencher.iter(|| native_8b230399ab9ecd45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B230399AB9ECD45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b230399ab9ecd45(regime);
                    bencher.iter(|| rust_8b230399ab9ecd45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B230399AB9ECD45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b230399ab9ecd45(regime);
                    bencher.iter(|| reference_8b230399ab9ecd45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_043D3A3841B42199.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_043d3a3841b42199(regime);
                    bencher.iter(|| native_043d3a3841b42199(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_043D3A3841B42199.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_043d3a3841b42199(regime);
                    bencher.iter(|| rust_043d3a3841b42199(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_043D3A3841B42199.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_043d3a3841b42199(regime);
                    bencher.iter(|| reference_043d3a3841b42199(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CAA3CC0DAD19F0F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_caa3cc0dad19f0f5(regime);
                    bencher.iter(|| native_caa3cc0dad19f0f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CAA3CC0DAD19F0F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_caa3cc0dad19f0f5(regime);
                    bencher.iter(|| rust_caa3cc0dad19f0f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CAA3CC0DAD19F0F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_caa3cc0dad19f0f5(regime);
                    bencher.iter(|| reference_caa3cc0dad19f0f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA2DD410D0D1EC86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa2dd410d0d1ec86(regime);
                    bencher.iter(|| native_aa2dd410d0d1ec86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA2DD410D0D1EC86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa2dd410d0d1ec86(regime);
                    bencher.iter(|| rust_aa2dd410d0d1ec86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA2DD410D0D1EC86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa2dd410d0d1ec86(regime);
                    bencher.iter(|| reference_aa2dd410d0d1ec86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9535833F7E193D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9535833f7e193d5(regime);
                    bencher.iter(|| native_d9535833f7e193d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9535833F7E193D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9535833f7e193d5(regime);
                    bencher.iter(|| rust_d9535833f7e193d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9535833F7E193D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9535833f7e193d5(regime);
                    bencher.iter(|| reference_d9535833f7e193d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3C0C54258119F06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3c0c54258119f06(regime);
                    bencher.iter(|| native_e3c0c54258119f06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3C0C54258119F06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3c0c54258119f06(regime);
                    bencher.iter(|| rust_e3c0c54258119f06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3C0C54258119F06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3c0c54258119f06(regime);
                    bencher.iter(|| reference_e3c0c54258119f06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC9DB7BADF5795E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc9db7badf5795e8(regime);
                    bencher.iter(|| native_fc9db7badf5795e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC9DB7BADF5795E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc9db7badf5795e8(regime);
                    bencher.iter(|| rust_fc9db7badf5795e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC9DB7BADF5795E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc9db7badf5795e8(regime);
                    bencher.iter(|| reference_fc9db7badf5795e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ACC5CA7929E00557.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_acc5ca7929e00557(regime);
                    bencher.iter(|| native_acc5ca7929e00557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACC5CA7929E00557.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acc5ca7929e00557(regime);
                    bencher.iter(|| rust_acc5ca7929e00557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACC5CA7929E00557.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acc5ca7929e00557(regime);
                    bencher.iter(|| reference_acc5ca7929e00557(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9358B36E6C96C74B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9358b36e6c96c74b(regime);
                    bencher.iter(|| native_9358b36e6c96c74b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9358B36E6C96C74B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9358b36e6c96c74b(regime);
                    bencher.iter(|| rust_9358b36e6c96c74b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9358B36E6C96C74B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9358b36e6c96c74b(regime);
                    bencher.iter(|| reference_9358b36e6c96c74b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CCF144FC502ADEAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ccf144fc502adeaa(regime);
                    bencher.iter(|| native_ccf144fc502adeaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCF144FC502ADEAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ccf144fc502adeaa(regime);
                    bencher.iter(|| rust_ccf144fc502adeaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCF144FC502ADEAA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccf144fc502adeaa(regime);
                    bencher.iter(|| reference_ccf144fc502adeaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C9F7864D10BE0A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c9f7864d10be0a7(regime);
                    bencher.iter(|| native_0c9f7864d10be0a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C9F7864D10BE0A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c9f7864d10be0a7(regime);
                    bencher.iter(|| rust_0c9f7864d10be0a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C9F7864D10BE0A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c9f7864d10be0a7(regime);
                    bencher.iter(|| reference_0c9f7864d10be0a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A916EDEC9A8DC50E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a916edec9a8dc50e(regime);
                    bencher.iter(|| native_a916edec9a8dc50e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A916EDEC9A8DC50E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a916edec9a8dc50e(regime);
                    bencher.iter(|| rust_a916edec9a8dc50e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A916EDEC9A8DC50E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a916edec9a8dc50e(regime);
                    bencher.iter(|| reference_a916edec9a8dc50e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_66E7E4ECDF739B8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66e7e4ecdf739b8d(regime);
                    bencher.iter(|| native_66e7e4ecdf739b8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66E7E4ECDF739B8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66e7e4ecdf739b8d(regime);
                    bencher.iter(|| rust_66e7e4ecdf739b8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66E7E4ECDF739B8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66e7e4ecdf739b8d(regime);
                    bencher.iter(|| reference_66e7e4ecdf739b8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E115B59DBAAFC160.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e115b59dbaafc160(regime);
                    bencher.iter(|| native_e115b59dbaafc160(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E115B59DBAAFC160.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e115b59dbaafc160(regime);
                    bencher.iter(|| rust_e115b59dbaafc160(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E115B59DBAAFC160.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e115b59dbaafc160(regime);
                    bencher.iter(|| reference_e115b59dbaafc160(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_F468CCAF24B863C4 , RUST_F468CCAF24B863C4 , REFERENCE_F468CCAF24B863C4 , NATIVE_EAF0B1851A8CBB91 , RUST_EAF0B1851A8CBB91 , REFERENCE_EAF0B1851A8CBB91 , NATIVE_CC4CAD64BBFF8252 , RUST_CC4CAD64BBFF8252 , REFERENCE_CC4CAD64BBFF8252 , NATIVE_A39AC5B816B6A4F0 , RUST_A39AC5B816B6A4F0 , REFERENCE_A39AC5B816B6A4F0 , NATIVE_5A1E18F3CA72E410 , RUST_5A1E18F3CA72E410 , REFERENCE_5A1E18F3CA72E410 , NATIVE_89C5C2D6F8A58BB2 , RUST_89C5C2D6F8A58BB2 , REFERENCE_89C5C2D6F8A58BB2 , NATIVE_EB3368774BC53B4F , RUST_EB3368774BC53B4F , REFERENCE_EB3368774BC53B4F , NATIVE_3DBFA0C1BB743475 , RUST_3DBFA0C1BB743475 , REFERENCE_3DBFA0C1BB743475 , NATIVE_C27088263BE096E0 , RUST_C27088263BE096E0 , REFERENCE_C27088263BE096E0 , NATIVE_7A1797EDC60F989E , RUST_7A1797EDC60F989E , REFERENCE_7A1797EDC60F989E , NATIVE_1992645B30C09ECA , RUST_1992645B30C09ECA , REFERENCE_1992645B30C09ECA , NATIVE_41CF672319298EF4 , RUST_41CF672319298EF4 , REFERENCE_41CF672319298EF4 , NATIVE_4DB680A34E7D0E7B , RUST_4DB680A34E7D0E7B , REFERENCE_4DB680A34E7D0E7B , NATIVE_4B6CB1C1DAC24375 , RUST_4B6CB1C1DAC24375 , REFERENCE_4B6CB1C1DAC24375 , NATIVE_98C50D3CA8560E71 , RUST_98C50D3CA8560E71 , REFERENCE_98C50D3CA8560E71 , NATIVE_66EA5AD3EB1320F4 , RUST_66EA5AD3EB1320F4 , REFERENCE_66EA5AD3EB1320F4 , NATIVE_8FBD659DCCF7F975 , RUST_8FBD659DCCF7F975 , REFERENCE_8FBD659DCCF7F975 , NATIVE_6480425C7CF4428D , RUST_6480425C7CF4428D , REFERENCE_6480425C7CF4428D , NATIVE_8B230399AB9ECD45 , RUST_8B230399AB9ECD45 , REFERENCE_8B230399AB9ECD45 , NATIVE_043D3A3841B42199 , RUST_043D3A3841B42199 , REFERENCE_043D3A3841B42199 , NATIVE_CAA3CC0DAD19F0F5 , RUST_CAA3CC0DAD19F0F5 , REFERENCE_CAA3CC0DAD19F0F5 , NATIVE_AA2DD410D0D1EC86 , RUST_AA2DD410D0D1EC86 , REFERENCE_AA2DD410D0D1EC86 , NATIVE_D9535833F7E193D5 , RUST_D9535833F7E193D5 , REFERENCE_D9535833F7E193D5 , NATIVE_E3C0C54258119F06 , RUST_E3C0C54258119F06 , REFERENCE_E3C0C54258119F06 , NATIVE_FC9DB7BADF5795E8 , RUST_FC9DB7BADF5795E8 , REFERENCE_FC9DB7BADF5795E8 , NATIVE_ACC5CA7929E00557 , RUST_ACC5CA7929E00557 , REFERENCE_ACC5CA7929E00557 , NATIVE_9358B36E6C96C74B , RUST_9358B36E6C96C74B , REFERENCE_9358B36E6C96C74B , NATIVE_CCF144FC502ADEAA , RUST_CCF144FC502ADEAA , REFERENCE_CCF144FC502ADEAA , NATIVE_0C9F7864D10BE0A7 , RUST_0C9F7864D10BE0A7 , REFERENCE_0C9F7864D10BE0A7 , NATIVE_A916EDEC9A8DC50E , RUST_A916EDEC9A8DC50E , REFERENCE_A916EDEC9A8DC50E , NATIVE_66E7E4ECDF739B8D , RUST_66E7E4ECDF739B8D , REFERENCE_66E7E4ECDF739B8D , NATIVE_E115B59DBAAFC160 , RUST_E115B59DBAAFC160 , REFERENCE_E115B59DBAAFC160] , } , } ,);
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
