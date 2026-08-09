//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_alternation_unicode_000";
regexity::regex!(
    Native0,
    "(0[xX][\\da-fA-F]+|0[bB][0-9]+|0[oO][0-9]+)",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(0[xX][\\da-fA-F]+|0[bB][0-9]+|0[oO][0-9]+)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(\\d+)\\s*(pi|e)", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(\\d+)\\s*(pi|e)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?<major>\\d+)\\.(?<minor>\\d+)\\.(?<patch>\\d+|x)",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?<major>\\d+)\\.(?<minor>\\d+)\\.(?<patch>\\d+|x)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?<APPID>[^_]*)_\\d+.\\d+.\\d+.\\d+_(:?x64|arm64)__(?<PublisherID>[^\\\\]*)",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?<APPID>[^_]*)_\\d+.\\d+.\\d+.\\d+_(:?x64|arm64)__(?<PublisherID>[^\\\\]*)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(\\d+|pi|e)\\s*([a-zA-Z]+[0-9]*\\s*\\()",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(\\d+|pi|e)\\s*([a-zA-Z]+[0-9]*\\s*\\()",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(\\d+|pi|e)\\s*(\\()", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(\\d+|pi|e)\\s*(\\()", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(pi|e)\\s*(pi|e)", dialect = DotNet);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(pi|e)\\s*(pi|e)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?:(?<attribute>href|src)=\\\")(?<path>.*?(?<extension>css|js|png|ico|ics|svg|json))(?:\\\")(?:\\s(?<nohash>data-no-hash))?",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(?:(?<attribute>href|src)=\\\")(?<path>.*?(?<extension>css|js|png|ico|ics|svg|json))(?:\\\")(?:\\s(?<nohash>data-no-hash))?",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?<role>system|assistant|user|function|developer):\\s+",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(?<role>system|assistant|user|function|developer):\\s+",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(Server|Data Source|Initial Catalog|Database|User ID|Username|Password|Pwd|Uid)\\s*=\\s*(?:\"[^\"]*\"|'[^']*'|[^;,\\s]+)",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(Server|Data Source|Initial Catalog|Database|User ID|Username|Password|Pwd|Uid)\\s*=\\s*(?:\"[^\"]*\"|'[^']*'|[^;,\\s]+)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "[^:]+: (error|warning) [A-Za-z]+[0-9]+: .+",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "[^:]+: (error|warning) [A-Za-z]+[0-9]+: .+",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\w*at (?<Method>.+) *(\\[0x(?<IL>.+)\\]|<0x.+ \\+ 0x(?<NativeOffset>.+)>( (?<MethodIndex>\\d+)|)) in <(?<MVID>[^>#]+)(#(?<AOTID>[^>]+)|)>:0",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\w*at (?<Method>.+) *(\\[0x(?<IL>.+)\\]|<0x.+ \\+ 0x(?<NativeOffset>.+)>( (?<MethodIndex>\\d+)|)) in <(?<MVID>[^>#]+)(#(?<AOTID>[^>]+)|)>:0",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(\\- )?(Tem.|Temp.|Temporada)\\s+?\\d+?",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(\\- )?(Tem.|Temp.|Temporada)\\s+?\\d+?",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\s\\s\\s\\sModified\\=Yes;(?:\\r\\n|\\r|\\n)",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\s\\s\\s\\sModified\\=Yes;(?:\\r\\n|\\r|\\n)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "OBJECT (?<ObjectType>(Table|Form|Report|Dataport|Codeunit|XMLport|MenuSuite|Page|Query)) (?<ObjectId>(\\d+)) (?<ObjectName>([^\\r\\n]+))",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "OBJECT (?<ObjectType>(Table|Form|Report|Dataport|Codeunit|XMLport|MenuSuite|Page|Query)) (?<ObjectId>(\\d+)) (?<ObjectName>([^\\r\\n]+))",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\[(.*)(HDTV|Bluray|4k|DVDRIP)(.*)\\]",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\[(.*)(HDTV|Bluray|4k|DVDRIP)(.*)\\]",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\{Air(\\s|\\W|_)Date\\}", dialect = DotNet);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\{Air(\\s|\\W|_)Date\\}", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\"(info_hash|token|((pass|rss)[- _]?key))\":\"(?<secret>[^&=]+?)\"",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\"(info_hash|token|((pass|rss)[- _]?key))\":\"(?<secret>[^&=]+?)\"",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "@(namespace|layout|page) .+?\n", dialect = DotNet);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "@(namespace|layout|page) .+?\n", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\[\"(boss_key|boss_key_salt|proxy\\.proxy)\",\\d,\"(?<secret>[^\"]+?)\"",
    dialect = DotNet
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\[\"(boss_key|boss_key_salt|proxy\\.proxy)\",\\d,\"(?<secret>[^\"]+?)\"",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "sq(s|μm|mm|cm|dm|m|km|mil|in|ft|yd|mi|nmi)",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "sq(s|μm|mm|cm|dm|m|km|mil|in|ft|yd|mi|nmi)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "(?:dis[ck])(?:[-_. ]\\d+[-_. ])(?:(?:(?:480|720|1080|2160)[ip]|)[-_. ])?(?:Blu\\-?ray)",
    dialect = DotNet
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "(?:dis[ck])(?:[-_. ]\\d+[-_. ])(?:(?:(?:480|720|1080|2160)[ip]|)[-_. ])?(?:Blu\\-?ray)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "Az\\.[a-zA-Z0-9\\.]+(,\\s|\\s-)",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "Az\\.[a-zA-Z0-9\\.]+(,\\s|\\s-)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "<input\\s+[^>]*(/?>|>.*?</input>)",
    dialect = DotNet
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "<input\\s+[^>]*(/?>|>.*?</input>)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "<a\\s+[^>]*(/>|>.*?</a>)", dialect = DotNet);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "<a\\s+[^>]*(/>|>.*?</a>)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "<(.|\\n)*?>", dialect = DotNet);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "<(.|\\n)*?>", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\[\"[a-z._]*(username|password)\",\\d,\"(?<secret>[^\"]+?)\"",
    dialect = DotNet
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\[\"[a-z._]*(username|password)\",\\d,\"(?<secret>[^\"]+?)\"",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\[(?:dshow|in#0) @ \\w+\\] +\"(.+)\"",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\[(?:dshow|in#0) @ \\w+\\] +\"(.+)\"",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "(?:http|ftp)s?:\\/\\/[^\\s\\]\"']*(?:\\/|[^\\s\\]\"'\\W])",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "(?:http|ftp)s?:\\/\\/[^\\s\\]\"']*(?:\\/|[^\\s\\]\"'\\W])",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "(?:(?:TV-)|(?:ТВ-))(\\d+)", dialect = DotNet);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "(?:(?:TV-)|(?:ТВ-))(\\d+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(?:Сезон|Seasons?)\\s*[:]*\\s+(\\d+-\\d+)",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(?:Сезон|Seasons?)\\s*[:]*\\s+(\\d+-\\d+)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "((?<a>[^\\._]{2,})[\\._]*)|([\\._](?<b>[^\\._]{2,}))",
    dialect = DotNet
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "((?<a>[^\\._]{2,})[\\._]*)|([\\._](?<b>[^\\._]{2,}))",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 746usize,
        id: "66f1b6ccd7b96547",
        pattern: "(0[xX][\\da-fA-F]+|0[bB][0-9]+|0[oO][0-9]+)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.Calc/Helper/NumberTranslator.cs",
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
        index: 2752usize,
        id: "03cf6aa9b968cf2f",
        pattern: "(\\d+)\\s*(pi|e)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.Calc/Helper/CalculateHelper.cs",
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
        index: 1341usize,
        id: "a3cf9157fcdb0fc0",
        pattern: "(?<major>\\d+)\\.(?<minor>\\d+)\\.(?<patch>\\d+|x)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Download/Clients/Sabnzbd/Sabnzbd.cs",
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
        index: 1308usize,
        id: "27513db4944f1add",
        pattern: "(?<APPID>[^_]*)_\\d+.\\d+.\\d+.\\d+_(:?x64|arm64)__(?<PublisherID>[^\\\\]*)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/Workspaces/WorkspacesCsharpLibrary/Models/BaseApplication.cs",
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
        index: 2771usize,
        id: "8c76809c8a3608df",
        pattern: "(\\d+|pi|e)\\s*([a-zA-Z]+[0-9]*\\s*\\()",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.Calc/Helper/CalculateHelper.cs",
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
        index: 2772usize,
        id: "459183774ac07ff7",
        pattern: "(\\d+|pi|e)\\s*(\\()",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.Calc/Helper/CalculateHelper.cs",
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
        index: 3169usize,
        id: "cda9eda0ca351f58",
        pattern: "(pi|e)\\s*(pi|e)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.Calc/Helper/CalculateHelper.cs",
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
        index: 858usize,
        id: "72fd6559eebd1273",
        pattern: "(?:(?<attribute>href|src)=\\\")(?<path>.*?(?<extension>css|js|png|ico|ics|svg|json))(?:\\\")(?:\\s(?<nohash>data-no-hash))?",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/Sonarr.Http/Frontend/Mappers/HtmlMapperBase.cs",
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
        index: 1355usize,
        id: "ffc0e007a13d2b5b",
        pattern: "(?<role>system|assistant|user|function|developer):\\s+",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/Extensions/PromptTemplates.Liquid/LiquidPromptTemplate.cs",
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
        index: 2160usize,
        id: "fc600ef418088e27",
        pattern: "(Server|Data Source|Initial Catalog|Database|User ID|Username|Password|Pwd|Uid)\\s*=\\s*(?:\"[^\"]*\"|'[^']*'|[^;,\\s]+)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/Microsoft.CmdPal.Common/Services/Sanitizer/ConnectionStringRuleProvider.cs",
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
        index: 5923usize,
        id: "e708728a52142014",
        pattern: "[^:]+: (error|warning) [A-Za-z]+[0-9]+: .+",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Dotnet.Watch/Watch/UI/BuildOutput.cs",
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
        index: 8383usize,
        id: "2071d3441fa02751",
        pattern: "\\w*at (?<Method>.+) *(\\[0x(?<IL>.+)\\]|<0x.+ \\+ 0x(?<NativeOffset>.+)>( (?<MethodIndex>\\d+)|)) in <(?<MVID>[^>#]+)(#(?<AOTID>[^>]+)|)>:0",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/mono-symbolicate/StackFrameData.cs",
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
        index: 2611usize,
        id: "d14e1a2efa6a60c1",
        pattern: "(\\- )?(Tem.|Temp.|Temporada)\\s+?\\d+?",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Wolfmax4K.cs",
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
        index: 8343usize,
        id: "8a1a85455583f9d5",
        pattern: "\\s\\s\\s\\sModified\\=Yes;(?:\\r\\n|\\r|\\n)",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/legacy/FakeLib/DynamicsNavFile.fs",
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
        index: 5031usize,
        id: "9507002037699d86",
        pattern: "OBJECT (?<ObjectType>(Table|Form|Report|Dataport|Codeunit|XMLport|MenuSuite|Page|Query)) (?<ObjectId>(\\d+)) (?<ObjectName>([^\\r\\n]+))",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/legacy/FakeLib/DynamicsNavFile.fs",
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
        index: 7320usize,
        id: "d79c3efc040ed8df",
        pattern: "\\[(.*)(HDTV|Bluray|4k|DVDRIP)(.*)\\]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Wolfmax4K.cs",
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
        index: 8484usize,
        id: "94c71e3e67ad4339",
        pattern: "\\{Air(\\s|\\W|_)Date\\}",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
        index: 271usize,
        id: "415757f03212a9a0",
        pattern: "\"(info_hash|token|((pass|rss)[- _]?key))\":\"(?<secret>[^&=]+?)\"",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
        index: 4536usize,
        id: "a27cee3a091d98ca",
        pattern: "@(namespace|layout|page) .+?\n",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs.Compiler/CodeSnippets.cs",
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
        index: 7313usize,
        id: "120e35e14d7d003a",
        pattern: "\\[\"(boss_key|boss_key_salt|proxy\\.proxy)\",\\d,\"(?<secret>[^\"]+?)\"",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
        index: 13758usize,
        id: "ea226919a81534ae",
        pattern: "sq(s|μm|mm|cm|dm|m|km|mil|in|ft|yd|mi|nmi)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/launcher/Plugins/Community.PowerToys.Run.Plugin.UnitConverter/InputInterpreter.cs",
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
        index: 1091usize,
        id: "d2295a43c245e008",
        pattern: "(?:dis[ck])(?:[-_. ]\\d+[-_. ])(?:(?:(?:480|720|1080|2160)[ip]|)[-_. ])?(?:Blu\\-?ray)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/DecisionEngine/Specifications/RawDiskSpecification.cs",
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
        index: 4650usize,
        id: "eb354163c8ff1385",
        pattern: "Az\\.[a-zA-Z0-9\\.]+(,\\s|\\s-)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Accounts/Accounts/AzureRmAlias/AliasHelper.cs",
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
        index: 4405usize,
        id: "8e889369a335f932",
        pattern: "<input\\s+[^>]*(/?>|>.*?</input>)",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/Microsoft.PowerShell.Commands.Utility/commands/utility/WebCmdlet/Common/BasicHtmlWebResponseObject.Common.cs",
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
        index: 4361usize,
        id: "531c2244f9cba4eb",
        pattern: "<a\\s+[^>]*(/>|>.*?</a>)",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/Microsoft.PowerShell.Commands.Utility/commands/utility/WebCmdlet/Common/BasicHtmlWebResponseObject.Common.cs",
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
        index: 4242usize,
        id: "0691fd2026bf029f",
        pattern: "<(.|\\n)*?>",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/MediaBrowser.Common/Extensions/BaseExtensions.cs",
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
        index: 7315usize,
        id: "7b2f53b05de91dc9",
        pattern: "\\[\"[a-z._]*(username|password)\",\\d,\"(?<secret>[^\"]+?)\"",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
        index: 7327usize,
        id: "776d487f54a09943",
        pattern: "\\[(?:dshow|in#0) @ \\w+\\] +\"(.+)\"",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.HelpersLib/Media/FFmpegCLIManager.cs",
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
        index: 1100usize,
        id: "f1ed1cc432678f95",
        pattern: "(?:http|ftp)s?:\\/\\/[^\\s\\]\"']*(?:\\/|[^\\s\\]\"'\\W])",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Microsoft.CodeAnalysis.NetAnalyzers/tools/GenerateDocumentationAndConfigFiles/Program.cs",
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
        index: 855usize,
        id: "42682475e8dcc495",
        pattern: "(?:(?:TV-)|(?:ТВ-))(\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AniDUB.cs",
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
        index: 1117usize,
        id: "8e4880e7c2d933ad",
        pattern: "(?:Сезон|Seasons?)\\s*[:]*\\s+(\\d+-\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Toloka.cs",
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
        index: 576usize,
        id: "1f5ad3b4e03cf42a",
        pattern: "((?<a>[^\\._]{2,})[\\._]*)|([\\._](?<b>[^\\._]{2,}))",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Emby.Naming/TV/SeriesResolver.cs",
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
    fn setup_native_66f1b6ccd7b96547(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66F1B6CCD7B96547,
        GROUP_NAME,
        "count_dotnet_0_xx_da_fa_66f1b6ccd7b96547"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66f1b6ccd7b96547)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66f1b6ccd7b96547)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66f1b6ccd7b96547)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66f1b6ccd7b96547)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66f1b6ccd7b96547)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66f1b6ccd7b96547)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66f1b6ccd7b96547)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66f1b6ccd7b96547)]
    #[bench::space_run(args = (8usize), setup = setup_native_66f1b6ccd7b96547)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66f1b6ccd7b96547)]
    #[bench::alternating(args = (10usize), setup = setup_native_66f1b6ccd7b96547)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66f1b6ccd7b96547)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66f1b6ccd7b96547)]
    fn native_66f1b6ccd7b96547(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66f1b6ccd7b96547"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66f1b6ccd7b96547(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66F1B6CCD7B96547,
        GROUP_NAME,
        "count_rust_0_xx_da_fa_66f1b6ccd7b96547"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66f1b6ccd7b96547)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66f1b6ccd7b96547)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66f1b6ccd7b96547)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66f1b6ccd7b96547)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66f1b6ccd7b96547)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66f1b6ccd7b96547)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66f1b6ccd7b96547)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66f1b6ccd7b96547)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66f1b6ccd7b96547)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66f1b6ccd7b96547)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66f1b6ccd7b96547)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66f1b6ccd7b96547)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66f1b6ccd7b96547)]
    fn rust_66f1b6ccd7b96547(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66f1b6ccd7b96547"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66f1b6ccd7b96547(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66F1B6CCD7B96547,
        GROUP_NAME,
        "count_rust_0_xx_da_fa_66f1b6ccd7b96547"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66f1b6ccd7b96547)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66f1b6ccd7b96547)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66f1b6ccd7b96547)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66f1b6ccd7b96547)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66f1b6ccd7b96547)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66f1b6ccd7b96547)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66f1b6ccd7b96547)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66f1b6ccd7b96547)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66f1b6ccd7b96547)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66f1b6ccd7b96547)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66f1b6ccd7b96547)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66f1b6ccd7b96547)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66f1b6ccd7b96547)]
    fn reference_66f1b6ccd7b96547(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66f1b6ccd7b96547"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03cf6aa9b968cf2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03CF6AA9B968CF2F,
        GROUP_NAME,
        "count_dotnet_d_s_pi_e_03cf6aa9b968cf2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03cf6aa9b968cf2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03cf6aa9b968cf2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03cf6aa9b968cf2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03cf6aa9b968cf2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03cf6aa9b968cf2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03cf6aa9b968cf2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03cf6aa9b968cf2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03cf6aa9b968cf2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_03cf6aa9b968cf2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03cf6aa9b968cf2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_03cf6aa9b968cf2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03cf6aa9b968cf2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03cf6aa9b968cf2f)]
    fn native_03cf6aa9b968cf2f(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03cf6aa9b968cf2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03cf6aa9b968cf2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03CF6AA9B968CF2F,
        GROUP_NAME,
        "count_rust_d_s_pi_e_03cf6aa9b968cf2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03cf6aa9b968cf2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03cf6aa9b968cf2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03cf6aa9b968cf2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03cf6aa9b968cf2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03cf6aa9b968cf2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03cf6aa9b968cf2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03cf6aa9b968cf2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03cf6aa9b968cf2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03cf6aa9b968cf2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03cf6aa9b968cf2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03cf6aa9b968cf2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03cf6aa9b968cf2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03cf6aa9b968cf2f)]
    fn rust_03cf6aa9b968cf2f(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03cf6aa9b968cf2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03cf6aa9b968cf2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03CF6AA9B968CF2F,
        GROUP_NAME,
        "count_rust_d_s_pi_e_03cf6aa9b968cf2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03cf6aa9b968cf2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03cf6aa9b968cf2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03cf6aa9b968cf2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03cf6aa9b968cf2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03cf6aa9b968cf2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03cf6aa9b968cf2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03cf6aa9b968cf2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03cf6aa9b968cf2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03cf6aa9b968cf2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03cf6aa9b968cf2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03cf6aa9b968cf2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03cf6aa9b968cf2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03cf6aa9b968cf2f)]
    fn reference_03cf6aa9b968cf2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03cf6aa9b968cf2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3cf9157fcdb0fc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3CF9157FCDB0FC0,
        GROUP_NAME,
        "count_dotnet_major_d_minor_d_a3cf9157fcdb0fc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3cf9157fcdb0fc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3cf9157fcdb0fc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3cf9157fcdb0fc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3cf9157fcdb0fc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3cf9157fcdb0fc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3cf9157fcdb0fc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3cf9157fcdb0fc0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3cf9157fcdb0fc0)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3cf9157fcdb0fc0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3cf9157fcdb0fc0)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3cf9157fcdb0fc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3cf9157fcdb0fc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3cf9157fcdb0fc0)]
    fn native_a3cf9157fcdb0fc0(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3cf9157fcdb0fc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3cf9157fcdb0fc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3CF9157FCDB0FC0,
        GROUP_NAME,
        "count_rust_major_d_minor_d_a3cf9157fcdb0fc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3cf9157fcdb0fc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3cf9157fcdb0fc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3cf9157fcdb0fc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3cf9157fcdb0fc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3cf9157fcdb0fc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3cf9157fcdb0fc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3cf9157fcdb0fc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3cf9157fcdb0fc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3cf9157fcdb0fc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3cf9157fcdb0fc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3cf9157fcdb0fc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3cf9157fcdb0fc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3cf9157fcdb0fc0)]
    fn rust_a3cf9157fcdb0fc0(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3cf9157fcdb0fc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3cf9157fcdb0fc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3CF9157FCDB0FC0,
        GROUP_NAME,
        "count_rust_major_d_minor_d_a3cf9157fcdb0fc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3cf9157fcdb0fc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3cf9157fcdb0fc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3cf9157fcdb0fc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3cf9157fcdb0fc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3cf9157fcdb0fc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3cf9157fcdb0fc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3cf9157fcdb0fc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3cf9157fcdb0fc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3cf9157fcdb0fc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3cf9157fcdb0fc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3cf9157fcdb0fc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3cf9157fcdb0fc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3cf9157fcdb0fc0)]
    fn reference_a3cf9157fcdb0fc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3cf9157fcdb0fc0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_27513db4944f1add(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_27513DB4944F1ADD,
        GROUP_NAME,
        "count_dotnet_appid_d_d_d_27513db4944f1add"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_27513db4944f1add)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27513db4944f1add)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27513db4944f1add)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27513db4944f1add)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27513db4944f1add)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27513db4944f1add)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27513db4944f1add)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27513db4944f1add)]
    #[bench::space_run(args = (8usize), setup = setup_native_27513db4944f1add)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27513db4944f1add)]
    #[bench::alternating(args = (10usize), setup = setup_native_27513db4944f1add)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27513db4944f1add)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27513db4944f1add)]
    fn native_27513db4944f1add(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27513db4944f1add"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27513db4944f1add(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27513DB4944F1ADD,
        GROUP_NAME,
        "count_rust_appid_d_d_d_27513db4944f1add"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27513db4944f1add)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27513db4944f1add)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27513db4944f1add)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27513db4944f1add)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27513db4944f1add)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27513db4944f1add)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27513db4944f1add)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27513db4944f1add)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27513db4944f1add)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27513db4944f1add)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27513db4944f1add)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27513db4944f1add)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27513db4944f1add)]
    fn rust_27513db4944f1add(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27513db4944f1add"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27513db4944f1add(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27513DB4944F1ADD,
        GROUP_NAME,
        "count_rust_appid_d_d_d_27513db4944f1add"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27513db4944f1add)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27513db4944f1add)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27513db4944f1add)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27513db4944f1add)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27513db4944f1add)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27513db4944f1add)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27513db4944f1add)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27513db4944f1add)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27513db4944f1add)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27513db4944f1add)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27513db4944f1add)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27513db4944f1add)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27513db4944f1add)]
    fn reference_27513db4944f1add(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27513db4944f1add"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c76809c8a3608df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C76809C8A3608DF,
        GROUP_NAME,
        "count_dotnet_d_pi_e_s_8c76809c8a3608df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c76809c8a3608df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c76809c8a3608df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c76809c8a3608df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c76809c8a3608df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c76809c8a3608df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c76809c8a3608df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c76809c8a3608df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c76809c8a3608df)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c76809c8a3608df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c76809c8a3608df)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c76809c8a3608df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c76809c8a3608df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c76809c8a3608df)]
    fn native_8c76809c8a3608df(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c76809c8a3608df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c76809c8a3608df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C76809C8A3608DF,
        GROUP_NAME,
        "count_rust_d_pi_e_s_8c76809c8a3608df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c76809c8a3608df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c76809c8a3608df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c76809c8a3608df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c76809c8a3608df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c76809c8a3608df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c76809c8a3608df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c76809c8a3608df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c76809c8a3608df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c76809c8a3608df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c76809c8a3608df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c76809c8a3608df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c76809c8a3608df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c76809c8a3608df)]
    fn rust_8c76809c8a3608df(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c76809c8a3608df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c76809c8a3608df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C76809C8A3608DF,
        GROUP_NAME,
        "count_rust_d_pi_e_s_8c76809c8a3608df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c76809c8a3608df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c76809c8a3608df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c76809c8a3608df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c76809c8a3608df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c76809c8a3608df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c76809c8a3608df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c76809c8a3608df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c76809c8a3608df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c76809c8a3608df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c76809c8a3608df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c76809c8a3608df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c76809c8a3608df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c76809c8a3608df)]
    fn reference_8c76809c8a3608df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c76809c8a3608df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_459183774ac07ff7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_459183774AC07FF7,
        GROUP_NAME,
        "count_dotnet_d_pi_e_s_459183774ac07ff7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_459183774ac07ff7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_459183774ac07ff7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_459183774ac07ff7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_459183774ac07ff7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_459183774ac07ff7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_459183774ac07ff7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_459183774ac07ff7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_459183774ac07ff7)]
    #[bench::space_run(args = (8usize), setup = setup_native_459183774ac07ff7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_459183774ac07ff7)]
    #[bench::alternating(args = (10usize), setup = setup_native_459183774ac07ff7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_459183774ac07ff7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_459183774ac07ff7)]
    fn native_459183774ac07ff7(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_459183774ac07ff7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_459183774ac07ff7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_459183774AC07FF7,
        GROUP_NAME,
        "count_rust_d_pi_e_s_459183774ac07ff7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_459183774ac07ff7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_459183774ac07ff7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_459183774ac07ff7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_459183774ac07ff7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_459183774ac07ff7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_459183774ac07ff7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_459183774ac07ff7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_459183774ac07ff7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_459183774ac07ff7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_459183774ac07ff7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_459183774ac07ff7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_459183774ac07ff7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_459183774ac07ff7)]
    fn rust_459183774ac07ff7(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_459183774ac07ff7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_459183774ac07ff7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_459183774AC07FF7,
        GROUP_NAME,
        "count_rust_d_pi_e_s_459183774ac07ff7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_459183774ac07ff7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_459183774ac07ff7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_459183774ac07ff7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_459183774ac07ff7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_459183774ac07ff7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_459183774ac07ff7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_459183774ac07ff7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_459183774ac07ff7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_459183774ac07ff7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_459183774ac07ff7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_459183774ac07ff7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_459183774ac07ff7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_459183774ac07ff7)]
    fn reference_459183774ac07ff7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_459183774ac07ff7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cda9eda0ca351f58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CDA9EDA0CA351F58,
        GROUP_NAME,
        "count_dotnet_pi_e_s_pi_cda9eda0ca351f58"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cda9eda0ca351f58)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cda9eda0ca351f58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cda9eda0ca351f58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cda9eda0ca351f58)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cda9eda0ca351f58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cda9eda0ca351f58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cda9eda0ca351f58)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cda9eda0ca351f58)]
    #[bench::space_run(args = (8usize), setup = setup_native_cda9eda0ca351f58)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cda9eda0ca351f58)]
    #[bench::alternating(args = (10usize), setup = setup_native_cda9eda0ca351f58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cda9eda0ca351f58)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cda9eda0ca351f58)]
    fn native_cda9eda0ca351f58(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cda9eda0ca351f58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cda9eda0ca351f58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CDA9EDA0CA351F58,
        GROUP_NAME,
        "count_rust_pi_e_s_pi_cda9eda0ca351f58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cda9eda0ca351f58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cda9eda0ca351f58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cda9eda0ca351f58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cda9eda0ca351f58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cda9eda0ca351f58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cda9eda0ca351f58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cda9eda0ca351f58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cda9eda0ca351f58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cda9eda0ca351f58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cda9eda0ca351f58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cda9eda0ca351f58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cda9eda0ca351f58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cda9eda0ca351f58)]
    fn rust_cda9eda0ca351f58(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cda9eda0ca351f58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cda9eda0ca351f58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CDA9EDA0CA351F58,
        GROUP_NAME,
        "count_rust_pi_e_s_pi_cda9eda0ca351f58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cda9eda0ca351f58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cda9eda0ca351f58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cda9eda0ca351f58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cda9eda0ca351f58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cda9eda0ca351f58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cda9eda0ca351f58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cda9eda0ca351f58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cda9eda0ca351f58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cda9eda0ca351f58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cda9eda0ca351f58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cda9eda0ca351f58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cda9eda0ca351f58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cda9eda0ca351f58)]
    fn reference_cda9eda0ca351f58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cda9eda0ca351f58"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72fd6559eebd1273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72FD6559EEBD1273,
        GROUP_NAME,
        "count_dotnet_attribute_href_src_path_72fd6559eebd1273"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72fd6559eebd1273)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72fd6559eebd1273)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72fd6559eebd1273)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72fd6559eebd1273)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72fd6559eebd1273)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72fd6559eebd1273)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72fd6559eebd1273)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72fd6559eebd1273)]
    #[bench::space_run(args = (8usize), setup = setup_native_72fd6559eebd1273)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72fd6559eebd1273)]
    #[bench::alternating(args = (10usize), setup = setup_native_72fd6559eebd1273)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72fd6559eebd1273)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72fd6559eebd1273)]
    fn native_72fd6559eebd1273(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72fd6559eebd1273"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72fd6559eebd1273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72FD6559EEBD1273,
        GROUP_NAME,
        "count_rust_attribute_href_src_path_72fd6559eebd1273"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72fd6559eebd1273)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72fd6559eebd1273)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72fd6559eebd1273)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72fd6559eebd1273)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72fd6559eebd1273)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72fd6559eebd1273)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72fd6559eebd1273)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72fd6559eebd1273)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72fd6559eebd1273)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72fd6559eebd1273)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72fd6559eebd1273)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72fd6559eebd1273)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72fd6559eebd1273)]
    fn rust_72fd6559eebd1273(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72fd6559eebd1273"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72fd6559eebd1273(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72FD6559EEBD1273,
        GROUP_NAME,
        "count_rust_attribute_href_src_path_72fd6559eebd1273"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72fd6559eebd1273)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72fd6559eebd1273)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72fd6559eebd1273)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72fd6559eebd1273)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72fd6559eebd1273)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72fd6559eebd1273)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72fd6559eebd1273)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72fd6559eebd1273)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72fd6559eebd1273)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72fd6559eebd1273)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72fd6559eebd1273)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72fd6559eebd1273)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72fd6559eebd1273)]
    fn reference_72fd6559eebd1273(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72fd6559eebd1273"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ffc0e007a13d2b5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FFC0E007A13D2B5B,
        GROUP_NAME,
        "count_dotnet_role_system_assistant_user_ffc0e007a13d2b5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ffc0e007a13d2b5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ffc0e007a13d2b5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ffc0e007a13d2b5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ffc0e007a13d2b5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ffc0e007a13d2b5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ffc0e007a13d2b5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ffc0e007a13d2b5b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ffc0e007a13d2b5b)]
    #[bench::space_run(args = (8usize), setup = setup_native_ffc0e007a13d2b5b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ffc0e007a13d2b5b)]
    #[bench::alternating(args = (10usize), setup = setup_native_ffc0e007a13d2b5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ffc0e007a13d2b5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ffc0e007a13d2b5b)]
    fn native_ffc0e007a13d2b5b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ffc0e007a13d2b5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffc0e007a13d2b5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFC0E007A13D2B5B,
        GROUP_NAME,
        "count_rust_role_system_assistant_user_ffc0e007a13d2b5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffc0e007a13d2b5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffc0e007a13d2b5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffc0e007a13d2b5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffc0e007a13d2b5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffc0e007a13d2b5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffc0e007a13d2b5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffc0e007a13d2b5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffc0e007a13d2b5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffc0e007a13d2b5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffc0e007a13d2b5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffc0e007a13d2b5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffc0e007a13d2b5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffc0e007a13d2b5b)]
    fn rust_ffc0e007a13d2b5b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffc0e007a13d2b5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffc0e007a13d2b5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFC0E007A13D2B5B,
        GROUP_NAME,
        "count_rust_role_system_assistant_user_ffc0e007a13d2b5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffc0e007a13d2b5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffc0e007a13d2b5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffc0e007a13d2b5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffc0e007a13d2b5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffc0e007a13d2b5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffc0e007a13d2b5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffc0e007a13d2b5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffc0e007a13d2b5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffc0e007a13d2b5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffc0e007a13d2b5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffc0e007a13d2b5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffc0e007a13d2b5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffc0e007a13d2b5b)]
    fn reference_ffc0e007a13d2b5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffc0e007a13d2b5b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc600ef418088e27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC600EF418088E27,
        GROUP_NAME,
        "count_dotnet_server_data_source_initial_fc600ef418088e27"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc600ef418088e27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc600ef418088e27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc600ef418088e27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc600ef418088e27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc600ef418088e27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc600ef418088e27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc600ef418088e27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc600ef418088e27)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc600ef418088e27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc600ef418088e27)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc600ef418088e27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc600ef418088e27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc600ef418088e27)]
    fn native_fc600ef418088e27(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc600ef418088e27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc600ef418088e27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC600EF418088E27,
        GROUP_NAME,
        "count_rust_server_data_source_initial_fc600ef418088e27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc600ef418088e27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc600ef418088e27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc600ef418088e27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc600ef418088e27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc600ef418088e27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc600ef418088e27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc600ef418088e27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc600ef418088e27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc600ef418088e27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc600ef418088e27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc600ef418088e27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc600ef418088e27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc600ef418088e27)]
    fn rust_fc600ef418088e27(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc600ef418088e27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc600ef418088e27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC600EF418088E27,
        GROUP_NAME,
        "count_rust_server_data_source_initial_fc600ef418088e27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc600ef418088e27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc600ef418088e27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc600ef418088e27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc600ef418088e27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc600ef418088e27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc600ef418088e27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc600ef418088e27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc600ef418088e27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc600ef418088e27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc600ef418088e27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc600ef418088e27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc600ef418088e27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc600ef418088e27)]
    fn reference_fc600ef418088e27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc600ef418088e27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e708728a52142014(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E708728A52142014,
        GROUP_NAME,
        "count_dotnet_error_warning_a_za_e708728a52142014"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e708728a52142014)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e708728a52142014)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e708728a52142014)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e708728a52142014)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e708728a52142014)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e708728a52142014)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e708728a52142014)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e708728a52142014)]
    #[bench::space_run(args = (8usize), setup = setup_native_e708728a52142014)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e708728a52142014)]
    #[bench::alternating(args = (10usize), setup = setup_native_e708728a52142014)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e708728a52142014)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e708728a52142014)]
    fn native_e708728a52142014(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e708728a52142014"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e708728a52142014(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E708728A52142014,
        GROUP_NAME,
        "count_rust_error_warning_a_za_e708728a52142014"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e708728a52142014)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e708728a52142014)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e708728a52142014)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e708728a52142014)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e708728a52142014)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e708728a52142014)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e708728a52142014)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e708728a52142014)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e708728a52142014)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e708728a52142014)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e708728a52142014)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e708728a52142014)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e708728a52142014)]
    fn rust_e708728a52142014(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e708728a52142014"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e708728a52142014(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E708728A52142014,
        GROUP_NAME,
        "count_rust_error_warning_a_za_e708728a52142014"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e708728a52142014)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e708728a52142014)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e708728a52142014)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e708728a52142014)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e708728a52142014)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e708728a52142014)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e708728a52142014)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e708728a52142014)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e708728a52142014)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e708728a52142014)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e708728a52142014)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e708728a52142014)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e708728a52142014)]
    fn reference_e708728a52142014(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e708728a52142014"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2071d3441fa02751(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2071D3441FA02751,
        GROUP_NAME,
        "count_dotnet_w_at_method_0x_2071d3441fa02751"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2071d3441fa02751)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2071d3441fa02751)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2071d3441fa02751)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2071d3441fa02751)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2071d3441fa02751)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2071d3441fa02751)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2071d3441fa02751)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2071d3441fa02751)]
    #[bench::space_run(args = (8usize), setup = setup_native_2071d3441fa02751)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2071d3441fa02751)]
    #[bench::alternating(args = (10usize), setup = setup_native_2071d3441fa02751)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2071d3441fa02751)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2071d3441fa02751)]
    fn native_2071d3441fa02751(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2071d3441fa02751"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2071d3441fa02751(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2071D3441FA02751,
        GROUP_NAME,
        "count_rust_w_at_method_0x_2071d3441fa02751"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2071d3441fa02751)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2071d3441fa02751)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2071d3441fa02751)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2071d3441fa02751)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2071d3441fa02751)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2071d3441fa02751)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2071d3441fa02751)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2071d3441fa02751)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2071d3441fa02751)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2071d3441fa02751)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2071d3441fa02751)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2071d3441fa02751)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2071d3441fa02751)]
    fn rust_2071d3441fa02751(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2071d3441fa02751"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2071d3441fa02751(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2071D3441FA02751,
        GROUP_NAME,
        "count_rust_w_at_method_0x_2071d3441fa02751"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2071d3441fa02751)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2071d3441fa02751)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2071d3441fa02751)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2071d3441fa02751)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2071d3441fa02751)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2071d3441fa02751)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2071d3441fa02751)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2071d3441fa02751)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2071d3441fa02751)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2071d3441fa02751)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2071d3441fa02751)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2071d3441fa02751)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2071d3441fa02751)]
    fn reference_2071d3441fa02751(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2071d3441fa02751"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d14e1a2efa6a60c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D14E1A2EFA6A60C1,
        GROUP_NAME,
        "count_dotnet_tem_temp_temporada_s_d14e1a2efa6a60c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d14e1a2efa6a60c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d14e1a2efa6a60c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d14e1a2efa6a60c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d14e1a2efa6a60c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d14e1a2efa6a60c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d14e1a2efa6a60c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d14e1a2efa6a60c1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d14e1a2efa6a60c1)]
    #[bench::space_run(args = (8usize), setup = setup_native_d14e1a2efa6a60c1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d14e1a2efa6a60c1)]
    #[bench::alternating(args = (10usize), setup = setup_native_d14e1a2efa6a60c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d14e1a2efa6a60c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d14e1a2efa6a60c1)]
    fn native_d14e1a2efa6a60c1(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d14e1a2efa6a60c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d14e1a2efa6a60c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D14E1A2EFA6A60C1,
        GROUP_NAME,
        "count_rust_tem_temp_temporada_s_d14e1a2efa6a60c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d14e1a2efa6a60c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d14e1a2efa6a60c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d14e1a2efa6a60c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d14e1a2efa6a60c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d14e1a2efa6a60c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d14e1a2efa6a60c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d14e1a2efa6a60c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d14e1a2efa6a60c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d14e1a2efa6a60c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d14e1a2efa6a60c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d14e1a2efa6a60c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d14e1a2efa6a60c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d14e1a2efa6a60c1)]
    fn rust_d14e1a2efa6a60c1(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d14e1a2efa6a60c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d14e1a2efa6a60c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D14E1A2EFA6A60C1,
        GROUP_NAME,
        "count_rust_tem_temp_temporada_s_d14e1a2efa6a60c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d14e1a2efa6a60c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d14e1a2efa6a60c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d14e1a2efa6a60c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d14e1a2efa6a60c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d14e1a2efa6a60c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d14e1a2efa6a60c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d14e1a2efa6a60c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d14e1a2efa6a60c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d14e1a2efa6a60c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d14e1a2efa6a60c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d14e1a2efa6a60c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d14e1a2efa6a60c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d14e1a2efa6a60c1)]
    fn reference_d14e1a2efa6a60c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d14e1a2efa6a60c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a1a85455583f9d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A1A85455583F9D5,
        GROUP_NAME,
        "count_rust_s_s_s_smodified_8a1a85455583f9d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a1a85455583f9d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a1a85455583f9d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a1a85455583f9d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a1a85455583f9d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a1a85455583f9d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a1a85455583f9d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a1a85455583f9d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a1a85455583f9d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a1a85455583f9d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a1a85455583f9d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a1a85455583f9d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a1a85455583f9d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a1a85455583f9d5)]
    fn rust_8a1a85455583f9d5(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a1a85455583f9d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a1a85455583f9d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A1A85455583F9D5,
        GROUP_NAME,
        "count_rust_s_s_s_smodified_8a1a85455583f9d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a1a85455583f9d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a1a85455583f9d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a1a85455583f9d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a1a85455583f9d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a1a85455583f9d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a1a85455583f9d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a1a85455583f9d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a1a85455583f9d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a1a85455583f9d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a1a85455583f9d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a1a85455583f9d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a1a85455583f9d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a1a85455583f9d5)]
    fn reference_8a1a85455583f9d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a1a85455583f9d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9507002037699d86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9507002037699D86,
        GROUP_NAME,
        "count_dotnet_object_objecttype_table_form_9507002037699d86"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9507002037699d86)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9507002037699d86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9507002037699d86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9507002037699d86)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9507002037699d86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9507002037699d86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9507002037699d86)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9507002037699d86)]
    #[bench::space_run(args = (8usize), setup = setup_native_9507002037699d86)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9507002037699d86)]
    #[bench::alternating(args = (10usize), setup = setup_native_9507002037699d86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9507002037699d86)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9507002037699d86)]
    fn native_9507002037699d86(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9507002037699d86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9507002037699d86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9507002037699D86,
        GROUP_NAME,
        "count_rust_object_objecttype_table_form_9507002037699d86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9507002037699d86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9507002037699d86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9507002037699d86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9507002037699d86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9507002037699d86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9507002037699d86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9507002037699d86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9507002037699d86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9507002037699d86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9507002037699d86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9507002037699d86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9507002037699d86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9507002037699d86)]
    fn rust_9507002037699d86(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9507002037699d86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9507002037699d86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9507002037699D86,
        GROUP_NAME,
        "count_rust_object_objecttype_table_form_9507002037699d86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9507002037699d86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9507002037699d86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9507002037699d86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9507002037699d86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9507002037699d86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9507002037699d86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9507002037699d86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9507002037699d86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9507002037699d86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9507002037699d86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9507002037699d86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9507002037699d86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9507002037699d86)]
    fn reference_9507002037699d86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9507002037699d86"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d79c3efc040ed8df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D79C3EFC040ED8DF,
        GROUP_NAME,
        "count_dotnet_hdtv_bluray_4k_dvdrip_d79c3efc040ed8df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d79c3efc040ed8df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d79c3efc040ed8df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d79c3efc040ed8df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d79c3efc040ed8df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d79c3efc040ed8df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d79c3efc040ed8df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d79c3efc040ed8df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d79c3efc040ed8df)]
    #[bench::space_run(args = (8usize), setup = setup_native_d79c3efc040ed8df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d79c3efc040ed8df)]
    #[bench::alternating(args = (10usize), setup = setup_native_d79c3efc040ed8df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d79c3efc040ed8df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d79c3efc040ed8df)]
    fn native_d79c3efc040ed8df(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d79c3efc040ed8df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d79c3efc040ed8df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D79C3EFC040ED8DF,
        GROUP_NAME,
        "count_rust_hdtv_bluray_4k_dvdrip_d79c3efc040ed8df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d79c3efc040ed8df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d79c3efc040ed8df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d79c3efc040ed8df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d79c3efc040ed8df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d79c3efc040ed8df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d79c3efc040ed8df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d79c3efc040ed8df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d79c3efc040ed8df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d79c3efc040ed8df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d79c3efc040ed8df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d79c3efc040ed8df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d79c3efc040ed8df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d79c3efc040ed8df)]
    fn rust_d79c3efc040ed8df(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d79c3efc040ed8df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d79c3efc040ed8df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D79C3EFC040ED8DF,
        GROUP_NAME,
        "count_rust_hdtv_bluray_4k_dvdrip_d79c3efc040ed8df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d79c3efc040ed8df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d79c3efc040ed8df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d79c3efc040ed8df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d79c3efc040ed8df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d79c3efc040ed8df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d79c3efc040ed8df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d79c3efc040ed8df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d79c3efc040ed8df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d79c3efc040ed8df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d79c3efc040ed8df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d79c3efc040ed8df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d79c3efc040ed8df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d79c3efc040ed8df)]
    fn reference_d79c3efc040ed8df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d79c3efc040ed8df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94c71e3e67ad4339(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94C71E3E67AD4339,
        GROUP_NAME,
        "count_dotnet_air_s_w_date_94c71e3e67ad4339"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94c71e3e67ad4339)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94c71e3e67ad4339)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94c71e3e67ad4339)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94c71e3e67ad4339)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94c71e3e67ad4339)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94c71e3e67ad4339)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94c71e3e67ad4339)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94c71e3e67ad4339)]
    #[bench::space_run(args = (8usize), setup = setup_native_94c71e3e67ad4339)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94c71e3e67ad4339)]
    #[bench::alternating(args = (10usize), setup = setup_native_94c71e3e67ad4339)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94c71e3e67ad4339)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94c71e3e67ad4339)]
    fn native_94c71e3e67ad4339(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94c71e3e67ad4339"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94c71e3e67ad4339(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94C71E3E67AD4339,
        GROUP_NAME,
        "count_rust_air_s_w_date_94c71e3e67ad4339"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94c71e3e67ad4339)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94c71e3e67ad4339)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94c71e3e67ad4339)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94c71e3e67ad4339)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94c71e3e67ad4339)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94c71e3e67ad4339)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94c71e3e67ad4339)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94c71e3e67ad4339)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94c71e3e67ad4339)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94c71e3e67ad4339)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94c71e3e67ad4339)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94c71e3e67ad4339)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94c71e3e67ad4339)]
    fn rust_94c71e3e67ad4339(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94c71e3e67ad4339"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94c71e3e67ad4339(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94C71E3E67AD4339,
        GROUP_NAME,
        "count_rust_air_s_w_date_94c71e3e67ad4339"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94c71e3e67ad4339)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94c71e3e67ad4339)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94c71e3e67ad4339)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94c71e3e67ad4339)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94c71e3e67ad4339)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94c71e3e67ad4339)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94c71e3e67ad4339)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94c71e3e67ad4339)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94c71e3e67ad4339)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94c71e3e67ad4339)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94c71e3e67ad4339)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94c71e3e67ad4339)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94c71e3e67ad4339)]
    fn reference_94c71e3e67ad4339(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94c71e3e67ad4339"
        );
        std::hint::black_box(result)
    }
    fn setup_native_415757f03212a9a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_415757F03212A9A0,
        GROUP_NAME,
        "count_dotnet_info_hash_token_pass_415757f03212a9a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_415757f03212a9a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_415757f03212a9a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_415757f03212a9a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_415757f03212a9a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_415757f03212a9a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_415757f03212a9a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_415757f03212a9a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_415757f03212a9a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_415757f03212a9a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_415757f03212a9a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_415757f03212a9a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_415757f03212a9a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_415757f03212a9a0)]
    fn native_415757f03212a9a0(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_415757f03212a9a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_415757f03212a9a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_415757F03212A9A0,
        GROUP_NAME,
        "count_rust_info_hash_token_pass_415757f03212a9a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_415757f03212a9a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_415757f03212a9a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_415757f03212a9a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_415757f03212a9a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_415757f03212a9a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_415757f03212a9a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_415757f03212a9a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_415757f03212a9a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_415757f03212a9a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_415757f03212a9a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_415757f03212a9a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_415757f03212a9a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_415757f03212a9a0)]
    fn rust_415757f03212a9a0(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_415757f03212a9a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_415757f03212a9a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_415757F03212A9A0,
        GROUP_NAME,
        "count_rust_info_hash_token_pass_415757f03212a9a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_415757f03212a9a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_415757f03212a9a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_415757f03212a9a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_415757f03212a9a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_415757f03212a9a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_415757f03212a9a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_415757f03212a9a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_415757f03212a9a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_415757f03212a9a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_415757f03212a9a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_415757f03212a9a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_415757f03212a9a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_415757f03212a9a0)]
    fn reference_415757f03212a9a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_415757f03212a9a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a27cee3a091d98ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A27CEE3A091D98CA,
        GROUP_NAME,
        "count_dotnet_namespace_layout_page_a27cee3a091d98ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a27cee3a091d98ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a27cee3a091d98ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a27cee3a091d98ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a27cee3a091d98ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a27cee3a091d98ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a27cee3a091d98ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a27cee3a091d98ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a27cee3a091d98ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_a27cee3a091d98ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a27cee3a091d98ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_a27cee3a091d98ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a27cee3a091d98ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a27cee3a091d98ca)]
    fn native_a27cee3a091d98ca(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a27cee3a091d98ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a27cee3a091d98ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A27CEE3A091D98CA,
        GROUP_NAME,
        "count_rust_namespace_layout_page_a27cee3a091d98ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a27cee3a091d98ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a27cee3a091d98ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a27cee3a091d98ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a27cee3a091d98ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a27cee3a091d98ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a27cee3a091d98ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a27cee3a091d98ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a27cee3a091d98ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a27cee3a091d98ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a27cee3a091d98ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a27cee3a091d98ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a27cee3a091d98ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a27cee3a091d98ca)]
    fn rust_a27cee3a091d98ca(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a27cee3a091d98ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a27cee3a091d98ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A27CEE3A091D98CA,
        GROUP_NAME,
        "count_rust_namespace_layout_page_a27cee3a091d98ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a27cee3a091d98ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a27cee3a091d98ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a27cee3a091d98ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a27cee3a091d98ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a27cee3a091d98ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a27cee3a091d98ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a27cee3a091d98ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a27cee3a091d98ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a27cee3a091d98ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a27cee3a091d98ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a27cee3a091d98ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a27cee3a091d98ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a27cee3a091d98ca)]
    fn reference_a27cee3a091d98ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a27cee3a091d98ca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_120e35e14d7d003a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_120E35E14D7D003A,
        GROUP_NAME,
        "count_dotnet_boss_key_boss_key_120e35e14d7d003a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_120e35e14d7d003a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_120e35e14d7d003a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_120e35e14d7d003a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_120e35e14d7d003a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_120e35e14d7d003a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_120e35e14d7d003a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_120e35e14d7d003a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_120e35e14d7d003a)]
    #[bench::space_run(args = (8usize), setup = setup_native_120e35e14d7d003a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_120e35e14d7d003a)]
    #[bench::alternating(args = (10usize), setup = setup_native_120e35e14d7d003a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_120e35e14d7d003a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_120e35e14d7d003a)]
    fn native_120e35e14d7d003a(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_120e35e14d7d003a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_120e35e14d7d003a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_120E35E14D7D003A,
        GROUP_NAME,
        "count_rust_boss_key_boss_key_120e35e14d7d003a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_120e35e14d7d003a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_120e35e14d7d003a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_120e35e14d7d003a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_120e35e14d7d003a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_120e35e14d7d003a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_120e35e14d7d003a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_120e35e14d7d003a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_120e35e14d7d003a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_120e35e14d7d003a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_120e35e14d7d003a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_120e35e14d7d003a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_120e35e14d7d003a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_120e35e14d7d003a)]
    fn rust_120e35e14d7d003a(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_120e35e14d7d003a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_120e35e14d7d003a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_120E35E14D7D003A,
        GROUP_NAME,
        "count_rust_boss_key_boss_key_120e35e14d7d003a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_120e35e14d7d003a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_120e35e14d7d003a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_120e35e14d7d003a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_120e35e14d7d003a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_120e35e14d7d003a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_120e35e14d7d003a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_120e35e14d7d003a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_120e35e14d7d003a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_120e35e14d7d003a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_120e35e14d7d003a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_120e35e14d7d003a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_120e35e14d7d003a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_120e35e14d7d003a)]
    fn reference_120e35e14d7d003a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_120e35e14d7d003a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea226919a81534ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA226919A81534AE,
        GROUP_NAME,
        "count_dotnet_sq_s_m_mm_ea226919a81534ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea226919a81534ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea226919a81534ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea226919a81534ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea226919a81534ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea226919a81534ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea226919a81534ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea226919a81534ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea226919a81534ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea226919a81534ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea226919a81534ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea226919a81534ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea226919a81534ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea226919a81534ae)]
    fn native_ea226919a81534ae(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea226919a81534ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea226919a81534ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA226919A81534AE,
        GROUP_NAME,
        "count_rust_sq_s_m_mm_ea226919a81534ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea226919a81534ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea226919a81534ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea226919a81534ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea226919a81534ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea226919a81534ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea226919a81534ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea226919a81534ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea226919a81534ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea226919a81534ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea226919a81534ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea226919a81534ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea226919a81534ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea226919a81534ae)]
    fn rust_ea226919a81534ae(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea226919a81534ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea226919a81534ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA226919A81534AE,
        GROUP_NAME,
        "count_rust_sq_s_m_mm_ea226919a81534ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea226919a81534ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea226919a81534ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea226919a81534ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea226919a81534ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea226919a81534ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea226919a81534ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea226919a81534ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea226919a81534ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea226919a81534ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea226919a81534ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea226919a81534ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea226919a81534ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea226919a81534ae)]
    fn reference_ea226919a81534ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea226919a81534ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2295a43c245e008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2295A43C245E008,
        GROUP_NAME,
        "count_rust_dis_ck_d_480_d2295a43c245e008"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2295a43c245e008)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2295a43c245e008)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2295a43c245e008)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2295a43c245e008)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2295a43c245e008)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2295a43c245e008)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2295a43c245e008)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2295a43c245e008)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2295a43c245e008)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2295a43c245e008)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2295a43c245e008)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2295a43c245e008)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2295a43c245e008)]
    fn rust_d2295a43c245e008(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2295a43c245e008"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2295a43c245e008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2295A43C245E008,
        GROUP_NAME,
        "count_rust_dis_ck_d_480_d2295a43c245e008"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2295a43c245e008)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2295a43c245e008)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2295a43c245e008)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2295a43c245e008)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2295a43c245e008)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2295a43c245e008)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2295a43c245e008)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2295a43c245e008)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2295a43c245e008)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2295a43c245e008)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2295a43c245e008)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2295a43c245e008)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2295a43c245e008)]
    fn reference_d2295a43c245e008(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2295a43c245e008"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb354163c8ff1385(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB354163C8FF1385,
        GROUP_NAME,
        "count_rust_az_a_za_z0_eb354163c8ff1385"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb354163c8ff1385)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb354163c8ff1385)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb354163c8ff1385)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb354163c8ff1385)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb354163c8ff1385)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb354163c8ff1385)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb354163c8ff1385)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb354163c8ff1385)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb354163c8ff1385)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb354163c8ff1385)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb354163c8ff1385)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb354163c8ff1385)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb354163c8ff1385)]
    fn rust_eb354163c8ff1385(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb354163c8ff1385"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb354163c8ff1385(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB354163C8FF1385,
        GROUP_NAME,
        "count_rust_az_a_za_z0_eb354163c8ff1385"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb354163c8ff1385)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb354163c8ff1385)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb354163c8ff1385)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb354163c8ff1385)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb354163c8ff1385)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb354163c8ff1385)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb354163c8ff1385)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb354163c8ff1385)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb354163c8ff1385)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb354163c8ff1385)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb354163c8ff1385)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb354163c8ff1385)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb354163c8ff1385)]
    fn reference_eb354163c8ff1385(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb354163c8ff1385"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e889369a335f932(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E889369A335F932,
        GROUP_NAME,
        "count_dotnet_input_s_input_8e889369a335f932"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e889369a335f932)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e889369a335f932)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e889369a335f932)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e889369a335f932)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e889369a335f932)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e889369a335f932)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e889369a335f932)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e889369a335f932)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e889369a335f932)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e889369a335f932)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e889369a335f932)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e889369a335f932)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e889369a335f932)]
    fn native_8e889369a335f932(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e889369a335f932"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e889369a335f932(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E889369A335F932,
        GROUP_NAME,
        "count_rust_input_s_input_8e889369a335f932"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e889369a335f932)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e889369a335f932)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e889369a335f932)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e889369a335f932)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e889369a335f932)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e889369a335f932)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e889369a335f932)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e889369a335f932)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e889369a335f932)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e889369a335f932)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e889369a335f932)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e889369a335f932)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e889369a335f932)]
    fn rust_8e889369a335f932(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e889369a335f932"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e889369a335f932(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E889369A335F932,
        GROUP_NAME,
        "count_rust_input_s_input_8e889369a335f932"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e889369a335f932)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e889369a335f932)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e889369a335f932)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e889369a335f932)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e889369a335f932)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e889369a335f932)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e889369a335f932)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e889369a335f932)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e889369a335f932)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e889369a335f932)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e889369a335f932)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e889369a335f932)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e889369a335f932)]
    fn reference_8e889369a335f932(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e889369a335f932"
        );
        std::hint::black_box(result)
    }
    fn setup_native_531c2244f9cba4eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_531C2244F9CBA4EB,
        GROUP_NAME,
        "count_dotnet_a_s_a_531c2244f9cba4eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_531c2244f9cba4eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_531c2244f9cba4eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_531c2244f9cba4eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_531c2244f9cba4eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_531c2244f9cba4eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_531c2244f9cba4eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_531c2244f9cba4eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_531c2244f9cba4eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_531c2244f9cba4eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_531c2244f9cba4eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_531c2244f9cba4eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_531c2244f9cba4eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_531c2244f9cba4eb)]
    fn native_531c2244f9cba4eb(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_531c2244f9cba4eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_531c2244f9cba4eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_531C2244F9CBA4EB, GROUP_NAME, "count_rust_a_s_a_531c2244f9cba4eb")]
    #[bench::empty(args = (0usize), setup = setup_rust_531c2244f9cba4eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_531c2244f9cba4eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_531c2244f9cba4eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_531c2244f9cba4eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_531c2244f9cba4eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_531c2244f9cba4eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_531c2244f9cba4eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_531c2244f9cba4eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_531c2244f9cba4eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_531c2244f9cba4eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_531c2244f9cba4eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_531c2244f9cba4eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_531c2244f9cba4eb)]
    fn rust_531c2244f9cba4eb(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_531c2244f9cba4eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_531c2244f9cba4eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_531C2244F9CBA4EB,
        GROUP_NAME,
        "count_rust_a_s_a_531c2244f9cba4eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_531c2244f9cba4eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_531c2244f9cba4eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_531c2244f9cba4eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_531c2244f9cba4eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_531c2244f9cba4eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_531c2244f9cba4eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_531c2244f9cba4eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_531c2244f9cba4eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_531c2244f9cba4eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_531c2244f9cba4eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_531c2244f9cba4eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_531c2244f9cba4eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_531c2244f9cba4eb)]
    fn reference_531c2244f9cba4eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_531c2244f9cba4eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0691fd2026bf029f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0691FD2026BF029F, GROUP_NAME, "count_dotnet_n_0691fd2026bf029f")]
    #[bench::empty(args = (0usize), setup = setup_native_0691fd2026bf029f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0691fd2026bf029f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0691fd2026bf029f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0691fd2026bf029f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0691fd2026bf029f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0691fd2026bf029f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0691fd2026bf029f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0691fd2026bf029f)]
    #[bench::space_run(args = (8usize), setup = setup_native_0691fd2026bf029f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0691fd2026bf029f)]
    #[bench::alternating(args = (10usize), setup = setup_native_0691fd2026bf029f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0691fd2026bf029f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0691fd2026bf029f)]
    fn native_0691fd2026bf029f(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0691fd2026bf029f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0691fd2026bf029f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0691FD2026BF029F, GROUP_NAME, "count_rust_n_0691fd2026bf029f")]
    #[bench::empty(args = (0usize), setup = setup_rust_0691fd2026bf029f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0691fd2026bf029f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0691fd2026bf029f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0691fd2026bf029f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0691fd2026bf029f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0691fd2026bf029f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0691fd2026bf029f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0691fd2026bf029f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0691fd2026bf029f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0691fd2026bf029f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0691fd2026bf029f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0691fd2026bf029f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0691fd2026bf029f)]
    fn rust_0691fd2026bf029f(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0691fd2026bf029f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0691fd2026bf029f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0691FD2026BF029F,
        GROUP_NAME,
        "count_rust_n_0691fd2026bf029f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0691fd2026bf029f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0691fd2026bf029f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0691fd2026bf029f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0691fd2026bf029f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0691fd2026bf029f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0691fd2026bf029f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0691fd2026bf029f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0691fd2026bf029f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0691fd2026bf029f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0691fd2026bf029f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0691fd2026bf029f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0691fd2026bf029f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0691fd2026bf029f)]
    fn reference_0691fd2026bf029f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0691fd2026bf029f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b2f53b05de91dc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B2F53B05DE91DC9,
        GROUP_NAME,
        "count_dotnet_a_z_username_password_7b2f53b05de91dc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b2f53b05de91dc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b2f53b05de91dc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b2f53b05de91dc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b2f53b05de91dc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b2f53b05de91dc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b2f53b05de91dc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b2f53b05de91dc9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b2f53b05de91dc9)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b2f53b05de91dc9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b2f53b05de91dc9)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b2f53b05de91dc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b2f53b05de91dc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b2f53b05de91dc9)]
    fn native_7b2f53b05de91dc9(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b2f53b05de91dc9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b2f53b05de91dc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B2F53B05DE91DC9,
        GROUP_NAME,
        "count_rust_a_z_username_password_7b2f53b05de91dc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b2f53b05de91dc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b2f53b05de91dc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b2f53b05de91dc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b2f53b05de91dc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b2f53b05de91dc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b2f53b05de91dc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b2f53b05de91dc9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b2f53b05de91dc9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b2f53b05de91dc9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b2f53b05de91dc9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b2f53b05de91dc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b2f53b05de91dc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b2f53b05de91dc9)]
    fn rust_7b2f53b05de91dc9(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b2f53b05de91dc9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b2f53b05de91dc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B2F53B05DE91DC9,
        GROUP_NAME,
        "count_rust_a_z_username_password_7b2f53b05de91dc9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b2f53b05de91dc9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b2f53b05de91dc9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b2f53b05de91dc9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b2f53b05de91dc9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b2f53b05de91dc9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b2f53b05de91dc9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b2f53b05de91dc9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b2f53b05de91dc9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b2f53b05de91dc9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b2f53b05de91dc9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b2f53b05de91dc9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b2f53b05de91dc9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b2f53b05de91dc9)]
    fn reference_7b2f53b05de91dc9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b2f53b05de91dc9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_776d487f54a09943(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_776D487F54A09943,
        GROUP_NAME,
        "count_dotnet_dshow_in_0_w_776d487f54a09943"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_776d487f54a09943)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_776d487f54a09943)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_776d487f54a09943)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_776d487f54a09943)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_776d487f54a09943)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_776d487f54a09943)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_776d487f54a09943)]
    #[bench::zero_run(args = (7usize), setup = setup_native_776d487f54a09943)]
    #[bench::space_run(args = (8usize), setup = setup_native_776d487f54a09943)]
    #[bench::newline_run(args = (9usize), setup = setup_native_776d487f54a09943)]
    #[bench::alternating(args = (10usize), setup = setup_native_776d487f54a09943)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_776d487f54a09943)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_776d487f54a09943)]
    fn native_776d487f54a09943(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_776d487f54a09943"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_776d487f54a09943(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_776D487F54A09943,
        GROUP_NAME,
        "count_rust_dshow_in_0_w_776d487f54a09943"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_776d487f54a09943)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_776d487f54a09943)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_776d487f54a09943)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_776d487f54a09943)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_776d487f54a09943)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_776d487f54a09943)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_776d487f54a09943)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_776d487f54a09943)]
    #[bench::space_run(args = (8usize), setup = setup_rust_776d487f54a09943)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_776d487f54a09943)]
    #[bench::alternating(args = (10usize), setup = setup_rust_776d487f54a09943)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_776d487f54a09943)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_776d487f54a09943)]
    fn rust_776d487f54a09943(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_776d487f54a09943"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_776d487f54a09943(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_776D487F54A09943,
        GROUP_NAME,
        "count_rust_dshow_in_0_w_776d487f54a09943"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_776d487f54a09943)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_776d487f54a09943)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_776d487f54a09943)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_776d487f54a09943)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_776d487f54a09943)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_776d487f54a09943)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_776d487f54a09943)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_776d487f54a09943)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_776d487f54a09943)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_776d487f54a09943)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_776d487f54a09943)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_776d487f54a09943)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_776d487f54a09943)]
    fn reference_776d487f54a09943(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_776d487f54a09943"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1ed1cc432678f95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1ED1CC432678F95,
        GROUP_NAME,
        "count_dotnet_http_ftp_s_s_f1ed1cc432678f95"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1ed1cc432678f95)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1ed1cc432678f95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1ed1cc432678f95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1ed1cc432678f95)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1ed1cc432678f95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1ed1cc432678f95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1ed1cc432678f95)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1ed1cc432678f95)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1ed1cc432678f95)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1ed1cc432678f95)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1ed1cc432678f95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1ed1cc432678f95)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1ed1cc432678f95)]
    fn native_f1ed1cc432678f95(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1ed1cc432678f95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1ed1cc432678f95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1ED1CC432678F95,
        GROUP_NAME,
        "count_rust_http_ftp_s_s_f1ed1cc432678f95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1ed1cc432678f95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1ed1cc432678f95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1ed1cc432678f95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1ed1cc432678f95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1ed1cc432678f95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1ed1cc432678f95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1ed1cc432678f95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1ed1cc432678f95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1ed1cc432678f95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1ed1cc432678f95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1ed1cc432678f95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1ed1cc432678f95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1ed1cc432678f95)]
    fn rust_f1ed1cc432678f95(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1ed1cc432678f95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1ed1cc432678f95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1ED1CC432678F95,
        GROUP_NAME,
        "count_rust_http_ftp_s_s_f1ed1cc432678f95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1ed1cc432678f95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1ed1cc432678f95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1ed1cc432678f95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1ed1cc432678f95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1ed1cc432678f95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1ed1cc432678f95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1ed1cc432678f95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1ed1cc432678f95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1ed1cc432678f95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1ed1cc432678f95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1ed1cc432678f95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1ed1cc432678f95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1ed1cc432678f95)]
    fn reference_f1ed1cc432678f95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1ed1cc432678f95"
        );
        std::hint::black_box(result)
    }
    fn setup_native_42682475e8dcc495(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_42682475E8DCC495,
        GROUP_NAME,
        "count_dotnet_tv_d_42682475e8dcc495"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_42682475e8dcc495)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_42682475e8dcc495)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_42682475e8dcc495)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_42682475e8dcc495)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_42682475e8dcc495)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_42682475e8dcc495)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_42682475e8dcc495)]
    #[bench::zero_run(args = (7usize), setup = setup_native_42682475e8dcc495)]
    #[bench::space_run(args = (8usize), setup = setup_native_42682475e8dcc495)]
    #[bench::newline_run(args = (9usize), setup = setup_native_42682475e8dcc495)]
    #[bench::alternating(args = (10usize), setup = setup_native_42682475e8dcc495)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_42682475e8dcc495)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_42682475e8dcc495)]
    fn native_42682475e8dcc495(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_42682475e8dcc495"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42682475e8dcc495(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_42682475E8DCC495, GROUP_NAME, "count_rust_tv_d_42682475e8dcc495")]
    #[bench::empty(args = (0usize), setup = setup_rust_42682475e8dcc495)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42682475e8dcc495)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42682475e8dcc495)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42682475e8dcc495)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42682475e8dcc495)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42682475e8dcc495)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42682475e8dcc495)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42682475e8dcc495)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42682475e8dcc495)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42682475e8dcc495)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42682475e8dcc495)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42682475e8dcc495)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42682475e8dcc495)]
    fn rust_42682475e8dcc495(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42682475e8dcc495"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42682475e8dcc495(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42682475E8DCC495,
        GROUP_NAME,
        "count_rust_tv_d_42682475e8dcc495"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42682475e8dcc495)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42682475e8dcc495)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42682475e8dcc495)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42682475e8dcc495)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42682475e8dcc495)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42682475e8dcc495)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42682475e8dcc495)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42682475e8dcc495)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42682475e8dcc495)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42682475e8dcc495)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42682475e8dcc495)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42682475e8dcc495)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42682475e8dcc495)]
    fn reference_42682475e8dcc495(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42682475e8dcc495"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e4880e7c2d933ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E4880E7C2D933AD,
        GROUP_NAME,
        "count_dotnet_seasons_s_s_d_8e4880e7c2d933ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e4880e7c2d933ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e4880e7c2d933ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e4880e7c2d933ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e4880e7c2d933ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e4880e7c2d933ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e4880e7c2d933ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e4880e7c2d933ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e4880e7c2d933ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e4880e7c2d933ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e4880e7c2d933ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e4880e7c2d933ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e4880e7c2d933ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e4880e7c2d933ad)]
    fn native_8e4880e7c2d933ad(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e4880e7c2d933ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e4880e7c2d933ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E4880E7C2D933AD,
        GROUP_NAME,
        "count_rust_seasons_s_s_d_8e4880e7c2d933ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e4880e7c2d933ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e4880e7c2d933ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e4880e7c2d933ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e4880e7c2d933ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e4880e7c2d933ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e4880e7c2d933ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e4880e7c2d933ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e4880e7c2d933ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e4880e7c2d933ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e4880e7c2d933ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e4880e7c2d933ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e4880e7c2d933ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e4880e7c2d933ad)]
    fn rust_8e4880e7c2d933ad(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e4880e7c2d933ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e4880e7c2d933ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E4880E7C2D933AD,
        GROUP_NAME,
        "count_rust_seasons_s_s_d_8e4880e7c2d933ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e4880e7c2d933ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e4880e7c2d933ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e4880e7c2d933ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e4880e7c2d933ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e4880e7c2d933ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e4880e7c2d933ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e4880e7c2d933ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e4880e7c2d933ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e4880e7c2d933ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e4880e7c2d933ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e4880e7c2d933ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e4880e7c2d933ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e4880e7c2d933ad)]
    fn reference_8e4880e7c2d933ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e4880e7c2d933ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f5ad3b4e03cf42a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F5AD3B4E03CF42A,
        GROUP_NAME,
        "count_dotnet_a_2_b_2_1f5ad3b4e03cf42a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f5ad3b4e03cf42a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f5ad3b4e03cf42a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f5ad3b4e03cf42a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f5ad3b4e03cf42a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f5ad3b4e03cf42a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f5ad3b4e03cf42a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f5ad3b4e03cf42a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f5ad3b4e03cf42a)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f5ad3b4e03cf42a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f5ad3b4e03cf42a)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f5ad3b4e03cf42a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f5ad3b4e03cf42a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f5ad3b4e03cf42a)]
    fn native_1f5ad3b4e03cf42a(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f5ad3b4e03cf42a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f5ad3b4e03cf42a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F5AD3B4E03CF42A,
        GROUP_NAME,
        "count_rust_a_2_b_2_1f5ad3b4e03cf42a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f5ad3b4e03cf42a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f5ad3b4e03cf42a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f5ad3b4e03cf42a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f5ad3b4e03cf42a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f5ad3b4e03cf42a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f5ad3b4e03cf42a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f5ad3b4e03cf42a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f5ad3b4e03cf42a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f5ad3b4e03cf42a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f5ad3b4e03cf42a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f5ad3b4e03cf42a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f5ad3b4e03cf42a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f5ad3b4e03cf42a)]
    fn rust_1f5ad3b4e03cf42a(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f5ad3b4e03cf42a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f5ad3b4e03cf42a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F5AD3B4E03CF42A,
        GROUP_NAME,
        "count_rust_a_2_b_2_1f5ad3b4e03cf42a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f5ad3b4e03cf42a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f5ad3b4e03cf42a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f5ad3b4e03cf42a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f5ad3b4e03cf42a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f5ad3b4e03cf42a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f5ad3b4e03cf42a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f5ad3b4e03cf42a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f5ad3b4e03cf42a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f5ad3b4e03cf42a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f5ad3b4e03cf42a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f5ad3b4e03cf42a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f5ad3b4e03cf42a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f5ad3b4e03cf42a)]
    fn reference_1f5ad3b4e03cf42a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f5ad3b4e03cf42a"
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
                criterion::BenchmarkId::new(NATIVE_66F1B6CCD7B96547.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66f1b6ccd7b96547(regime);
                    bencher.iter(|| native_66f1b6ccd7b96547(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66F1B6CCD7B96547.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66f1b6ccd7b96547(regime);
                    bencher.iter(|| rust_66f1b6ccd7b96547(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66F1B6CCD7B96547.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66f1b6ccd7b96547(regime);
                    bencher.iter(|| reference_66f1b6ccd7b96547(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03CF6AA9B968CF2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03cf6aa9b968cf2f(regime);
                    bencher.iter(|| native_03cf6aa9b968cf2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03CF6AA9B968CF2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03cf6aa9b968cf2f(regime);
                    bencher.iter(|| rust_03cf6aa9b968cf2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03CF6AA9B968CF2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03cf6aa9b968cf2f(regime);
                    bencher.iter(|| reference_03cf6aa9b968cf2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3CF9157FCDB0FC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3cf9157fcdb0fc0(regime);
                    bencher.iter(|| native_a3cf9157fcdb0fc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3CF9157FCDB0FC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3cf9157fcdb0fc0(regime);
                    bencher.iter(|| rust_a3cf9157fcdb0fc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3CF9157FCDB0FC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3cf9157fcdb0fc0(regime);
                    bencher.iter(|| reference_a3cf9157fcdb0fc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_27513DB4944F1ADD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27513db4944f1add(regime);
                    bencher.iter(|| native_27513db4944f1add(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27513DB4944F1ADD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27513db4944f1add(regime);
                    bencher.iter(|| rust_27513db4944f1add(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27513DB4944F1ADD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27513db4944f1add(regime);
                    bencher.iter(|| reference_27513db4944f1add(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C76809C8A3608DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c76809c8a3608df(regime);
                    bencher.iter(|| native_8c76809c8a3608df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C76809C8A3608DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c76809c8a3608df(regime);
                    bencher.iter(|| rust_8c76809c8a3608df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C76809C8A3608DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c76809c8a3608df(regime);
                    bencher.iter(|| reference_8c76809c8a3608df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_459183774AC07FF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_459183774ac07ff7(regime);
                    bencher.iter(|| native_459183774ac07ff7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_459183774AC07FF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_459183774ac07ff7(regime);
                    bencher.iter(|| rust_459183774ac07ff7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_459183774AC07FF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_459183774ac07ff7(regime);
                    bencher.iter(|| reference_459183774ac07ff7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CDA9EDA0CA351F58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cda9eda0ca351f58(regime);
                    bencher.iter(|| native_cda9eda0ca351f58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CDA9EDA0CA351F58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cda9eda0ca351f58(regime);
                    bencher.iter(|| rust_cda9eda0ca351f58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CDA9EDA0CA351F58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cda9eda0ca351f58(regime);
                    bencher.iter(|| reference_cda9eda0ca351f58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72FD6559EEBD1273.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72fd6559eebd1273(regime);
                    bencher.iter(|| native_72fd6559eebd1273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72FD6559EEBD1273.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72fd6559eebd1273(regime);
                    bencher.iter(|| rust_72fd6559eebd1273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72FD6559EEBD1273.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72fd6559eebd1273(regime);
                    bencher.iter(|| reference_72fd6559eebd1273(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FFC0E007A13D2B5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ffc0e007a13d2b5b(regime);
                    bencher.iter(|| native_ffc0e007a13d2b5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFC0E007A13D2B5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffc0e007a13d2b5b(regime);
                    bencher.iter(|| rust_ffc0e007a13d2b5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFC0E007A13D2B5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffc0e007a13d2b5b(regime);
                    bencher.iter(|| reference_ffc0e007a13d2b5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC600EF418088E27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc600ef418088e27(regime);
                    bencher.iter(|| native_fc600ef418088e27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC600EF418088E27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc600ef418088e27(regime);
                    bencher.iter(|| rust_fc600ef418088e27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC600EF418088E27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc600ef418088e27(regime);
                    bencher.iter(|| reference_fc600ef418088e27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E708728A52142014.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e708728a52142014(regime);
                    bencher.iter(|| native_e708728a52142014(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E708728A52142014.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e708728a52142014(regime);
                    bencher.iter(|| rust_e708728a52142014(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E708728A52142014.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e708728a52142014(regime);
                    bencher.iter(|| reference_e708728a52142014(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2071D3441FA02751.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2071d3441fa02751(regime);
                    bencher.iter(|| native_2071d3441fa02751(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2071D3441FA02751.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2071d3441fa02751(regime);
                    bencher.iter(|| rust_2071d3441fa02751(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2071D3441FA02751.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2071d3441fa02751(regime);
                    bencher.iter(|| reference_2071d3441fa02751(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D14E1A2EFA6A60C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d14e1a2efa6a60c1(regime);
                    bencher.iter(|| native_d14e1a2efa6a60c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D14E1A2EFA6A60C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d14e1a2efa6a60c1(regime);
                    bencher.iter(|| rust_d14e1a2efa6a60c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D14E1A2EFA6A60C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d14e1a2efa6a60c1(regime);
                    bencher.iter(|| reference_d14e1a2efa6a60c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A1A85455583F9D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a1a85455583f9d5(regime);
                    bencher.iter(|| rust_8a1a85455583f9d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A1A85455583F9D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a1a85455583f9d5(regime);
                    bencher.iter(|| reference_8a1a85455583f9d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9507002037699D86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9507002037699d86(regime);
                    bencher.iter(|| native_9507002037699d86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9507002037699D86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9507002037699d86(regime);
                    bencher.iter(|| rust_9507002037699d86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9507002037699D86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9507002037699d86(regime);
                    bencher.iter(|| reference_9507002037699d86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D79C3EFC040ED8DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d79c3efc040ed8df(regime);
                    bencher.iter(|| native_d79c3efc040ed8df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D79C3EFC040ED8DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d79c3efc040ed8df(regime);
                    bencher.iter(|| rust_d79c3efc040ed8df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D79C3EFC040ED8DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d79c3efc040ed8df(regime);
                    bencher.iter(|| reference_d79c3efc040ed8df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94C71E3E67AD4339.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94c71e3e67ad4339(regime);
                    bencher.iter(|| native_94c71e3e67ad4339(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94C71E3E67AD4339.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94c71e3e67ad4339(regime);
                    bencher.iter(|| rust_94c71e3e67ad4339(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94C71E3E67AD4339.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94c71e3e67ad4339(regime);
                    bencher.iter(|| reference_94c71e3e67ad4339(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_415757F03212A9A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_415757f03212a9a0(regime);
                    bencher.iter(|| native_415757f03212a9a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_415757F03212A9A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_415757f03212a9a0(regime);
                    bencher.iter(|| rust_415757f03212a9a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_415757F03212A9A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_415757f03212a9a0(regime);
                    bencher.iter(|| reference_415757f03212a9a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A27CEE3A091D98CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a27cee3a091d98ca(regime);
                    bencher.iter(|| native_a27cee3a091d98ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A27CEE3A091D98CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a27cee3a091d98ca(regime);
                    bencher.iter(|| rust_a27cee3a091d98ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A27CEE3A091D98CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a27cee3a091d98ca(regime);
                    bencher.iter(|| reference_a27cee3a091d98ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_120E35E14D7D003A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_120e35e14d7d003a(regime);
                    bencher.iter(|| native_120e35e14d7d003a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_120E35E14D7D003A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_120e35e14d7d003a(regime);
                    bencher.iter(|| rust_120e35e14d7d003a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_120E35E14D7D003A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_120e35e14d7d003a(regime);
                    bencher.iter(|| reference_120e35e14d7d003a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA226919A81534AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea226919a81534ae(regime);
                    bencher.iter(|| native_ea226919a81534ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA226919A81534AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea226919a81534ae(regime);
                    bencher.iter(|| rust_ea226919a81534ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA226919A81534AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea226919a81534ae(regime);
                    bencher.iter(|| reference_ea226919a81534ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2295A43C245E008.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2295a43c245e008(regime);
                    bencher.iter(|| rust_d2295a43c245e008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2295A43C245E008.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2295a43c245e008(regime);
                    bencher.iter(|| reference_d2295a43c245e008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB354163C8FF1385.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb354163c8ff1385(regime);
                    bencher.iter(|| rust_eb354163c8ff1385(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB354163C8FF1385.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb354163c8ff1385(regime);
                    bencher.iter(|| reference_eb354163c8ff1385(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E889369A335F932.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e889369a335f932(regime);
                    bencher.iter(|| native_8e889369a335f932(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E889369A335F932.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e889369a335f932(regime);
                    bencher.iter(|| rust_8e889369a335f932(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E889369A335F932.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e889369a335f932(regime);
                    bencher.iter(|| reference_8e889369a335f932(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_531C2244F9CBA4EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_531c2244f9cba4eb(regime);
                    bencher.iter(|| native_531c2244f9cba4eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_531C2244F9CBA4EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_531c2244f9cba4eb(regime);
                    bencher.iter(|| rust_531c2244f9cba4eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_531C2244F9CBA4EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_531c2244f9cba4eb(regime);
                    bencher.iter(|| reference_531c2244f9cba4eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0691FD2026BF029F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0691fd2026bf029f(regime);
                    bencher.iter(|| native_0691fd2026bf029f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0691FD2026BF029F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0691fd2026bf029f(regime);
                    bencher.iter(|| rust_0691fd2026bf029f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0691FD2026BF029F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0691fd2026bf029f(regime);
                    bencher.iter(|| reference_0691fd2026bf029f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B2F53B05DE91DC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b2f53b05de91dc9(regime);
                    bencher.iter(|| native_7b2f53b05de91dc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B2F53B05DE91DC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b2f53b05de91dc9(regime);
                    bencher.iter(|| rust_7b2f53b05de91dc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B2F53B05DE91DC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b2f53b05de91dc9(regime);
                    bencher.iter(|| reference_7b2f53b05de91dc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_776D487F54A09943.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_776d487f54a09943(regime);
                    bencher.iter(|| native_776d487f54a09943(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_776D487F54A09943.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_776d487f54a09943(regime);
                    bencher.iter(|| rust_776d487f54a09943(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_776D487F54A09943.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_776d487f54a09943(regime);
                    bencher.iter(|| reference_776d487f54a09943(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1ED1CC432678F95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1ed1cc432678f95(regime);
                    bencher.iter(|| native_f1ed1cc432678f95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1ED1CC432678F95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1ed1cc432678f95(regime);
                    bencher.iter(|| rust_f1ed1cc432678f95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1ED1CC432678F95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1ed1cc432678f95(regime);
                    bencher.iter(|| reference_f1ed1cc432678f95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_42682475E8DCC495.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_42682475e8dcc495(regime);
                    bencher.iter(|| native_42682475e8dcc495(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42682475E8DCC495.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42682475e8dcc495(regime);
                    bencher.iter(|| rust_42682475e8dcc495(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42682475E8DCC495.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42682475e8dcc495(regime);
                    bencher.iter(|| reference_42682475e8dcc495(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E4880E7C2D933AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e4880e7c2d933ad(regime);
                    bencher.iter(|| native_8e4880e7c2d933ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E4880E7C2D933AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e4880e7c2d933ad(regime);
                    bencher.iter(|| rust_8e4880e7c2d933ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E4880E7C2D933AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e4880e7c2d933ad(regime);
                    bencher.iter(|| reference_8e4880e7c2d933ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F5AD3B4E03CF42A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f5ad3b4e03cf42a(regime);
                    bencher.iter(|| native_1f5ad3b4e03cf42a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F5AD3B4E03CF42A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f5ad3b4e03cf42a(regime);
                    bencher.iter(|| rust_1f5ad3b4e03cf42a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F5AD3B4E03CF42A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f5ad3b4e03cf42a(regime);
                    bencher.iter(|| reference_1f5ad3b4e03cf42a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_66F1B6CCD7B96547 , RUST_66F1B6CCD7B96547 , REFERENCE_66F1B6CCD7B96547 , NATIVE_03CF6AA9B968CF2F , RUST_03CF6AA9B968CF2F , REFERENCE_03CF6AA9B968CF2F , NATIVE_A3CF9157FCDB0FC0 , RUST_A3CF9157FCDB0FC0 , REFERENCE_A3CF9157FCDB0FC0 , NATIVE_27513DB4944F1ADD , RUST_27513DB4944F1ADD , REFERENCE_27513DB4944F1ADD , NATIVE_8C76809C8A3608DF , RUST_8C76809C8A3608DF , REFERENCE_8C76809C8A3608DF , NATIVE_459183774AC07FF7 , RUST_459183774AC07FF7 , REFERENCE_459183774AC07FF7 , NATIVE_CDA9EDA0CA351F58 , RUST_CDA9EDA0CA351F58 , REFERENCE_CDA9EDA0CA351F58 , NATIVE_72FD6559EEBD1273 , RUST_72FD6559EEBD1273 , REFERENCE_72FD6559EEBD1273 , NATIVE_FFC0E007A13D2B5B , RUST_FFC0E007A13D2B5B , REFERENCE_FFC0E007A13D2B5B , NATIVE_FC600EF418088E27 , RUST_FC600EF418088E27 , REFERENCE_FC600EF418088E27 , NATIVE_E708728A52142014 , RUST_E708728A52142014 , REFERENCE_E708728A52142014 , NATIVE_2071D3441FA02751 , RUST_2071D3441FA02751 , REFERENCE_2071D3441FA02751 , NATIVE_D14E1A2EFA6A60C1 , RUST_D14E1A2EFA6A60C1 , REFERENCE_D14E1A2EFA6A60C1 , RUST_8A1A85455583F9D5 , REFERENCE_8A1A85455583F9D5 , NATIVE_9507002037699D86 , RUST_9507002037699D86 , REFERENCE_9507002037699D86 , NATIVE_D79C3EFC040ED8DF , RUST_D79C3EFC040ED8DF , REFERENCE_D79C3EFC040ED8DF , NATIVE_94C71E3E67AD4339 , RUST_94C71E3E67AD4339 , REFERENCE_94C71E3E67AD4339 , NATIVE_415757F03212A9A0 , RUST_415757F03212A9A0 , REFERENCE_415757F03212A9A0 , NATIVE_A27CEE3A091D98CA , RUST_A27CEE3A091D98CA , REFERENCE_A27CEE3A091D98CA , NATIVE_120E35E14D7D003A , RUST_120E35E14D7D003A , REFERENCE_120E35E14D7D003A , NATIVE_EA226919A81534AE , RUST_EA226919A81534AE , REFERENCE_EA226919A81534AE , RUST_D2295A43C245E008 , REFERENCE_D2295A43C245E008 , RUST_EB354163C8FF1385 , REFERENCE_EB354163C8FF1385 , NATIVE_8E889369A335F932 , RUST_8E889369A335F932 , REFERENCE_8E889369A335F932 , NATIVE_531C2244F9CBA4EB , RUST_531C2244F9CBA4EB , REFERENCE_531C2244F9CBA4EB , NATIVE_0691FD2026BF029F , RUST_0691FD2026BF029F , REFERENCE_0691FD2026BF029F , NATIVE_7B2F53B05DE91DC9 , RUST_7B2F53B05DE91DC9 , REFERENCE_7B2F53B05DE91DC9 , NATIVE_776D487F54A09943 , RUST_776D487F54A09943 , REFERENCE_776D487F54A09943 , NATIVE_F1ED1CC432678F95 , RUST_F1ED1CC432678F95 , REFERENCE_F1ED1CC432678F95 , NATIVE_42682475E8DCC495 , RUST_42682475E8DCC495 , REFERENCE_42682475E8DCC495 , NATIVE_8E4880E7C2D933AD , RUST_8E4880E7C2D933AD , REFERENCE_8E4880E7C2D933AD , NATIVE_1F5AD3B4E03CF42A , RUST_1F5AD3B4E03CF42A , REFERENCE_1F5AD3B4E03CF42A] , } , } ,);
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
