//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_nested_repeat_unicode_anchored_000";
regexity::regex!(
    Native0,
    "(.+)\\b\\d{4}(\\.\\d{2}\\.\\d{2})?\\b",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(.+)\\b\\d{4}(\\.\\d{2}\\.\\d{2})?\\b",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "( *)#(\\S+)(?: +([^ \\r\\n/;]+))*(?:;;)?( *)(\\/\\/.*)?$",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "( *)#(\\S+)(?: +([^ \\r\\n/;]+))*(?:;;)?( *)(\\/\\/.*)?$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(?<Version>\\d+(\\.\\d+){2})(?<Release>-[a-z][0-9a-z-]*)?$",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(?<Version>\\d+(\\.\\d+){2})(?<Release>-[a-z][0-9a-z-]*)?$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(?<Version>\\d+(\\s*\\.\\s*\\d+){0,3})(?<Release>-[a-z][0-9a-z-]*)?$",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^(?<Version>\\d+(\\s*\\.\\s*\\d+){0,3})(?<Release>-[a-z][0-9a-z-]*)?$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(?<schema>https?)://(?<accountName>[^/.\\s]+)(\\.)(dfs|blob)(\\.)(?<storageEndpointSuffix>[^/\\s]+)(/)(?<fileSystem>[^/.\\s]+)(?<relativePath>(/[-a-zA-Z0-9.~_@:!$'()*+,;=%]+)*/?)$",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(?<schema>https?)://(?<accountName>[^/.\\s]+)(\\.)(dfs|blob)(\\.)(?<storageEndpointSuffix>[^/\\s]+)(/)(?<fileSystem>[^/.\\s]+)(?<relativePath>(/[-a-zA-Z0-9.~_@:!$'()*+,;=%]+)*/?)$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(?<schema>abfss?)://(?<fileSystem>[^/.\\s]+)@(?<accountName>[^/.\\s]+)(\\.)(dfs)(\\.)(?<storageEndpointSuffix>[^/\\s]+)(?<relativePath>(/[-a-zA-Z0-9.~_@:!$'()*+,;=%]+)*/?)$",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^(?<schema>abfss?)://(?<fileSystem>[^/.\\s]+)@(?<accountName>[^/.\\s]+)(\\.)(dfs)(\\.)(?<storageEndpointSuffix>[^/\\s]+)(?<relativePath>(/[-a-zA-Z0-9.~_@:!$'()*+,;=%]+)*/?)$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^((?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*)$",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^((?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*)$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^(?<type>R|S|M|E|L|C|I|G)(_((?<m_r>R)|(?<m_re>RE)|(?<m_n>N)){1,3})?_(?<value>.*)$",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^(?<type>R|S|M|E|L|C|I|G)(_((?<m_r>R)|(?<m_re>RE)|(?<m_n>N)){1,3})?_(?<value>.*)$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(?<type>R|S|M|E|L|C|I|G)(_((?<m_r>RX)|(?<m_re>RQ)|(?<m_n>N)){0,3})?_(?<value>.*)$",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^(?<type>R|S|M|E|L|C|I|G)(_((?<m_r>RX)|(?<m_re>RQ)|(?<m_n>N)){0,3})?_(?<value>.*)$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(?<seriesName>.+?)((\\s\\((?<seriesYear>[0-9]{4})\\))?)\\s#(?<index>[0-9]+)(?:\\.0)?((\\s\\(of\\s(?<count>[0-9]+)\\))?)((\\s\\((?<year>[0-9]{4})\\))?)$",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(?<seriesName>.+?)((\\s\\((?<seriesYear>[0-9]{4})\\))?)\\s#(?<index>[0-9]+)(?:\\.0)?((\\s\\(of\\s(?<count>[0-9]+)\\))?)((\\s\\((?<year>[0-9]{4})\\))?)$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(?<name>.+?)(\\sv(?<volume>[0-9]+))?(\\sc(?<chapter>[0-9]+))?$",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(?<name>.+?)(\\sv(?<volume>[0-9]+))?(\\sc(?<chapter>[0-9]+))?$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(?<name>.+?)\\s\\((?<seriesName>.+?),\\s#(?<index>[0-9]+)\\)(?:\\.0)?((\\s\\((?<year>[0-9]{4})\\))?)$",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(?<name>.+?)\\s\\((?<seriesName>.+?),\\s#(?<index>[0-9]+)\\)(?:\\.0)?((\\s\\((?<year>[0-9]{4})\\))?)$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^([0-9A-F]+)(?:\\.\\.([0-9A-F]+))?\\s+;\\s+([^#]+?)\\s*(?:#.*)?$",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^([0-9A-F]+)(?:\\.\\.([0-9A-F]+))?\\s+;\\s+([^#]+?)\\s*(?:#.*)?$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(?<index>[0-9]+)(?:\\.0)?\\s\\-\\s(?<name>.+?)((\\s\\((?<year>[0-9]{4})\\))?)$",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(?<index>[0-9]+)(?:\\.0)?\\s\\-\\s(?<name>.+?)((\\s\\((?<year>[0-9]{4})\\))?)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^(?<major>\\d+)(\\.(?<minor>\\d+))?(\\.(?<patch>\\d+))?$",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^(?<major>\\d+)(\\.(?<minor>\\d+))?(\\.(?<patch>\\d+))?$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^([\\w\\.\\-]+)@([\\w\\-]+)((\\.(\\w){2,3})+)$",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^([\\w\\.\\-]+)@([\\w\\-]+)((\\.(\\w){2,3})+)$",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^(?<headerLevel>#+)(( |\\t)*)(?<tocTitle>.+?)(?:( |\\t)+#*)?( |\\t)*(\\n|$)",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^(?<headerLevel>#+)(( |\\t)*)(?<tocTitle>.+?)(?:( |\\t)+#*)?( |\\t)*(\\n|$)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(?<headerLevel>#+)(( |\\t)*)\\[(?<tocTitle>.+?)\\]\\((?<tocLink>(http[s]?://).*?)\\)(?:( |\\t)+#*)?( |\\t)*(\\n|$)",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^(?<headerLevel>#+)(( |\\t)*)\\[(?<tocTitle>.+?)\\]\\((?<tocLink>(http[s]?://).*?)\\)(?:( |\\t)+#*)?( |\\t)*(\\n|$)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^(.*?)\\.((?:\\.?[0-9]+){3,}(?:[-a-z0-9]+)?)(\\.final)?\\.nupkg$",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^(.*?)\\.((?:\\.?[0-9]+){3,}(?:[-a-z0-9]+)?)(\\.final)?\\.nupkg$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^(?<name>[^,]*)(, Version=(?<version>[^,]*))?(, Culture=(?<culture>[^,]*))?(, PublicKeyToken=(?<pkt>[^,]*))?(, ProcessorArchitecture=(?<pa>[^,]*))?(, Type=(?<type>[^,]*))?",
    dialect = DotNet
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^(?<name>[^,]*)(, Version=(?<version>[^,]*))?(, Culture=(?<culture>[^,]*))?(, PublicKeyToken=(?<pkt>[^,]*))?(, ProcessorArchitecture=(?<pa>[^,]*))?(, Type=(?<type>[^,]*))?",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(?<kind>\\w):(?<entity>[\\w\\d#`.]+)(?<args>\\(.+\\))?(?:~([\\w\\d.]+))?$",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^(?<kind>\\w):(?<entity>[\\w\\d#`.]+)(?<args>\\(.+\\))?(?:~([\\w\\d.]+))?$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^((\\d+(\\.\\d*)?)|(\\.\\d+))", dialect = DotNet);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^((\\d+(\\.\\d*)?)|(\\.\\d+))", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(?<flag>--|-|/)(?<name>[^:=]+)((?<sep>[:=])(?<value>.*))?$",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(?<flag>--|-|/)(?<name>[^:=]+)((?<sep>[:=])(?<value>.*))?$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^(The|An|A) (.*?)((?: *\\([^)]+\\))*)$",
    dialect = DotNet
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^(The|An|A) (.*?)((?: *\\([^)]+\\))*)$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(\\d+[smhDWMY])+$", dialect = DotNet);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(\\d+[smhDWMY])+$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^([\\w\\{\\}`]+\\.)+", dialect = DotNet);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^([\\w\\{\\}`]+\\.)+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(%|ceil\\s*\\(|floor\\s*\\(|exp\\s*\\(|max\\s*\\(|min\\s*\\(|abs\\s*\\(|log(?:2|10)?\\s*\\(|ln\\s*\\(|sqrt\\s*\\(|pow\\s*\\(|factorial\\s*\\(|sign\\s*\\(|round\\s*\\(|rand\\s*\\(\\)|randi\\s*\\([^\\)]|sin\\s*\\(|cos\\s*\\(|tan\\s*\\(|arcsin\\s*\\(|arccos\\s*\\(|arctan\\s*\\(|sinh\\s*\\(|cosh\\s*\\(|tanh\\s*\\(|arsinh\\s*\\(|arcosh\\s*\\(|artanh\\s*\\(|rad\\s*\\(|deg\\s*\\(|grad\\s*\\(|pi|==|~=|&&|\\|\\||((-?(\\d+(\\.\\d*)?)|-?(\\.\\d+))[Ee](-?\\d+))|e|[0-9]|0[xX][0-9a-fA-F]+|0[bB][01]+|0[oO][0-7]+|[\\+\\-\\*\\/\\^\\., \"]|[\\(\\)\\|\\!\\[\\]])+$",
    dialect = DotNet
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(%|ceil\\s*\\(|floor\\s*\\(|exp\\s*\\(|max\\s*\\(|min\\s*\\(|abs\\s*\\(|log(?:2|10)?\\s*\\(|ln\\s*\\(|sqrt\\s*\\(|pow\\s*\\(|factorial\\s*\\(|sign\\s*\\(|round\\s*\\(|rand\\s*\\(\\)|randi\\s*\\([^\\)]|sin\\s*\\(|cos\\s*\\(|tan\\s*\\(|arcsin\\s*\\(|arccos\\s*\\(|arctan\\s*\\(|sinh\\s*\\(|cosh\\s*\\(|tanh\\s*\\(|arsinh\\s*\\(|arcosh\\s*\\(|artanh\\s*\\(|rad\\s*\\(|deg\\s*\\(|grad\\s*\\(|pi|==|~=|&&|\\|\\||((-?(\\d+(\\.\\d*)?)|-?(\\.\\d+))[Ee](-?\\d+))|e|[0-9]|0[xX][0-9a-fA-F]+|0[bB][01]+|0[oO][0-7]+|[\\+\\-\\*\\/\\^\\., \"]|[\\(\\)\\|\\!\\[\\]])+$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(?:\\[.+?\\])+", dialect = DotNet);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(?:\\[.+?\\])+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\w+([.-]\\w+)*$", dialect = DotNet);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\w+([.-]\\w+)*$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^(\\d+[.-]){4}", dialect = DotNet);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(\\d+[.-]){4}", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^\\d{4}-\\d{2}-\\d{2} \\d{2}:\\d{2}:\\d{2}(\\.\\d{1,7})?$",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^\\d{4}-\\d{2}-\\d{2} \\d{2}:\\d{2}:\\d{2}(\\.\\d{1,7})?$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^\\d{4}-\\d{2}-\\d{2} \\d{2}:\\d{2}:\\d{2}(\\.\\d{1,7})?[-+]\\d{2}:\\d{2}$",
    dialect = DotNet
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^\\d{4}-\\d{2}-\\d{2} \\d{2}:\\d{2}:\\d{2}(\\.\\d{1,7})?[-+]\\d{2}:\\d{2}$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 714usize,
        id: "26ff791837ea00a9",
        pattern: "(.+)\\b\\d{4}(\\.\\d{2}\\.\\d{2})?\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Shazbat.cs",
        dialect: "dotnet",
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
        index: 491usize,
        id: "7f89cce8bbe3caa5",
        pattern: "( *)#(\\S+)(?: +([^ \\r\\n/;]+))*(?:;;)?( *)(\\/\\/.*)?$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/fsharp/blob/c251d06dc38db89fa6df30b0b17a233e0ffe403d/src/Compiler/SyntaxTree/WarnScopes.fs",
        dialect: "dotnet",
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
        index: 9335usize,
        id: "c3004f5d1efcfd70",
        pattern: "^(?<Version>\\d+(\\.\\d+){2})(?<Release>-[a-z][0-9a-z-]*)?$",
        engine: ".NET Regex",
        url: "https://github.com/NuGet/NuGet.Client/blob/baf40afdc54efdcf4a0541dc6bbedc91ad52d5eb/src/NuGet.Clients/NuGet.VisualStudio/LegacyTypes/SemanticVersion.cs",
        dialect: "dotnet",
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
        index: 9336usize,
        id: "c5a3063e9eeedcf9",
        pattern: "^(?<Version>\\d+(\\s*\\.\\s*\\d+){0,3})(?<Release>-[a-z][0-9a-z-]*)?$",
        engine: ".NET Regex",
        url: "https://github.com/NuGet/NuGet.Client/blob/baf40afdc54efdcf4a0541dc6bbedc91ad52d5eb/src/NuGet.Clients/NuGet.VisualStudio/LegacyTypes/SemanticVersion.cs",
        dialect: "dotnet",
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
        index: 9378usize,
        id: "bda4d6b9b205349f",
        pattern: "^(?<schema>https?)://(?<accountName>[^/.\\s]+)(\\.)(dfs|blob)(\\.)(?<storageEndpointSuffix>[^/\\s]+)(/)(?<fileSystem>[^/.\\s]+)(?<relativePath>(/[-a-zA-Z0-9.~_@:!$'()*+,;=%]+)*/?)$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Synapse/Synapse/Models/AbfsUri.cs",
        dialect: "dotnet",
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
        index: 9377usize,
        id: "1b08a29d52c0e9fc",
        pattern: "^(?<schema>abfss?)://(?<fileSystem>[^/.\\s]+)@(?<accountName>[^/.\\s]+)(\\.)(dfs)(\\.)(?<storageEndpointSuffix>[^/\\s]+)(?<relativePath>(/[-a-zA-Z0-9.~_@:!$'()*+,;=%]+)*/?)$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Synapse/Synapse/Models/AbfsUri.cs",
        dialect: "dotnet",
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
        index: 8770usize,
        id: "445bb2020e30a5aa",
        pattern: "^((?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\\.(?:0|[1-9]\\d*|\\d*[a-zA-Z-][0-9a-zA-Z-]*))*)$",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/engine/PSVersionInfo.cs",
        dialect: "dotnet",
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
        index: 9450usize,
        id: "a34612ba36acb5b9",
        pattern: "^(?<type>R|S|M|E|L|C|I|G)(_((?<m_r>R)|(?<m_re>RE)|(?<m_n>N)){1,3})?_(?<value>.*)$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Datastore/Migration/149_convert_regex_required_tags.cs",
        dialect: "dotnet",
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
        index: 9451usize,
        id: "4f2b72769ff02256",
        pattern: "^(?<type>R|S|M|E|L|C|I|G)(_((?<m_r>RX)|(?<m_re>RQ)|(?<m_n>N)){0,3})?_(?<value>.*)$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Datastore/Migration/168_custom_format_rework.cs",
        dialect: "dotnet",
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
        index: 9382usize,
        id: "eb37980fb313de07",
        pattern: "^(?<seriesName>.+?)((\\s\\((?<seriesYear>[0-9]{4})\\))?)\\s#(?<index>[0-9]+)(?:\\.0)?((\\s\\(of\\s(?<count>[0-9]+)\\))?)((\\s\\((?<year>[0-9]{4})\\))?)$",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Emby.Naming/Book/BookFileNameParser.cs",
        dialect: "dotnet",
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
        index: 9357usize,
        id: "bf80febf560deb08",
        pattern: "^(?<name>.+?)(\\sv(?<volume>[0-9]+))?(\\sc(?<chapter>[0-9]+))?$",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Emby.Naming/Book/BookFileNameParser.cs",
        dialect: "dotnet",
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
        index: 9358usize,
        id: "036ec9d9010ed2ac",
        pattern: "^(?<name>.+?)\\s\\((?<seriesName>.+?),\\s#(?<index>[0-9]+)\\)(?:\\.0)?((\\s\\((?<year>[0-9]{4})\\))?)$",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Emby.Naming/Book/BookFileNameParser.cs",
        dialect: "dotnet",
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
        index: 9651usize,
        id: "37c962ecf49ca89c",
        pattern: "^([0-9A-F]+)(?:\\.\\.([0-9A-F]+))?\\s+;\\s+([^#]+?)\\s*(?:#.*)?$",
        engine: ".NET Regex",
        url: "https://github.com/AvaloniaUI/Avalonia/blob/27667c71d0cf90b38bb185f11173788a614d9dd3/src/tools/Avalonia.UnicodeTrieGenerator/UnicodeDataGenerator.cs",
        dialect: "dotnet",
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
        index: 9351usize,
        id: "364f7fbe91bc1607",
        pattern: "^(?<index>[0-9]+)(?:\\.0)?\\s\\-\\s(?<name>.+?)((\\s\\((?<year>[0-9]{4})\\))?)$",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Emby.Naming/Book/BookFileNameParser.cs",
        dialect: "dotnet",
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
        index: 9355usize,
        id: "490b58d7a30820b0",
        pattern: "^(?<major>\\d+)(\\.(?<minor>\\d+))?(\\.(?<patch>\\d+))?$",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/engine/PSVersionInfo.cs",
        dialect: "dotnet",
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
        index: 9750usize,
        id: "f5d837c055777f5f",
        pattern: "^([\\w\\.\\-]+)@([\\w\\-]+)((\\.(\\w){2,3})+)$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/Experimental/Orchestration.Flow.IntegrationTests/CollectEmailPlugin.cs",
        dialect: "dotnet",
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
        index: 9345usize,
        id: "a1c674e2cd3bd2d4",
        pattern: "^(?<headerLevel>#+)(( |\\t)*)(?<tocTitle>.+?)(?:( |\\t)+#*)?( |\\t)*(\\n|$)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Build/TableOfContents/MarkdownTocReader.cs",
        dialect: "dotnet",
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
        index: 9347usize,
        id: "e2b0ae16433884af",
        pattern: "^(?<headerLevel>#+)(( |\\t)*)\\[(?<tocTitle>.+?)\\]\\((?<tocLink>(http[s]?://).*?)\\)(?:( |\\t)+#*)?( |\\t)*(\\n|$)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Build/TableOfContents/MarkdownTocReader.cs",
        dialect: "dotnet",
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
        index: 8891usize,
        id: "8facf282287b72c9",
        pattern: "^(.*?)\\.((?:\\.?[0-9]+){3,}(?:[-a-z0-9]+)?)(\\.final)?\\.nupkg$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Tools/dotnet-roslyn-tools/Tool/NuGet/NuGetDependencyFinder.cs",
        dialect: "dotnet",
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
        index: 9359usize,
        id: "a6b927847e89dc3d",
        pattern: "^(?<name>[^,]*)(, Version=(?<version>[^,]*))?(, Culture=(?<culture>[^,]*))?(, PublicKeyToken=(?<pkt>[^,]*))?(, ProcessorArchitecture=(?<pa>[^,]*))?(, Type=(?<type>[^,]*))?",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Tasks/ManifestUtil/AssemblyIdentity.cs",
        dialect: "dotnet",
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
        index: 9352usize,
        id: "5af0c0d0c6dc656e",
        pattern: "^(?<kind>\\w):(?<entity>[\\w\\d#`.]+)(?<args>\\(.+\\))?(?:~([\\w\\d.]+))?$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/fsharp/blob/c251d06dc38db89fa6df30b0b17a233e0ffe403d/src/Compiler/Symbols/XmlDocSigParser.fs",
        dialect: "dotnet",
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
        index: 8813usize,
        id: "8e4ad153f875472a",
        pattern: "^((\\d+(\\.\\d*)?)|(\\.\\d+))",
        engine: ".NET Regex",
        url: "https://github.com/OrchardCMS/OrchardCore/blob/075db7b84a547818e5e1a1749ff0d9a8978ab1d9/src/OrchardCore/OrchardCore.Lucene.Core/QueryProviders/Filters/GeoDistanceFilterProvider.cs",
        dialect: "dotnet",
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
        index: 9342usize,
        id: "0e8b9169862ced1c",
        pattern: "^(?<flag>--|-|/)(?<name>[^:=]+)((?<sep>[:=])(?<value>.*))?$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/mono/wasm/host/Options.cs",
        dialect: "dotnet",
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
        index: 9606usize,
        id: "0bd444ad7cc3a0ef",
        pattern: "^(The|An|A) (.*?)((?: *\\([^)]+\\))*)$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
        dialect: "dotnet",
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
        index: 9986usize,
        id: "a7beaa6bcc26023d",
        pattern: "^(\\d+[smhDWMY])+$",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Utility/Timeparser.cs",
        dialect: "dotnet",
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
        index: 9753usize,
        id: "a9a879587822a34f",
        pattern: "^([\\w\\{\\}`]+\\.)+",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Dotnet/ManagedReference/Visitors/SymbolVisitorAdapter.cs",
        dialect: "dotnet",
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
        index: 8748usize,
        id: "7e1f61291ac7eef7",
        pattern: "^(%|ceil\\s*\\(|floor\\s*\\(|exp\\s*\\(|max\\s*\\(|min\\s*\\(|abs\\s*\\(|log(?:2|10)?\\s*\\(|ln\\s*\\(|sqrt\\s*\\(|pow\\s*\\(|factorial\\s*\\(|sign\\s*\\(|round\\s*\\(|rand\\s*\\(\\)|randi\\s*\\([^\\)]|sin\\s*\\(|cos\\s*\\(|tan\\s*\\(|arcsin\\s*\\(|arccos\\s*\\(|arctan\\s*\\(|sinh\\s*\\(|cosh\\s*\\(|tanh\\s*\\(|arsinh\\s*\\(|arcosh\\s*\\(|artanh\\s*\\(|rad\\s*\\(|deg\\s*\\(|grad\\s*\\(|pi|==|~=|&&|\\|\\||((-?(\\d+(\\.\\d*)?)|-?(\\.\\d+))[Ee](-?\\d+))|e|[0-9]|0[xX][0-9a-fA-F]+|0[bB][01]+|0[oO][0-7]+|[\\+\\-\\*\\/\\^\\., \"]|[\\(\\)\\|\\!\\[\\]])+$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/launcher/Plugins/Microsoft.PowerToys.Run.Plugin.Calculator/CalculateHelper.cs",
        dialect: "dotnet",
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
        index: 9212usize,
        id: "80145a4eca31d4da",
        pattern: "^(?:\\[.+?\\])+",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
        dialect: "dotnet",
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
        index: 12304usize,
        id: "7bfa14279a48a46b",
        pattern: "^\\w+([.-]\\w+)*$",
        engine: ".NET Regex",
        url: "https://github.com/NuGet/NuGet.Client/blob/baf40afdc54efdcf4a0541dc6bbedc91ad52d5eb/src/NuGet.Core/NuGet.Packaging/PackageCreation/Utility/PackageIdValidator.cs",
        dialect: "dotnet",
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
        index: 9985usize,
        id: "bfc7a719ec65a350",
        pattern: "^(\\d+[.-]){4}",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Notifications/Plex/Server/PlexServerService.cs",
        dialect: "dotnet",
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
        index: 11997usize,
        id: "a8f50c882becf161",
        pattern: "^\\d{4}-\\d{2}-\\d{2} \\d{2}:\\d{2}:\\d{2}(\\.\\d{1,7})?$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/efcore/blob/92af53b4e2f9b761f8aaf2f4b8bd804d2cd39a2c/src/EFCore.Sqlite.Core/Scaffolding/Internal/SqliteDatabaseModelFactory.cs",
        dialect: "dotnet",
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
        index: 11998usize,
        id: "1117f21b402ccad9",
        pattern: "^\\d{4}-\\d{2}-\\d{2} \\d{2}:\\d{2}:\\d{2}(\\.\\d{1,7})?[-+]\\d{2}:\\d{2}$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/efcore/blob/92af53b4e2f9b761f8aaf2f4b8bd804d2cd39a2c/src/EFCore.Sqlite.Core/Scaffolding/Internal/SqliteDatabaseModelFactory.cs",
        dialect: "dotnet",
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
    fn setup_native_26ff791837ea00a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_26FF791837EA00A9,
        GROUP_NAME,
        "count_dotnet_b_d_4_d_26ff791837ea00a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_26ff791837ea00a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_26ff791837ea00a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_26ff791837ea00a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_26ff791837ea00a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_26ff791837ea00a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_26ff791837ea00a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_26ff791837ea00a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_26ff791837ea00a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_26ff791837ea00a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_26ff791837ea00a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_26ff791837ea00a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_26ff791837ea00a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_26ff791837ea00a9)]
    fn native_26ff791837ea00a9(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_26ff791837ea00a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26ff791837ea00a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26FF791837EA00A9,
        GROUP_NAME,
        "count_rust_b_d_4_d_26ff791837ea00a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26ff791837ea00a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26ff791837ea00a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26ff791837ea00a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26ff791837ea00a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26ff791837ea00a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26ff791837ea00a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26ff791837ea00a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26ff791837ea00a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26ff791837ea00a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26ff791837ea00a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26ff791837ea00a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26ff791837ea00a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26ff791837ea00a9)]
    fn rust_26ff791837ea00a9(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26ff791837ea00a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26ff791837ea00a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26FF791837EA00A9,
        GROUP_NAME,
        "count_rust_b_d_4_d_26ff791837ea00a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26ff791837ea00a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26ff791837ea00a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26ff791837ea00a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26ff791837ea00a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26ff791837ea00a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26ff791837ea00a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26ff791837ea00a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26ff791837ea00a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26ff791837ea00a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26ff791837ea00a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26ff791837ea00a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26ff791837ea00a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26ff791837ea00a9)]
    fn reference_26ff791837ea00a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26ff791837ea00a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f89cce8bbe3caa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F89CCE8BBE3CAA5,
        GROUP_NAME,
        "count_dotnet_s_r_n_7f89cce8bbe3caa5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f89cce8bbe3caa5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f89cce8bbe3caa5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f89cce8bbe3caa5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f89cce8bbe3caa5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f89cce8bbe3caa5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f89cce8bbe3caa5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f89cce8bbe3caa5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f89cce8bbe3caa5)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f89cce8bbe3caa5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f89cce8bbe3caa5)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f89cce8bbe3caa5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f89cce8bbe3caa5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f89cce8bbe3caa5)]
    fn native_7f89cce8bbe3caa5(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f89cce8bbe3caa5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f89cce8bbe3caa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7F89CCE8BBE3CAA5, GROUP_NAME, "count_rust_s_r_n_7f89cce8bbe3caa5")]
    #[bench::empty(args = (0usize), setup = setup_rust_7f89cce8bbe3caa5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f89cce8bbe3caa5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f89cce8bbe3caa5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f89cce8bbe3caa5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f89cce8bbe3caa5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f89cce8bbe3caa5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f89cce8bbe3caa5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f89cce8bbe3caa5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f89cce8bbe3caa5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f89cce8bbe3caa5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f89cce8bbe3caa5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f89cce8bbe3caa5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f89cce8bbe3caa5)]
    fn rust_7f89cce8bbe3caa5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f89cce8bbe3caa5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f89cce8bbe3caa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F89CCE8BBE3CAA5,
        GROUP_NAME,
        "count_rust_s_r_n_7f89cce8bbe3caa5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f89cce8bbe3caa5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f89cce8bbe3caa5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f89cce8bbe3caa5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f89cce8bbe3caa5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f89cce8bbe3caa5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f89cce8bbe3caa5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f89cce8bbe3caa5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f89cce8bbe3caa5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f89cce8bbe3caa5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f89cce8bbe3caa5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f89cce8bbe3caa5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f89cce8bbe3caa5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f89cce8bbe3caa5)]
    fn reference_7f89cce8bbe3caa5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f89cce8bbe3caa5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c3004f5d1efcfd70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C3004F5D1EFCFD70,
        GROUP_NAME,
        "count_dotnet_version_d_d_2_c3004f5d1efcfd70"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c3004f5d1efcfd70)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c3004f5d1efcfd70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c3004f5d1efcfd70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c3004f5d1efcfd70)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c3004f5d1efcfd70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c3004f5d1efcfd70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c3004f5d1efcfd70)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c3004f5d1efcfd70)]
    #[bench::space_run(args = (8usize), setup = setup_native_c3004f5d1efcfd70)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c3004f5d1efcfd70)]
    #[bench::alternating(args = (10usize), setup = setup_native_c3004f5d1efcfd70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c3004f5d1efcfd70)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c3004f5d1efcfd70)]
    fn native_c3004f5d1efcfd70(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c3004f5d1efcfd70"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3004f5d1efcfd70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3004F5D1EFCFD70,
        GROUP_NAME,
        "count_rust_version_d_d_2_c3004f5d1efcfd70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3004f5d1efcfd70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3004f5d1efcfd70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3004f5d1efcfd70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3004f5d1efcfd70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3004f5d1efcfd70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3004f5d1efcfd70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3004f5d1efcfd70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3004f5d1efcfd70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3004f5d1efcfd70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3004f5d1efcfd70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3004f5d1efcfd70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3004f5d1efcfd70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3004f5d1efcfd70)]
    fn rust_c3004f5d1efcfd70(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3004f5d1efcfd70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3004f5d1efcfd70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3004F5D1EFCFD70,
        GROUP_NAME,
        "count_rust_version_d_d_2_c3004f5d1efcfd70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3004f5d1efcfd70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3004f5d1efcfd70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3004f5d1efcfd70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3004f5d1efcfd70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3004f5d1efcfd70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3004f5d1efcfd70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3004f5d1efcfd70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3004f5d1efcfd70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3004f5d1efcfd70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3004f5d1efcfd70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3004f5d1efcfd70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3004f5d1efcfd70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3004f5d1efcfd70)]
    fn reference_c3004f5d1efcfd70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3004f5d1efcfd70"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5a3063e9eeedcf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5A3063E9EEEDCF9,
        GROUP_NAME,
        "count_dotnet_version_d_s_s_c5a3063e9eeedcf9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5a3063e9eeedcf9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5a3063e9eeedcf9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5a3063e9eeedcf9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5a3063e9eeedcf9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5a3063e9eeedcf9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5a3063e9eeedcf9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5a3063e9eeedcf9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5a3063e9eeedcf9)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5a3063e9eeedcf9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5a3063e9eeedcf9)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5a3063e9eeedcf9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5a3063e9eeedcf9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5a3063e9eeedcf9)]
    fn native_c5a3063e9eeedcf9(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5a3063e9eeedcf9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5a3063e9eeedcf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5A3063E9EEEDCF9,
        GROUP_NAME,
        "count_rust_version_d_s_s_c5a3063e9eeedcf9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5a3063e9eeedcf9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5a3063e9eeedcf9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5a3063e9eeedcf9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5a3063e9eeedcf9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5a3063e9eeedcf9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5a3063e9eeedcf9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5a3063e9eeedcf9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5a3063e9eeedcf9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5a3063e9eeedcf9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5a3063e9eeedcf9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5a3063e9eeedcf9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5a3063e9eeedcf9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5a3063e9eeedcf9)]
    fn rust_c5a3063e9eeedcf9(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5a3063e9eeedcf9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5a3063e9eeedcf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5A3063E9EEEDCF9,
        GROUP_NAME,
        "count_rust_version_d_s_s_c5a3063e9eeedcf9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5a3063e9eeedcf9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5a3063e9eeedcf9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5a3063e9eeedcf9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5a3063e9eeedcf9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5a3063e9eeedcf9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5a3063e9eeedcf9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5a3063e9eeedcf9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5a3063e9eeedcf9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5a3063e9eeedcf9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5a3063e9eeedcf9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5a3063e9eeedcf9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5a3063e9eeedcf9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5a3063e9eeedcf9)]
    fn reference_c5a3063e9eeedcf9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5a3063e9eeedcf9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bda4d6b9b205349f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BDA4D6B9B205349F,
        GROUP_NAME,
        "count_dotnet_schema_https_accountname_s_bda4d6b9b205349f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bda4d6b9b205349f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bda4d6b9b205349f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bda4d6b9b205349f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bda4d6b9b205349f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bda4d6b9b205349f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bda4d6b9b205349f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bda4d6b9b205349f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bda4d6b9b205349f)]
    #[bench::space_run(args = (8usize), setup = setup_native_bda4d6b9b205349f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bda4d6b9b205349f)]
    #[bench::alternating(args = (10usize), setup = setup_native_bda4d6b9b205349f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bda4d6b9b205349f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bda4d6b9b205349f)]
    fn native_bda4d6b9b205349f(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bda4d6b9b205349f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bda4d6b9b205349f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDA4D6B9B205349F,
        GROUP_NAME,
        "count_rust_schema_https_accountname_s_bda4d6b9b205349f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bda4d6b9b205349f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bda4d6b9b205349f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bda4d6b9b205349f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bda4d6b9b205349f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bda4d6b9b205349f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bda4d6b9b205349f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bda4d6b9b205349f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bda4d6b9b205349f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bda4d6b9b205349f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bda4d6b9b205349f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bda4d6b9b205349f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bda4d6b9b205349f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bda4d6b9b205349f)]
    fn rust_bda4d6b9b205349f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bda4d6b9b205349f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bda4d6b9b205349f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDA4D6B9B205349F,
        GROUP_NAME,
        "count_rust_schema_https_accountname_s_bda4d6b9b205349f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bda4d6b9b205349f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bda4d6b9b205349f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bda4d6b9b205349f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bda4d6b9b205349f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bda4d6b9b205349f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bda4d6b9b205349f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bda4d6b9b205349f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bda4d6b9b205349f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bda4d6b9b205349f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bda4d6b9b205349f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bda4d6b9b205349f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bda4d6b9b205349f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bda4d6b9b205349f)]
    fn reference_bda4d6b9b205349f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bda4d6b9b205349f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b08a29d52c0e9fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B08A29D52C0E9FC,
        GROUP_NAME,
        "count_dotnet_schema_abfss_filesystem_s_1b08a29d52c0e9fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b08a29d52c0e9fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b08a29d52c0e9fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b08a29d52c0e9fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b08a29d52c0e9fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b08a29d52c0e9fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b08a29d52c0e9fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b08a29d52c0e9fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b08a29d52c0e9fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b08a29d52c0e9fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b08a29d52c0e9fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b08a29d52c0e9fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b08a29d52c0e9fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b08a29d52c0e9fc)]
    fn native_1b08a29d52c0e9fc(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b08a29d52c0e9fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b08a29d52c0e9fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B08A29D52C0E9FC,
        GROUP_NAME,
        "count_rust_schema_abfss_filesystem_s_1b08a29d52c0e9fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b08a29d52c0e9fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b08a29d52c0e9fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b08a29d52c0e9fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b08a29d52c0e9fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b08a29d52c0e9fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b08a29d52c0e9fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b08a29d52c0e9fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b08a29d52c0e9fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b08a29d52c0e9fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b08a29d52c0e9fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b08a29d52c0e9fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b08a29d52c0e9fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b08a29d52c0e9fc)]
    fn rust_1b08a29d52c0e9fc(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b08a29d52c0e9fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b08a29d52c0e9fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B08A29D52C0E9FC,
        GROUP_NAME,
        "count_rust_schema_abfss_filesystem_s_1b08a29d52c0e9fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b08a29d52c0e9fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b08a29d52c0e9fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b08a29d52c0e9fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b08a29d52c0e9fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b08a29d52c0e9fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b08a29d52c0e9fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b08a29d52c0e9fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b08a29d52c0e9fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b08a29d52c0e9fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b08a29d52c0e9fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b08a29d52c0e9fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b08a29d52c0e9fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b08a29d52c0e9fc)]
    fn reference_1b08a29d52c0e9fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b08a29d52c0e9fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_445bb2020e30a5aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_445BB2020E30A5AA,
        GROUP_NAME,
        "count_dotnet_0_1_9_d_445bb2020e30a5aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_445bb2020e30a5aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_445bb2020e30a5aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_445bb2020e30a5aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_445bb2020e30a5aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_445bb2020e30a5aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_445bb2020e30a5aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_445bb2020e30a5aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_445bb2020e30a5aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_445bb2020e30a5aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_445bb2020e30a5aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_445bb2020e30a5aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_445bb2020e30a5aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_445bb2020e30a5aa)]
    fn native_445bb2020e30a5aa(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_445bb2020e30a5aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_445bb2020e30a5aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_445BB2020E30A5AA,
        GROUP_NAME,
        "count_rust_0_1_9_d_445bb2020e30a5aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_445bb2020e30a5aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_445bb2020e30a5aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_445bb2020e30a5aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_445bb2020e30a5aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_445bb2020e30a5aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_445bb2020e30a5aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_445bb2020e30a5aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_445bb2020e30a5aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_445bb2020e30a5aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_445bb2020e30a5aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_445bb2020e30a5aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_445bb2020e30a5aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_445bb2020e30a5aa)]
    fn rust_445bb2020e30a5aa(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_445bb2020e30a5aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_445bb2020e30a5aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_445BB2020E30A5AA,
        GROUP_NAME,
        "count_rust_0_1_9_d_445bb2020e30a5aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_445bb2020e30a5aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_445bb2020e30a5aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_445bb2020e30a5aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_445bb2020e30a5aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_445bb2020e30a5aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_445bb2020e30a5aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_445bb2020e30a5aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_445bb2020e30a5aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_445bb2020e30a5aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_445bb2020e30a5aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_445bb2020e30a5aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_445bb2020e30a5aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_445bb2020e30a5aa)]
    fn reference_445bb2020e30a5aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_445bb2020e30a5aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a34612ba36acb5b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A34612BA36ACB5B9,
        GROUP_NAME,
        "count_dotnet_type_r_s_m_a34612ba36acb5b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a34612ba36acb5b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a34612ba36acb5b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a34612ba36acb5b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a34612ba36acb5b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a34612ba36acb5b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a34612ba36acb5b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a34612ba36acb5b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a34612ba36acb5b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_a34612ba36acb5b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a34612ba36acb5b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_a34612ba36acb5b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a34612ba36acb5b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a34612ba36acb5b9)]
    fn native_a34612ba36acb5b9(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a34612ba36acb5b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a34612ba36acb5b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A34612BA36ACB5B9,
        GROUP_NAME,
        "count_rust_type_r_s_m_a34612ba36acb5b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a34612ba36acb5b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a34612ba36acb5b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a34612ba36acb5b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a34612ba36acb5b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a34612ba36acb5b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a34612ba36acb5b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a34612ba36acb5b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a34612ba36acb5b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a34612ba36acb5b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a34612ba36acb5b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a34612ba36acb5b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a34612ba36acb5b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a34612ba36acb5b9)]
    fn rust_a34612ba36acb5b9(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a34612ba36acb5b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a34612ba36acb5b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A34612BA36ACB5B9,
        GROUP_NAME,
        "count_rust_type_r_s_m_a34612ba36acb5b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a34612ba36acb5b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a34612ba36acb5b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a34612ba36acb5b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a34612ba36acb5b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a34612ba36acb5b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a34612ba36acb5b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a34612ba36acb5b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a34612ba36acb5b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a34612ba36acb5b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a34612ba36acb5b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a34612ba36acb5b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a34612ba36acb5b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a34612ba36acb5b9)]
    fn reference_a34612ba36acb5b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a34612ba36acb5b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4f2b72769ff02256(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4F2B72769FF02256,
        GROUP_NAME,
        "count_dotnet_type_r_s_m_4f2b72769ff02256"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4f2b72769ff02256)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4f2b72769ff02256)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4f2b72769ff02256)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4f2b72769ff02256)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4f2b72769ff02256)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4f2b72769ff02256)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4f2b72769ff02256)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4f2b72769ff02256)]
    #[bench::space_run(args = (8usize), setup = setup_native_4f2b72769ff02256)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4f2b72769ff02256)]
    #[bench::alternating(args = (10usize), setup = setup_native_4f2b72769ff02256)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4f2b72769ff02256)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4f2b72769ff02256)]
    fn native_4f2b72769ff02256(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4f2b72769ff02256"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f2b72769ff02256(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F2B72769FF02256,
        GROUP_NAME,
        "count_rust_type_r_s_m_4f2b72769ff02256"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f2b72769ff02256)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f2b72769ff02256)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f2b72769ff02256)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f2b72769ff02256)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f2b72769ff02256)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f2b72769ff02256)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f2b72769ff02256)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f2b72769ff02256)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f2b72769ff02256)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f2b72769ff02256)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f2b72769ff02256)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f2b72769ff02256)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f2b72769ff02256)]
    fn rust_4f2b72769ff02256(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f2b72769ff02256"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f2b72769ff02256(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F2B72769FF02256,
        GROUP_NAME,
        "count_rust_type_r_s_m_4f2b72769ff02256"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f2b72769ff02256)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f2b72769ff02256)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f2b72769ff02256)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f2b72769ff02256)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f2b72769ff02256)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f2b72769ff02256)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f2b72769ff02256)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f2b72769ff02256)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f2b72769ff02256)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f2b72769ff02256)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f2b72769ff02256)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f2b72769ff02256)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f2b72769ff02256)]
    fn reference_4f2b72769ff02256(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f2b72769ff02256"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb37980fb313de07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EB37980FB313DE07,
        GROUP_NAME,
        "count_dotnet_seriesname_s_seriesyear_0_eb37980fb313de07"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eb37980fb313de07)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb37980fb313de07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb37980fb313de07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb37980fb313de07)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb37980fb313de07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb37980fb313de07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb37980fb313de07)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb37980fb313de07)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb37980fb313de07)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb37980fb313de07)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb37980fb313de07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb37980fb313de07)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb37980fb313de07)]
    fn native_eb37980fb313de07(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb37980fb313de07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb37980fb313de07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB37980FB313DE07,
        GROUP_NAME,
        "count_rust_seriesname_s_seriesyear_0_eb37980fb313de07"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb37980fb313de07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb37980fb313de07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb37980fb313de07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb37980fb313de07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb37980fb313de07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb37980fb313de07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb37980fb313de07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb37980fb313de07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb37980fb313de07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb37980fb313de07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb37980fb313de07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb37980fb313de07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb37980fb313de07)]
    fn rust_eb37980fb313de07(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb37980fb313de07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb37980fb313de07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB37980FB313DE07,
        GROUP_NAME,
        "count_rust_seriesname_s_seriesyear_0_eb37980fb313de07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb37980fb313de07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb37980fb313de07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb37980fb313de07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb37980fb313de07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb37980fb313de07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb37980fb313de07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb37980fb313de07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb37980fb313de07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb37980fb313de07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb37980fb313de07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb37980fb313de07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb37980fb313de07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb37980fb313de07)]
    fn reference_eb37980fb313de07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb37980fb313de07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf80febf560deb08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BF80FEBF560DEB08,
        GROUP_NAME,
        "count_dotnet_name_sv_volume_0_bf80febf560deb08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bf80febf560deb08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf80febf560deb08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf80febf560deb08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf80febf560deb08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf80febf560deb08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf80febf560deb08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf80febf560deb08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf80febf560deb08)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf80febf560deb08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf80febf560deb08)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf80febf560deb08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf80febf560deb08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf80febf560deb08)]
    fn native_bf80febf560deb08(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf80febf560deb08"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf80febf560deb08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF80FEBF560DEB08,
        GROUP_NAME,
        "count_rust_name_sv_volume_0_bf80febf560deb08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf80febf560deb08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf80febf560deb08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf80febf560deb08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf80febf560deb08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf80febf560deb08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf80febf560deb08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf80febf560deb08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf80febf560deb08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf80febf560deb08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf80febf560deb08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf80febf560deb08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf80febf560deb08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf80febf560deb08)]
    fn rust_bf80febf560deb08(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf80febf560deb08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf80febf560deb08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF80FEBF560DEB08,
        GROUP_NAME,
        "count_rust_name_sv_volume_0_bf80febf560deb08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf80febf560deb08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf80febf560deb08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf80febf560deb08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf80febf560deb08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf80febf560deb08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf80febf560deb08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf80febf560deb08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf80febf560deb08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf80febf560deb08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf80febf560deb08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf80febf560deb08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf80febf560deb08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf80febf560deb08)]
    fn reference_bf80febf560deb08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf80febf560deb08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_036ec9d9010ed2ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_036EC9D9010ED2AC,
        GROUP_NAME,
        "count_dotnet_name_s_seriesname_s_036ec9d9010ed2ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_036ec9d9010ed2ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_036ec9d9010ed2ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_036ec9d9010ed2ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_036ec9d9010ed2ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_036ec9d9010ed2ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_036ec9d9010ed2ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_036ec9d9010ed2ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_036ec9d9010ed2ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_036ec9d9010ed2ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_036ec9d9010ed2ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_036ec9d9010ed2ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_036ec9d9010ed2ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_036ec9d9010ed2ac)]
    fn native_036ec9d9010ed2ac(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_036ec9d9010ed2ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_036ec9d9010ed2ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_036EC9D9010ED2AC,
        GROUP_NAME,
        "count_rust_name_s_seriesname_s_036ec9d9010ed2ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_036ec9d9010ed2ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_036ec9d9010ed2ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_036ec9d9010ed2ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_036ec9d9010ed2ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_036ec9d9010ed2ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_036ec9d9010ed2ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_036ec9d9010ed2ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_036ec9d9010ed2ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_036ec9d9010ed2ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_036ec9d9010ed2ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_036ec9d9010ed2ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_036ec9d9010ed2ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_036ec9d9010ed2ac)]
    fn rust_036ec9d9010ed2ac(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_036ec9d9010ed2ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_036ec9d9010ed2ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_036EC9D9010ED2AC,
        GROUP_NAME,
        "count_rust_name_s_seriesname_s_036ec9d9010ed2ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_036ec9d9010ed2ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_036ec9d9010ed2ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_036ec9d9010ed2ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_036ec9d9010ed2ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_036ec9d9010ed2ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_036ec9d9010ed2ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_036ec9d9010ed2ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_036ec9d9010ed2ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_036ec9d9010ed2ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_036ec9d9010ed2ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_036ec9d9010ed2ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_036ec9d9010ed2ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_036ec9d9010ed2ac)]
    fn reference_036ec9d9010ed2ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_036ec9d9010ed2ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_37c962ecf49ca89c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_37C962ECF49CA89C,
        GROUP_NAME,
        "count_dotnet_0_9a_f_0_37c962ecf49ca89c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_37c962ecf49ca89c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_37c962ecf49ca89c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_37c962ecf49ca89c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_37c962ecf49ca89c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_37c962ecf49ca89c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_37c962ecf49ca89c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_37c962ecf49ca89c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_37c962ecf49ca89c)]
    #[bench::space_run(args = (8usize), setup = setup_native_37c962ecf49ca89c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_37c962ecf49ca89c)]
    #[bench::alternating(args = (10usize), setup = setup_native_37c962ecf49ca89c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_37c962ecf49ca89c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_37c962ecf49ca89c)]
    fn native_37c962ecf49ca89c(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_37c962ecf49ca89c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37c962ecf49ca89c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37C962ECF49CA89C,
        GROUP_NAME,
        "count_rust_0_9a_f_0_37c962ecf49ca89c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37c962ecf49ca89c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37c962ecf49ca89c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37c962ecf49ca89c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37c962ecf49ca89c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37c962ecf49ca89c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37c962ecf49ca89c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37c962ecf49ca89c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37c962ecf49ca89c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37c962ecf49ca89c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37c962ecf49ca89c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37c962ecf49ca89c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37c962ecf49ca89c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37c962ecf49ca89c)]
    fn rust_37c962ecf49ca89c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37c962ecf49ca89c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37c962ecf49ca89c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37C962ECF49CA89C,
        GROUP_NAME,
        "count_rust_0_9a_f_0_37c962ecf49ca89c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37c962ecf49ca89c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37c962ecf49ca89c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37c962ecf49ca89c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37c962ecf49ca89c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37c962ecf49ca89c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37c962ecf49ca89c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37c962ecf49ca89c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37c962ecf49ca89c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37c962ecf49ca89c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37c962ecf49ca89c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37c962ecf49ca89c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37c962ecf49ca89c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37c962ecf49ca89c)]
    fn reference_37c962ecf49ca89c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37c962ecf49ca89c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_364f7fbe91bc1607(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_364F7FBE91BC1607,
        GROUP_NAME,
        "count_dotnet_index_0_9_0_364f7fbe91bc1607"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_364f7fbe91bc1607)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_364f7fbe91bc1607)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_364f7fbe91bc1607)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_364f7fbe91bc1607)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_364f7fbe91bc1607)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_364f7fbe91bc1607)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_364f7fbe91bc1607)]
    #[bench::zero_run(args = (7usize), setup = setup_native_364f7fbe91bc1607)]
    #[bench::space_run(args = (8usize), setup = setup_native_364f7fbe91bc1607)]
    #[bench::newline_run(args = (9usize), setup = setup_native_364f7fbe91bc1607)]
    #[bench::alternating(args = (10usize), setup = setup_native_364f7fbe91bc1607)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_364f7fbe91bc1607)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_364f7fbe91bc1607)]
    fn native_364f7fbe91bc1607(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_364f7fbe91bc1607"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_364f7fbe91bc1607(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_364F7FBE91BC1607,
        GROUP_NAME,
        "count_rust_index_0_9_0_364f7fbe91bc1607"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_364f7fbe91bc1607)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_364f7fbe91bc1607)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_364f7fbe91bc1607)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_364f7fbe91bc1607)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_364f7fbe91bc1607)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_364f7fbe91bc1607)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_364f7fbe91bc1607)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_364f7fbe91bc1607)]
    #[bench::space_run(args = (8usize), setup = setup_rust_364f7fbe91bc1607)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_364f7fbe91bc1607)]
    #[bench::alternating(args = (10usize), setup = setup_rust_364f7fbe91bc1607)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_364f7fbe91bc1607)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_364f7fbe91bc1607)]
    fn rust_364f7fbe91bc1607(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_364f7fbe91bc1607"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_364f7fbe91bc1607(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_364F7FBE91BC1607,
        GROUP_NAME,
        "count_rust_index_0_9_0_364f7fbe91bc1607"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_364f7fbe91bc1607)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_364f7fbe91bc1607)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_364f7fbe91bc1607)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_364f7fbe91bc1607)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_364f7fbe91bc1607)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_364f7fbe91bc1607)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_364f7fbe91bc1607)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_364f7fbe91bc1607)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_364f7fbe91bc1607)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_364f7fbe91bc1607)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_364f7fbe91bc1607)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_364f7fbe91bc1607)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_364f7fbe91bc1607)]
    fn reference_364f7fbe91bc1607(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_364f7fbe91bc1607"
        );
        std::hint::black_box(result)
    }
    fn setup_native_490b58d7a30820b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_490B58D7A30820B0,
        GROUP_NAME,
        "count_dotnet_major_d_minor_d_490b58d7a30820b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_490b58d7a30820b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_490b58d7a30820b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_490b58d7a30820b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_490b58d7a30820b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_490b58d7a30820b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_490b58d7a30820b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_490b58d7a30820b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_490b58d7a30820b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_490b58d7a30820b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_490b58d7a30820b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_490b58d7a30820b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_490b58d7a30820b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_490b58d7a30820b0)]
    fn native_490b58d7a30820b0(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_490b58d7a30820b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_490b58d7a30820b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_490B58D7A30820B0,
        GROUP_NAME,
        "count_rust_major_d_minor_d_490b58d7a30820b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_490b58d7a30820b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_490b58d7a30820b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_490b58d7a30820b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_490b58d7a30820b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_490b58d7a30820b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_490b58d7a30820b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_490b58d7a30820b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_490b58d7a30820b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_490b58d7a30820b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_490b58d7a30820b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_490b58d7a30820b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_490b58d7a30820b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_490b58d7a30820b0)]
    fn rust_490b58d7a30820b0(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_490b58d7a30820b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_490b58d7a30820b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_490B58D7A30820B0,
        GROUP_NAME,
        "count_rust_major_d_minor_d_490b58d7a30820b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_490b58d7a30820b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_490b58d7a30820b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_490b58d7a30820b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_490b58d7a30820b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_490b58d7a30820b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_490b58d7a30820b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_490b58d7a30820b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_490b58d7a30820b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_490b58d7a30820b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_490b58d7a30820b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_490b58d7a30820b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_490b58d7a30820b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_490b58d7a30820b0)]
    fn reference_490b58d7a30820b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_490b58d7a30820b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5d837c055777f5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F5D837C055777F5F,
        GROUP_NAME,
        "count_dotnet_w_w_w_2_f5d837c055777f5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f5d837c055777f5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5d837c055777f5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5d837c055777f5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5d837c055777f5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5d837c055777f5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5d837c055777f5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5d837c055777f5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5d837c055777f5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5d837c055777f5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5d837c055777f5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5d837c055777f5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5d837c055777f5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5d837c055777f5f)]
    fn native_f5d837c055777f5f(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5d837c055777f5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5d837c055777f5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5D837C055777F5F,
        GROUP_NAME,
        "count_rust_w_w_w_2_f5d837c055777f5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5d837c055777f5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5d837c055777f5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5d837c055777f5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5d837c055777f5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5d837c055777f5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5d837c055777f5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5d837c055777f5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5d837c055777f5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5d837c055777f5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5d837c055777f5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5d837c055777f5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5d837c055777f5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5d837c055777f5f)]
    fn rust_f5d837c055777f5f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5d837c055777f5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5d837c055777f5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5D837C055777F5F,
        GROUP_NAME,
        "count_rust_w_w_w_2_f5d837c055777f5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5d837c055777f5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5d837c055777f5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5d837c055777f5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5d837c055777f5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5d837c055777f5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5d837c055777f5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5d837c055777f5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5d837c055777f5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5d837c055777f5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5d837c055777f5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5d837c055777f5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5d837c055777f5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5d837c055777f5f)]
    fn reference_f5d837c055777f5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5d837c055777f5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1c674e2cd3bd2d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1C674E2CD3BD2D4,
        GROUP_NAME,
        "count_dotnet_headerlevel_t_toctitle_t_a1c674e2cd3bd2d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1c674e2cd3bd2d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1c674e2cd3bd2d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1c674e2cd3bd2d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1c674e2cd3bd2d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1c674e2cd3bd2d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1c674e2cd3bd2d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1c674e2cd3bd2d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1c674e2cd3bd2d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1c674e2cd3bd2d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1c674e2cd3bd2d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1c674e2cd3bd2d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1c674e2cd3bd2d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1c674e2cd3bd2d4)]
    fn native_a1c674e2cd3bd2d4(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1c674e2cd3bd2d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1c674e2cd3bd2d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1C674E2CD3BD2D4,
        GROUP_NAME,
        "count_rust_headerlevel_t_toctitle_t_a1c674e2cd3bd2d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1c674e2cd3bd2d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1c674e2cd3bd2d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1c674e2cd3bd2d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1c674e2cd3bd2d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1c674e2cd3bd2d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1c674e2cd3bd2d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1c674e2cd3bd2d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1c674e2cd3bd2d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1c674e2cd3bd2d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1c674e2cd3bd2d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1c674e2cd3bd2d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1c674e2cd3bd2d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1c674e2cd3bd2d4)]
    fn rust_a1c674e2cd3bd2d4(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1c674e2cd3bd2d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1c674e2cd3bd2d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1C674E2CD3BD2D4,
        GROUP_NAME,
        "count_rust_headerlevel_t_toctitle_t_a1c674e2cd3bd2d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1c674e2cd3bd2d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1c674e2cd3bd2d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1c674e2cd3bd2d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1c674e2cd3bd2d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1c674e2cd3bd2d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1c674e2cd3bd2d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1c674e2cd3bd2d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1c674e2cd3bd2d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1c674e2cd3bd2d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1c674e2cd3bd2d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1c674e2cd3bd2d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1c674e2cd3bd2d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1c674e2cd3bd2d4)]
    fn reference_a1c674e2cd3bd2d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1c674e2cd3bd2d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2b0ae16433884af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2B0AE16433884AF,
        GROUP_NAME,
        "count_dotnet_headerlevel_t_toctitle_tocli_e2b0ae16433884af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2b0ae16433884af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2b0ae16433884af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2b0ae16433884af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2b0ae16433884af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2b0ae16433884af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2b0ae16433884af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2b0ae16433884af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2b0ae16433884af)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2b0ae16433884af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2b0ae16433884af)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2b0ae16433884af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2b0ae16433884af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2b0ae16433884af)]
    fn native_e2b0ae16433884af(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2b0ae16433884af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2b0ae16433884af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2B0AE16433884AF,
        GROUP_NAME,
        "count_rust_headerlevel_t_toctitle_tocli_e2b0ae16433884af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2b0ae16433884af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2b0ae16433884af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2b0ae16433884af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2b0ae16433884af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2b0ae16433884af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2b0ae16433884af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2b0ae16433884af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2b0ae16433884af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2b0ae16433884af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2b0ae16433884af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2b0ae16433884af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2b0ae16433884af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2b0ae16433884af)]
    fn rust_e2b0ae16433884af(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2b0ae16433884af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2b0ae16433884af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2B0AE16433884AF,
        GROUP_NAME,
        "count_rust_headerlevel_t_toctitle_tocli_e2b0ae16433884af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2b0ae16433884af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2b0ae16433884af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2b0ae16433884af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2b0ae16433884af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2b0ae16433884af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2b0ae16433884af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2b0ae16433884af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2b0ae16433884af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2b0ae16433884af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2b0ae16433884af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2b0ae16433884af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2b0ae16433884af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2b0ae16433884af)]
    fn reference_e2b0ae16433884af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2b0ae16433884af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8facf282287b72c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FACF282287B72C9,
        GROUP_NAME,
        "count_dotnet_0_9_3_a_8facf282287b72c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8facf282287b72c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8facf282287b72c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8facf282287b72c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8facf282287b72c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8facf282287b72c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8facf282287b72c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8facf282287b72c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8facf282287b72c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_8facf282287b72c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8facf282287b72c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_8facf282287b72c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8facf282287b72c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8facf282287b72c9)]
    fn native_8facf282287b72c9(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8facf282287b72c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8facf282287b72c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FACF282287B72C9,
        GROUP_NAME,
        "count_rust_0_9_3_a_8facf282287b72c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8facf282287b72c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8facf282287b72c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8facf282287b72c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8facf282287b72c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8facf282287b72c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8facf282287b72c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8facf282287b72c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8facf282287b72c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8facf282287b72c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8facf282287b72c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8facf282287b72c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8facf282287b72c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8facf282287b72c9)]
    fn rust_8facf282287b72c9(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8facf282287b72c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8facf282287b72c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FACF282287B72C9,
        GROUP_NAME,
        "count_rust_0_9_3_a_8facf282287b72c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8facf282287b72c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8facf282287b72c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8facf282287b72c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8facf282287b72c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8facf282287b72c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8facf282287b72c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8facf282287b72c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8facf282287b72c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8facf282287b72c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8facf282287b72c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8facf282287b72c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8facf282287b72c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8facf282287b72c9)]
    fn reference_8facf282287b72c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8facf282287b72c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a6b927847e89dc3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A6B927847E89DC3D,
        GROUP_NAME,
        "count_dotnet_name_version_version_culture_a6b927847e89dc3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a6b927847e89dc3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a6b927847e89dc3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a6b927847e89dc3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a6b927847e89dc3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a6b927847e89dc3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a6b927847e89dc3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a6b927847e89dc3d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a6b927847e89dc3d)]
    #[bench::space_run(args = (8usize), setup = setup_native_a6b927847e89dc3d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a6b927847e89dc3d)]
    #[bench::alternating(args = (10usize), setup = setup_native_a6b927847e89dc3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a6b927847e89dc3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a6b927847e89dc3d)]
    fn native_a6b927847e89dc3d(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a6b927847e89dc3d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6b927847e89dc3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6B927847E89DC3D,
        GROUP_NAME,
        "count_rust_name_version_version_culture_a6b927847e89dc3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6b927847e89dc3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6b927847e89dc3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6b927847e89dc3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6b927847e89dc3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6b927847e89dc3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6b927847e89dc3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6b927847e89dc3d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6b927847e89dc3d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6b927847e89dc3d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6b927847e89dc3d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6b927847e89dc3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6b927847e89dc3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6b927847e89dc3d)]
    fn rust_a6b927847e89dc3d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6b927847e89dc3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6b927847e89dc3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6B927847E89DC3D,
        GROUP_NAME,
        "count_rust_name_version_version_culture_a6b927847e89dc3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6b927847e89dc3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6b927847e89dc3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6b927847e89dc3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6b927847e89dc3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6b927847e89dc3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6b927847e89dc3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6b927847e89dc3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6b927847e89dc3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6b927847e89dc3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6b927847e89dc3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6b927847e89dc3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6b927847e89dc3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6b927847e89dc3d)]
    fn reference_a6b927847e89dc3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6b927847e89dc3d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5af0c0d0c6dc656e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5AF0C0D0C6DC656E,
        GROUP_NAME,
        "count_dotnet_kind_w_entity_w_5af0c0d0c6dc656e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5af0c0d0c6dc656e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5af0c0d0c6dc656e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5af0c0d0c6dc656e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5af0c0d0c6dc656e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5af0c0d0c6dc656e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5af0c0d0c6dc656e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5af0c0d0c6dc656e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5af0c0d0c6dc656e)]
    #[bench::space_run(args = (8usize), setup = setup_native_5af0c0d0c6dc656e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5af0c0d0c6dc656e)]
    #[bench::alternating(args = (10usize), setup = setup_native_5af0c0d0c6dc656e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5af0c0d0c6dc656e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5af0c0d0c6dc656e)]
    fn native_5af0c0d0c6dc656e(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5af0c0d0c6dc656e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5af0c0d0c6dc656e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5AF0C0D0C6DC656E,
        GROUP_NAME,
        "count_rust_kind_w_entity_w_5af0c0d0c6dc656e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5af0c0d0c6dc656e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5af0c0d0c6dc656e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5af0c0d0c6dc656e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5af0c0d0c6dc656e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5af0c0d0c6dc656e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5af0c0d0c6dc656e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5af0c0d0c6dc656e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5af0c0d0c6dc656e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5af0c0d0c6dc656e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5af0c0d0c6dc656e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5af0c0d0c6dc656e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5af0c0d0c6dc656e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5af0c0d0c6dc656e)]
    fn rust_5af0c0d0c6dc656e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5af0c0d0c6dc656e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5af0c0d0c6dc656e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AF0C0D0C6DC656E,
        GROUP_NAME,
        "count_rust_kind_w_entity_w_5af0c0d0c6dc656e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5af0c0d0c6dc656e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5af0c0d0c6dc656e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5af0c0d0c6dc656e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5af0c0d0c6dc656e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5af0c0d0c6dc656e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5af0c0d0c6dc656e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5af0c0d0c6dc656e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5af0c0d0c6dc656e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5af0c0d0c6dc656e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5af0c0d0c6dc656e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5af0c0d0c6dc656e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5af0c0d0c6dc656e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5af0c0d0c6dc656e)]
    fn reference_5af0c0d0c6dc656e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5af0c0d0c6dc656e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e4ad153f875472a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E4AD153F875472A,
        GROUP_NAME,
        "count_dotnet_d_d_d_8e4ad153f875472a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e4ad153f875472a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e4ad153f875472a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e4ad153f875472a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e4ad153f875472a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e4ad153f875472a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e4ad153f875472a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e4ad153f875472a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e4ad153f875472a)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e4ad153f875472a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e4ad153f875472a)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e4ad153f875472a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e4ad153f875472a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e4ad153f875472a)]
    fn native_8e4ad153f875472a(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e4ad153f875472a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e4ad153f875472a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8E4AD153F875472A, GROUP_NAME, "count_rust_d_d_d_8e4ad153f875472a")]
    #[bench::empty(args = (0usize), setup = setup_rust_8e4ad153f875472a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e4ad153f875472a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e4ad153f875472a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e4ad153f875472a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e4ad153f875472a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e4ad153f875472a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e4ad153f875472a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e4ad153f875472a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e4ad153f875472a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e4ad153f875472a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e4ad153f875472a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e4ad153f875472a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e4ad153f875472a)]
    fn rust_8e4ad153f875472a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e4ad153f875472a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e4ad153f875472a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E4AD153F875472A,
        GROUP_NAME,
        "count_rust_d_d_d_8e4ad153f875472a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e4ad153f875472a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e4ad153f875472a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e4ad153f875472a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e4ad153f875472a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e4ad153f875472a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e4ad153f875472a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e4ad153f875472a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e4ad153f875472a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e4ad153f875472a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e4ad153f875472a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e4ad153f875472a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e4ad153f875472a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e4ad153f875472a)]
    fn reference_8e4ad153f875472a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e4ad153f875472a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e8b9169862ced1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E8B9169862CED1C,
        GROUP_NAME,
        "count_dotnet_flag_name_sep_value_0e8b9169862ced1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e8b9169862ced1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e8b9169862ced1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e8b9169862ced1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e8b9169862ced1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e8b9169862ced1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e8b9169862ced1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e8b9169862ced1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e8b9169862ced1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e8b9169862ced1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e8b9169862ced1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e8b9169862ced1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e8b9169862ced1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e8b9169862ced1c)]
    fn native_0e8b9169862ced1c(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e8b9169862ced1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e8b9169862ced1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E8B9169862CED1C,
        GROUP_NAME,
        "count_rust_flag_name_sep_value_0e8b9169862ced1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e8b9169862ced1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e8b9169862ced1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e8b9169862ced1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e8b9169862ced1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e8b9169862ced1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e8b9169862ced1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e8b9169862ced1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e8b9169862ced1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e8b9169862ced1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e8b9169862ced1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e8b9169862ced1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e8b9169862ced1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e8b9169862ced1c)]
    fn rust_0e8b9169862ced1c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e8b9169862ced1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e8b9169862ced1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E8B9169862CED1C,
        GROUP_NAME,
        "count_rust_flag_name_sep_value_0e8b9169862ced1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e8b9169862ced1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e8b9169862ced1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e8b9169862ced1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e8b9169862ced1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e8b9169862ced1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e8b9169862ced1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e8b9169862ced1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e8b9169862ced1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e8b9169862ced1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e8b9169862ced1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e8b9169862ced1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e8b9169862ced1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e8b9169862ced1c)]
    fn reference_0e8b9169862ced1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e8b9169862ced1c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0bd444ad7cc3a0ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0BD444AD7CC3A0EF,
        GROUP_NAME,
        "count_dotnet_the_an_a_0bd444ad7cc3a0ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0bd444ad7cc3a0ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0bd444ad7cc3a0ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0bd444ad7cc3a0ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0bd444ad7cc3a0ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0bd444ad7cc3a0ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0bd444ad7cc3a0ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0bd444ad7cc3a0ef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0bd444ad7cc3a0ef)]
    #[bench::space_run(args = (8usize), setup = setup_native_0bd444ad7cc3a0ef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0bd444ad7cc3a0ef)]
    #[bench::alternating(args = (10usize), setup = setup_native_0bd444ad7cc3a0ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0bd444ad7cc3a0ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0bd444ad7cc3a0ef)]
    fn native_0bd444ad7cc3a0ef(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0bd444ad7cc3a0ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0bd444ad7cc3a0ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BD444AD7CC3A0EF,
        GROUP_NAME,
        "count_rust_the_an_a_0bd444ad7cc3a0ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0bd444ad7cc3a0ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0bd444ad7cc3a0ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0bd444ad7cc3a0ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0bd444ad7cc3a0ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0bd444ad7cc3a0ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0bd444ad7cc3a0ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0bd444ad7cc3a0ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0bd444ad7cc3a0ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0bd444ad7cc3a0ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0bd444ad7cc3a0ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0bd444ad7cc3a0ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0bd444ad7cc3a0ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0bd444ad7cc3a0ef)]
    fn rust_0bd444ad7cc3a0ef(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0bd444ad7cc3a0ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0bd444ad7cc3a0ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BD444AD7CC3A0EF,
        GROUP_NAME,
        "count_rust_the_an_a_0bd444ad7cc3a0ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0bd444ad7cc3a0ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0bd444ad7cc3a0ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0bd444ad7cc3a0ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0bd444ad7cc3a0ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0bd444ad7cc3a0ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0bd444ad7cc3a0ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0bd444ad7cc3a0ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0bd444ad7cc3a0ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0bd444ad7cc3a0ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0bd444ad7cc3a0ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0bd444ad7cc3a0ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0bd444ad7cc3a0ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0bd444ad7cc3a0ef)]
    fn reference_0bd444ad7cc3a0ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0bd444ad7cc3a0ef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7beaa6bcc26023d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A7BEAA6BCC26023D,
        GROUP_NAME,
        "count_dotnet_d_smhdwmy_a7beaa6bcc26023d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a7beaa6bcc26023d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7beaa6bcc26023d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7beaa6bcc26023d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7beaa6bcc26023d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7beaa6bcc26023d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7beaa6bcc26023d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7beaa6bcc26023d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7beaa6bcc26023d)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7beaa6bcc26023d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7beaa6bcc26023d)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7beaa6bcc26023d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7beaa6bcc26023d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7beaa6bcc26023d)]
    fn native_a7beaa6bcc26023d(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7beaa6bcc26023d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7beaa6bcc26023d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7BEAA6BCC26023D,
        GROUP_NAME,
        "count_rust_d_smhdwmy_a7beaa6bcc26023d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7beaa6bcc26023d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7beaa6bcc26023d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7beaa6bcc26023d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7beaa6bcc26023d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7beaa6bcc26023d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7beaa6bcc26023d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7beaa6bcc26023d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7beaa6bcc26023d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7beaa6bcc26023d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7beaa6bcc26023d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7beaa6bcc26023d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7beaa6bcc26023d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7beaa6bcc26023d)]
    fn rust_a7beaa6bcc26023d(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7beaa6bcc26023d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7beaa6bcc26023d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7BEAA6BCC26023D,
        GROUP_NAME,
        "count_rust_d_smhdwmy_a7beaa6bcc26023d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7beaa6bcc26023d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7beaa6bcc26023d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7beaa6bcc26023d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7beaa6bcc26023d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7beaa6bcc26023d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7beaa6bcc26023d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7beaa6bcc26023d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7beaa6bcc26023d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7beaa6bcc26023d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7beaa6bcc26023d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7beaa6bcc26023d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7beaa6bcc26023d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7beaa6bcc26023d)]
    fn reference_a7beaa6bcc26023d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7beaa6bcc26023d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a9a879587822a34f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A9A879587822A34F, GROUP_NAME, "count_dotnet_w_a9a879587822a34f")]
    #[bench::empty(args = (0usize), setup = setup_native_a9a879587822a34f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a9a879587822a34f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a9a879587822a34f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a9a879587822a34f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a9a879587822a34f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a9a879587822a34f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a9a879587822a34f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a9a879587822a34f)]
    #[bench::space_run(args = (8usize), setup = setup_native_a9a879587822a34f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a9a879587822a34f)]
    #[bench::alternating(args = (10usize), setup = setup_native_a9a879587822a34f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a9a879587822a34f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a9a879587822a34f)]
    fn native_a9a879587822a34f(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a9a879587822a34f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9a879587822a34f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A9A879587822A34F, GROUP_NAME, "count_rust_w_a9a879587822a34f")]
    #[bench::empty(args = (0usize), setup = setup_rust_a9a879587822a34f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9a879587822a34f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9a879587822a34f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9a879587822a34f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9a879587822a34f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9a879587822a34f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9a879587822a34f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9a879587822a34f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9a879587822a34f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9a879587822a34f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9a879587822a34f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9a879587822a34f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9a879587822a34f)]
    fn rust_a9a879587822a34f(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9a879587822a34f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9a879587822a34f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9A879587822A34F,
        GROUP_NAME,
        "count_rust_w_a9a879587822a34f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9a879587822a34f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9a879587822a34f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9a879587822a34f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9a879587822a34f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9a879587822a34f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9a879587822a34f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9a879587822a34f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9a879587822a34f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9a879587822a34f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9a879587822a34f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9a879587822a34f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9a879587822a34f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9a879587822a34f)]
    fn reference_a9a879587822a34f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9a879587822a34f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e1f61291ac7eef7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E1F61291AC7EEF7,
        GROUP_NAME,
        "count_dotnet_ceil_s_floor_s_7e1f61291ac7eef7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e1f61291ac7eef7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e1f61291ac7eef7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e1f61291ac7eef7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e1f61291ac7eef7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e1f61291ac7eef7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e1f61291ac7eef7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e1f61291ac7eef7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e1f61291ac7eef7)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e1f61291ac7eef7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e1f61291ac7eef7)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e1f61291ac7eef7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e1f61291ac7eef7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e1f61291ac7eef7)]
    fn native_7e1f61291ac7eef7(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e1f61291ac7eef7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e1f61291ac7eef7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E1F61291AC7EEF7,
        GROUP_NAME,
        "count_rust_ceil_s_floor_s_7e1f61291ac7eef7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e1f61291ac7eef7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e1f61291ac7eef7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e1f61291ac7eef7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e1f61291ac7eef7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e1f61291ac7eef7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e1f61291ac7eef7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e1f61291ac7eef7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e1f61291ac7eef7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e1f61291ac7eef7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e1f61291ac7eef7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e1f61291ac7eef7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e1f61291ac7eef7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e1f61291ac7eef7)]
    fn rust_7e1f61291ac7eef7(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e1f61291ac7eef7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e1f61291ac7eef7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E1F61291AC7EEF7,
        GROUP_NAME,
        "count_rust_ceil_s_floor_s_7e1f61291ac7eef7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e1f61291ac7eef7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e1f61291ac7eef7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e1f61291ac7eef7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e1f61291ac7eef7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e1f61291ac7eef7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e1f61291ac7eef7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e1f61291ac7eef7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e1f61291ac7eef7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e1f61291ac7eef7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e1f61291ac7eef7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e1f61291ac7eef7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e1f61291ac7eef7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e1f61291ac7eef7)]
    fn reference_7e1f61291ac7eef7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e1f61291ac7eef7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80145a4eca31d4da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80145A4ECA31D4DA,
        GROUP_NAME,
        "count_rust_pattern_80145a4eca31d4da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80145a4eca31d4da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80145a4eca31d4da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80145a4eca31d4da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80145a4eca31d4da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80145a4eca31d4da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80145a4eca31d4da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80145a4eca31d4da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80145a4eca31d4da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80145a4eca31d4da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80145a4eca31d4da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80145a4eca31d4da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80145a4eca31d4da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80145a4eca31d4da)]
    fn rust_80145a4eca31d4da(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80145a4eca31d4da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80145a4eca31d4da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80145A4ECA31D4DA,
        GROUP_NAME,
        "count_rust_pattern_80145a4eca31d4da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80145a4eca31d4da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80145a4eca31d4da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80145a4eca31d4da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80145a4eca31d4da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80145a4eca31d4da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80145a4eca31d4da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80145a4eca31d4da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80145a4eca31d4da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80145a4eca31d4da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80145a4eca31d4da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80145a4eca31d4da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80145a4eca31d4da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80145a4eca31d4da)]
    fn reference_80145a4eca31d4da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80145a4eca31d4da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7bfa14279a48a46b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BFA14279A48A46B,
        GROUP_NAME,
        "count_dotnet_w_w_7bfa14279a48a46b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bfa14279a48a46b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bfa14279a48a46b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bfa14279a48a46b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bfa14279a48a46b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bfa14279a48a46b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bfa14279a48a46b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bfa14279a48a46b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bfa14279a48a46b)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bfa14279a48a46b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bfa14279a48a46b)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bfa14279a48a46b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bfa14279a48a46b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bfa14279a48a46b)]
    fn native_7bfa14279a48a46b(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bfa14279a48a46b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bfa14279a48a46b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7BFA14279A48A46B, GROUP_NAME, "count_rust_w_w_7bfa14279a48a46b")]
    #[bench::empty(args = (0usize), setup = setup_rust_7bfa14279a48a46b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bfa14279a48a46b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bfa14279a48a46b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bfa14279a48a46b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bfa14279a48a46b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bfa14279a48a46b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bfa14279a48a46b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bfa14279a48a46b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bfa14279a48a46b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bfa14279a48a46b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bfa14279a48a46b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bfa14279a48a46b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bfa14279a48a46b)]
    fn rust_7bfa14279a48a46b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bfa14279a48a46b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bfa14279a48a46b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BFA14279A48A46B,
        GROUP_NAME,
        "count_rust_w_w_7bfa14279a48a46b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bfa14279a48a46b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bfa14279a48a46b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bfa14279a48a46b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bfa14279a48a46b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bfa14279a48a46b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bfa14279a48a46b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bfa14279a48a46b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bfa14279a48a46b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bfa14279a48a46b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bfa14279a48a46b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bfa14279a48a46b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bfa14279a48a46b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bfa14279a48a46b)]
    fn reference_7bfa14279a48a46b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bfa14279a48a46b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bfc7a719ec65a350(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BFC7A719EC65A350,
        GROUP_NAME,
        "count_dotnet_d_4_bfc7a719ec65a350"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bfc7a719ec65a350)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bfc7a719ec65a350)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bfc7a719ec65a350)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bfc7a719ec65a350)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bfc7a719ec65a350)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bfc7a719ec65a350)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bfc7a719ec65a350)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bfc7a719ec65a350)]
    #[bench::space_run(args = (8usize), setup = setup_native_bfc7a719ec65a350)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bfc7a719ec65a350)]
    #[bench::alternating(args = (10usize), setup = setup_native_bfc7a719ec65a350)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bfc7a719ec65a350)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bfc7a719ec65a350)]
    fn native_bfc7a719ec65a350(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bfc7a719ec65a350"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bfc7a719ec65a350(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BFC7A719EC65A350, GROUP_NAME, "count_rust_d_4_bfc7a719ec65a350")]
    #[bench::empty(args = (0usize), setup = setup_rust_bfc7a719ec65a350)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bfc7a719ec65a350)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bfc7a719ec65a350)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bfc7a719ec65a350)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bfc7a719ec65a350)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bfc7a719ec65a350)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bfc7a719ec65a350)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bfc7a719ec65a350)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bfc7a719ec65a350)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bfc7a719ec65a350)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bfc7a719ec65a350)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bfc7a719ec65a350)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bfc7a719ec65a350)]
    fn rust_bfc7a719ec65a350(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bfc7a719ec65a350"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bfc7a719ec65a350(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFC7A719EC65A350,
        GROUP_NAME,
        "count_rust_d_4_bfc7a719ec65a350"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bfc7a719ec65a350)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bfc7a719ec65a350)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bfc7a719ec65a350)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bfc7a719ec65a350)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bfc7a719ec65a350)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bfc7a719ec65a350)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bfc7a719ec65a350)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bfc7a719ec65a350)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bfc7a719ec65a350)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bfc7a719ec65a350)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bfc7a719ec65a350)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bfc7a719ec65a350)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bfc7a719ec65a350)]
    fn reference_bfc7a719ec65a350(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bfc7a719ec65a350"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8f50c882becf161(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8F50C882BECF161,
        GROUP_NAME,
        "count_dotnet_d_4_d_2_a8f50c882becf161"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8f50c882becf161)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8f50c882becf161)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8f50c882becf161)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8f50c882becf161)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8f50c882becf161)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8f50c882becf161)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8f50c882becf161)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8f50c882becf161)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8f50c882becf161)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8f50c882becf161)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8f50c882becf161)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8f50c882becf161)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8f50c882becf161)]
    fn native_a8f50c882becf161(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8f50c882becf161"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8f50c882becf161(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8F50C882BECF161,
        GROUP_NAME,
        "count_rust_d_4_d_2_a8f50c882becf161"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8f50c882becf161)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8f50c882becf161)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8f50c882becf161)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8f50c882becf161)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8f50c882becf161)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8f50c882becf161)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8f50c882becf161)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8f50c882becf161)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8f50c882becf161)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8f50c882becf161)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8f50c882becf161)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8f50c882becf161)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8f50c882becf161)]
    fn rust_a8f50c882becf161(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8f50c882becf161"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8f50c882becf161(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8F50C882BECF161,
        GROUP_NAME,
        "count_rust_d_4_d_2_a8f50c882becf161"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8f50c882becf161)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8f50c882becf161)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8f50c882becf161)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8f50c882becf161)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8f50c882becf161)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8f50c882becf161)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8f50c882becf161)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8f50c882becf161)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8f50c882becf161)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8f50c882becf161)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8f50c882becf161)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8f50c882becf161)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8f50c882becf161)]
    fn reference_a8f50c882becf161(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8f50c882becf161"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1117f21b402ccad9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1117F21B402CCAD9,
        GROUP_NAME,
        "count_dotnet_d_4_d_2_1117f21b402ccad9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1117f21b402ccad9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1117f21b402ccad9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1117f21b402ccad9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1117f21b402ccad9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1117f21b402ccad9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1117f21b402ccad9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1117f21b402ccad9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1117f21b402ccad9)]
    #[bench::space_run(args = (8usize), setup = setup_native_1117f21b402ccad9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1117f21b402ccad9)]
    #[bench::alternating(args = (10usize), setup = setup_native_1117f21b402ccad9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1117f21b402ccad9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1117f21b402ccad9)]
    fn native_1117f21b402ccad9(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1117f21b402ccad9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1117f21b402ccad9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1117F21B402CCAD9,
        GROUP_NAME,
        "count_rust_d_4_d_2_1117f21b402ccad9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1117f21b402ccad9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1117f21b402ccad9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1117f21b402ccad9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1117f21b402ccad9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1117f21b402ccad9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1117f21b402ccad9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1117f21b402ccad9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1117f21b402ccad9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1117f21b402ccad9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1117f21b402ccad9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1117f21b402ccad9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1117f21b402ccad9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1117f21b402ccad9)]
    fn rust_1117f21b402ccad9(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1117f21b402ccad9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1117f21b402ccad9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1117F21B402CCAD9,
        GROUP_NAME,
        "count_rust_d_4_d_2_1117f21b402ccad9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1117f21b402ccad9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1117f21b402ccad9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1117f21b402ccad9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1117f21b402ccad9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1117f21b402ccad9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1117f21b402ccad9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1117f21b402ccad9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1117f21b402ccad9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1117f21b402ccad9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1117f21b402ccad9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1117f21b402ccad9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1117f21b402ccad9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1117f21b402ccad9)]
    fn reference_1117f21b402ccad9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1117f21b402ccad9"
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
                criterion::BenchmarkId::new(NATIVE_26FF791837EA00A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_26ff791837ea00a9(regime);
                    bencher.iter(|| native_26ff791837ea00a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26FF791837EA00A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26ff791837ea00a9(regime);
                    bencher.iter(|| rust_26ff791837ea00a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26FF791837EA00A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26ff791837ea00a9(regime);
                    bencher.iter(|| reference_26ff791837ea00a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F89CCE8BBE3CAA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f89cce8bbe3caa5(regime);
                    bencher.iter(|| native_7f89cce8bbe3caa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F89CCE8BBE3CAA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f89cce8bbe3caa5(regime);
                    bencher.iter(|| rust_7f89cce8bbe3caa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F89CCE8BBE3CAA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f89cce8bbe3caa5(regime);
                    bencher.iter(|| reference_7f89cce8bbe3caa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C3004F5D1EFCFD70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c3004f5d1efcfd70(regime);
                    bencher.iter(|| native_c3004f5d1efcfd70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3004F5D1EFCFD70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3004f5d1efcfd70(regime);
                    bencher.iter(|| rust_c3004f5d1efcfd70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3004F5D1EFCFD70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3004f5d1efcfd70(regime);
                    bencher.iter(|| reference_c3004f5d1efcfd70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5A3063E9EEEDCF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5a3063e9eeedcf9(regime);
                    bencher.iter(|| native_c5a3063e9eeedcf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5A3063E9EEEDCF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5a3063e9eeedcf9(regime);
                    bencher.iter(|| rust_c5a3063e9eeedcf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5A3063E9EEEDCF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5a3063e9eeedcf9(regime);
                    bencher.iter(|| reference_c5a3063e9eeedcf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BDA4D6B9B205349F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bda4d6b9b205349f(regime);
                    bencher.iter(|| native_bda4d6b9b205349f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDA4D6B9B205349F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bda4d6b9b205349f(regime);
                    bencher.iter(|| rust_bda4d6b9b205349f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDA4D6B9B205349F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bda4d6b9b205349f(regime);
                    bencher.iter(|| reference_bda4d6b9b205349f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B08A29D52C0E9FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b08a29d52c0e9fc(regime);
                    bencher.iter(|| native_1b08a29d52c0e9fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B08A29D52C0E9FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b08a29d52c0e9fc(regime);
                    bencher.iter(|| rust_1b08a29d52c0e9fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B08A29D52C0E9FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b08a29d52c0e9fc(regime);
                    bencher.iter(|| reference_1b08a29d52c0e9fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_445BB2020E30A5AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_445bb2020e30a5aa(regime);
                    bencher.iter(|| native_445bb2020e30a5aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_445BB2020E30A5AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_445bb2020e30a5aa(regime);
                    bencher.iter(|| rust_445bb2020e30a5aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_445BB2020E30A5AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_445bb2020e30a5aa(regime);
                    bencher.iter(|| reference_445bb2020e30a5aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A34612BA36ACB5B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a34612ba36acb5b9(regime);
                    bencher.iter(|| native_a34612ba36acb5b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A34612BA36ACB5B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a34612ba36acb5b9(regime);
                    bencher.iter(|| rust_a34612ba36acb5b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A34612BA36ACB5B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a34612ba36acb5b9(regime);
                    bencher.iter(|| reference_a34612ba36acb5b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4F2B72769FF02256.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4f2b72769ff02256(regime);
                    bencher.iter(|| native_4f2b72769ff02256(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F2B72769FF02256.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f2b72769ff02256(regime);
                    bencher.iter(|| rust_4f2b72769ff02256(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F2B72769FF02256.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f2b72769ff02256(regime);
                    bencher.iter(|| reference_4f2b72769ff02256(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB37980FB313DE07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb37980fb313de07(regime);
                    bencher.iter(|| native_eb37980fb313de07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB37980FB313DE07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb37980fb313de07(regime);
                    bencher.iter(|| rust_eb37980fb313de07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB37980FB313DE07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb37980fb313de07(regime);
                    bencher.iter(|| reference_eb37980fb313de07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF80FEBF560DEB08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf80febf560deb08(regime);
                    bencher.iter(|| native_bf80febf560deb08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF80FEBF560DEB08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf80febf560deb08(regime);
                    bencher.iter(|| rust_bf80febf560deb08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF80FEBF560DEB08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf80febf560deb08(regime);
                    bencher.iter(|| reference_bf80febf560deb08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_036EC9D9010ED2AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_036ec9d9010ed2ac(regime);
                    bencher.iter(|| native_036ec9d9010ed2ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_036EC9D9010ED2AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_036ec9d9010ed2ac(regime);
                    bencher.iter(|| rust_036ec9d9010ed2ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_036EC9D9010ED2AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_036ec9d9010ed2ac(regime);
                    bencher.iter(|| reference_036ec9d9010ed2ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_37C962ECF49CA89C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_37c962ecf49ca89c(regime);
                    bencher.iter(|| native_37c962ecf49ca89c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37C962ECF49CA89C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37c962ecf49ca89c(regime);
                    bencher.iter(|| rust_37c962ecf49ca89c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37C962ECF49CA89C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37c962ecf49ca89c(regime);
                    bencher.iter(|| reference_37c962ecf49ca89c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_364F7FBE91BC1607.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_364f7fbe91bc1607(regime);
                    bencher.iter(|| native_364f7fbe91bc1607(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_364F7FBE91BC1607.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_364f7fbe91bc1607(regime);
                    bencher.iter(|| rust_364f7fbe91bc1607(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_364F7FBE91BC1607.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_364f7fbe91bc1607(regime);
                    bencher.iter(|| reference_364f7fbe91bc1607(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_490B58D7A30820B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_490b58d7a30820b0(regime);
                    bencher.iter(|| native_490b58d7a30820b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_490B58D7A30820B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_490b58d7a30820b0(regime);
                    bencher.iter(|| rust_490b58d7a30820b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_490B58D7A30820B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_490b58d7a30820b0(regime);
                    bencher.iter(|| reference_490b58d7a30820b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5D837C055777F5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5d837c055777f5f(regime);
                    bencher.iter(|| native_f5d837c055777f5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5D837C055777F5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5d837c055777f5f(regime);
                    bencher.iter(|| rust_f5d837c055777f5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5D837C055777F5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5d837c055777f5f(regime);
                    bencher.iter(|| reference_f5d837c055777f5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1C674E2CD3BD2D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1c674e2cd3bd2d4(regime);
                    bencher.iter(|| native_a1c674e2cd3bd2d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1C674E2CD3BD2D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1c674e2cd3bd2d4(regime);
                    bencher.iter(|| rust_a1c674e2cd3bd2d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1C674E2CD3BD2D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1c674e2cd3bd2d4(regime);
                    bencher.iter(|| reference_a1c674e2cd3bd2d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2B0AE16433884AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2b0ae16433884af(regime);
                    bencher.iter(|| native_e2b0ae16433884af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2B0AE16433884AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2b0ae16433884af(regime);
                    bencher.iter(|| rust_e2b0ae16433884af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2B0AE16433884AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2b0ae16433884af(regime);
                    bencher.iter(|| reference_e2b0ae16433884af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FACF282287B72C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8facf282287b72c9(regime);
                    bencher.iter(|| native_8facf282287b72c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FACF282287B72C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8facf282287b72c9(regime);
                    bencher.iter(|| rust_8facf282287b72c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FACF282287B72C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8facf282287b72c9(regime);
                    bencher.iter(|| reference_8facf282287b72c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A6B927847E89DC3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a6b927847e89dc3d(regime);
                    bencher.iter(|| native_a6b927847e89dc3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6B927847E89DC3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6b927847e89dc3d(regime);
                    bencher.iter(|| rust_a6b927847e89dc3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6B927847E89DC3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6b927847e89dc3d(regime);
                    bencher.iter(|| reference_a6b927847e89dc3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5AF0C0D0C6DC656E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5af0c0d0c6dc656e(regime);
                    bencher.iter(|| native_5af0c0d0c6dc656e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AF0C0D0C6DC656E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5af0c0d0c6dc656e(regime);
                    bencher.iter(|| rust_5af0c0d0c6dc656e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AF0C0D0C6DC656E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5af0c0d0c6dc656e(regime);
                    bencher.iter(|| reference_5af0c0d0c6dc656e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E4AD153F875472A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e4ad153f875472a(regime);
                    bencher.iter(|| native_8e4ad153f875472a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E4AD153F875472A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e4ad153f875472a(regime);
                    bencher.iter(|| rust_8e4ad153f875472a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E4AD153F875472A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e4ad153f875472a(regime);
                    bencher.iter(|| reference_8e4ad153f875472a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E8B9169862CED1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e8b9169862ced1c(regime);
                    bencher.iter(|| native_0e8b9169862ced1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E8B9169862CED1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e8b9169862ced1c(regime);
                    bencher.iter(|| rust_0e8b9169862ced1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E8B9169862CED1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e8b9169862ced1c(regime);
                    bencher.iter(|| reference_0e8b9169862ced1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0BD444AD7CC3A0EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0bd444ad7cc3a0ef(regime);
                    bencher.iter(|| native_0bd444ad7cc3a0ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BD444AD7CC3A0EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0bd444ad7cc3a0ef(regime);
                    bencher.iter(|| rust_0bd444ad7cc3a0ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BD444AD7CC3A0EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0bd444ad7cc3a0ef(regime);
                    bencher.iter(|| reference_0bd444ad7cc3a0ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7BEAA6BCC26023D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7beaa6bcc26023d(regime);
                    bencher.iter(|| native_a7beaa6bcc26023d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7BEAA6BCC26023D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7beaa6bcc26023d(regime);
                    bencher.iter(|| rust_a7beaa6bcc26023d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7BEAA6BCC26023D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7beaa6bcc26023d(regime);
                    bencher.iter(|| reference_a7beaa6bcc26023d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A9A879587822A34F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a9a879587822a34f(regime);
                    bencher.iter(|| native_a9a879587822a34f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9A879587822A34F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9a879587822a34f(regime);
                    bencher.iter(|| rust_a9a879587822a34f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9A879587822A34F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9a879587822a34f(regime);
                    bencher.iter(|| reference_a9a879587822a34f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E1F61291AC7EEF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e1f61291ac7eef7(regime);
                    bencher.iter(|| native_7e1f61291ac7eef7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E1F61291AC7EEF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e1f61291ac7eef7(regime);
                    bencher.iter(|| rust_7e1f61291ac7eef7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E1F61291AC7EEF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e1f61291ac7eef7(regime);
                    bencher.iter(|| reference_7e1f61291ac7eef7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80145A4ECA31D4DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80145a4eca31d4da(regime);
                    bencher.iter(|| rust_80145a4eca31d4da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80145A4ECA31D4DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80145a4eca31d4da(regime);
                    bencher.iter(|| reference_80145a4eca31d4da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7BFA14279A48A46B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bfa14279a48a46b(regime);
                    bencher.iter(|| native_7bfa14279a48a46b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BFA14279A48A46B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bfa14279a48a46b(regime);
                    bencher.iter(|| rust_7bfa14279a48a46b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BFA14279A48A46B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bfa14279a48a46b(regime);
                    bencher.iter(|| reference_7bfa14279a48a46b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BFC7A719EC65A350.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bfc7a719ec65a350(regime);
                    bencher.iter(|| native_bfc7a719ec65a350(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BFC7A719EC65A350.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bfc7a719ec65a350(regime);
                    bencher.iter(|| rust_bfc7a719ec65a350(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFC7A719EC65A350.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bfc7a719ec65a350(regime);
                    bencher.iter(|| reference_bfc7a719ec65a350(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8F50C882BECF161.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8f50c882becf161(regime);
                    bencher.iter(|| native_a8f50c882becf161(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8F50C882BECF161.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8f50c882becf161(regime);
                    bencher.iter(|| rust_a8f50c882becf161(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8F50C882BECF161.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8f50c882becf161(regime);
                    bencher.iter(|| reference_a8f50c882becf161(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1117F21B402CCAD9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1117f21b402ccad9(regime);
                    bencher.iter(|| native_1117f21b402ccad9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1117F21B402CCAD9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1117f21b402ccad9(regime);
                    bencher.iter(|| rust_1117f21b402ccad9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1117F21B402CCAD9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1117f21b402ccad9(regime);
                    bencher.iter(|| reference_1117f21b402ccad9(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_26FF791837EA00A9 , RUST_26FF791837EA00A9 , REFERENCE_26FF791837EA00A9 , NATIVE_7F89CCE8BBE3CAA5 , RUST_7F89CCE8BBE3CAA5 , REFERENCE_7F89CCE8BBE3CAA5 , NATIVE_C3004F5D1EFCFD70 , RUST_C3004F5D1EFCFD70 , REFERENCE_C3004F5D1EFCFD70 , NATIVE_C5A3063E9EEEDCF9 , RUST_C5A3063E9EEEDCF9 , REFERENCE_C5A3063E9EEEDCF9 , NATIVE_BDA4D6B9B205349F , RUST_BDA4D6B9B205349F , REFERENCE_BDA4D6B9B205349F , NATIVE_1B08A29D52C0E9FC , RUST_1B08A29D52C0E9FC , REFERENCE_1B08A29D52C0E9FC , NATIVE_445BB2020E30A5AA , RUST_445BB2020E30A5AA , REFERENCE_445BB2020E30A5AA , NATIVE_A34612BA36ACB5B9 , RUST_A34612BA36ACB5B9 , REFERENCE_A34612BA36ACB5B9 , NATIVE_4F2B72769FF02256 , RUST_4F2B72769FF02256 , REFERENCE_4F2B72769FF02256 , NATIVE_EB37980FB313DE07 , RUST_EB37980FB313DE07 , REFERENCE_EB37980FB313DE07 , NATIVE_BF80FEBF560DEB08 , RUST_BF80FEBF560DEB08 , REFERENCE_BF80FEBF560DEB08 , NATIVE_036EC9D9010ED2AC , RUST_036EC9D9010ED2AC , REFERENCE_036EC9D9010ED2AC , NATIVE_37C962ECF49CA89C , RUST_37C962ECF49CA89C , REFERENCE_37C962ECF49CA89C , NATIVE_364F7FBE91BC1607 , RUST_364F7FBE91BC1607 , REFERENCE_364F7FBE91BC1607 , NATIVE_490B58D7A30820B0 , RUST_490B58D7A30820B0 , REFERENCE_490B58D7A30820B0 , NATIVE_F5D837C055777F5F , RUST_F5D837C055777F5F , REFERENCE_F5D837C055777F5F , NATIVE_A1C674E2CD3BD2D4 , RUST_A1C674E2CD3BD2D4 , REFERENCE_A1C674E2CD3BD2D4 , NATIVE_E2B0AE16433884AF , RUST_E2B0AE16433884AF , REFERENCE_E2B0AE16433884AF , NATIVE_8FACF282287B72C9 , RUST_8FACF282287B72C9 , REFERENCE_8FACF282287B72C9 , NATIVE_A6B927847E89DC3D , RUST_A6B927847E89DC3D , REFERENCE_A6B927847E89DC3D , NATIVE_5AF0C0D0C6DC656E , RUST_5AF0C0D0C6DC656E , REFERENCE_5AF0C0D0C6DC656E , NATIVE_8E4AD153F875472A , RUST_8E4AD153F875472A , REFERENCE_8E4AD153F875472A , NATIVE_0E8B9169862CED1C , RUST_0E8B9169862CED1C , REFERENCE_0E8B9169862CED1C , NATIVE_0BD444AD7CC3A0EF , RUST_0BD444AD7CC3A0EF , REFERENCE_0BD444AD7CC3A0EF , NATIVE_A7BEAA6BCC26023D , RUST_A7BEAA6BCC26023D , REFERENCE_A7BEAA6BCC26023D , NATIVE_A9A879587822A34F , RUST_A9A879587822A34F , REFERENCE_A9A879587822A34F , NATIVE_7E1F61291AC7EEF7 , RUST_7E1F61291AC7EEF7 , REFERENCE_7E1F61291AC7EEF7 , RUST_80145A4ECA31D4DA , REFERENCE_80145A4ECA31D4DA , NATIVE_7BFA14279A48A46B , RUST_7BFA14279A48A46B , REFERENCE_7BFA14279A48A46B , NATIVE_BFC7A719EC65A350 , RUST_BFC7A719EC65A350 , REFERENCE_BFC7A719EC65A350 , NATIVE_A8F50C882BECF161 , RUST_A8F50C882BECF161 , REFERENCE_A8F50C882BECF161 , NATIVE_1117F21B402CCAD9 , RUST_1117F21B402CCAD9 , REFERENCE_1117F21B402CCAD9] , } , } ,);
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
