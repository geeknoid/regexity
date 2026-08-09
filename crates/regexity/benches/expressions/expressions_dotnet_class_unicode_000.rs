//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_class_unicode_000";
regexity::regex!(Native0, "\\.(\\d)", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\.(\\d)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\\\(?<replacer>.)", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\\\(?<replacer>.)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\\\.(<letter>\\\\w)", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\\\.(<letter>\\\\w)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "Commands.Common", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "Commands.Common", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "/agents/v1.0", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "/agents/v1.0", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "licensedata.json", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "licensedata.json", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "license.txt", dialect = DotNet);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "license.txt", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\p{Pd}", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\p{Pd}", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[^0-9a-zA-Z\\-_.]", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[^0-9a-zA-Z\\-_.]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[\\u0060\\u00B4\\u2018\\u2019]", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[\\u0060\\u00B4\\u2018\\u2019]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "['.\\u0060\\u00B4\\u2018\\u2019]",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "['.\\u0060\\u00B4\\u2018\\u2019]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[^0-9a-fA-F]", dialect = DotNet);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[^0-9a-fA-F]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[^a-z ]", dialect = DotNet);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[^a-z ]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[^A-Za-z0-9_.]", dialect = DotNet);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[^A-Za-z0-9_.]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[^\\p{L}\\p{N}\\s]", dialect = DotNet);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[^\\p{L}\\p{N}\\s]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\p{IsArabic}|\\p{IsArmenian}|\\p{IsHebrew}|\\p{IsSyriac}|\\p{IsThaana}",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\p{IsArabic}|\\p{IsArmenian}|\\p{IsHebrew}|\\p{IsSyriac}|\\p{IsThaana}",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[^A-Za-z0-9_]", dialect = DotNet);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[^A-Za-z0-9_]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[^\\w_]", dialect = DotNet);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[^\\w_]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "[\\r\\n\\t\\u0085\\u2028\\u2029]",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[\\r\\n\\t\\u0085\\u2028\\u2029]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[\\s@=/]", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[\\s@=/]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "[\\u0000-\\u0008\\u000A-\\u001F\\u0100-\\uFFFF]",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "[\\u0000-\\u0008\\u000A-\\u001F\\u0100-\\uFFFF]",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[^0-9A-Za-z_]", dialect = DotNet);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[^0-9A-Za-z_]", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "[^\\x09\\x0A\\x0D\\u0020-\\uD7FF\\uE000-\\uFFFD]",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "[^\\x09\\x0A\\x0D\\u0020-\\uD7FF\\uE000-\\uFFFD]",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
static ENTRIES: [support::Entry; 23usize] = [
    support::Entry {
        local: 0usize,
        index: 6629usize,
        id: "04271bc8332349cc",
        pattern: "\\.(\\d)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/tasks/AndroidAppBuilder/ApkBuilder.cs",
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
        index: 7472usize,
        id: "f1827935783dcba5",
        pattern: "\\\\(?<replacer>.)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Glob/GlobMatcher.cs",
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
        index: 7500usize,
        id: "ed501256ff2e2899",
        pattern: "\\\\.(<letter>\\\\w)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Refiners/RubyRefiner.cs",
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
        index: 4777usize,
        id: "082bd6885398effe",
        pattern: "Commands.Common",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/tools/StaticAnalysis/HelpAnalyzer/HelpAnalyzer.cs",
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
        index: 3613usize,
        id: "4f5d8ead49c2b466",
        pattern: "/agents/v1.0",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/InternalUtilities/azure/workflow/UriExtensions.cs",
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
        index: 13513usize,
        id: "a478993cb14fbcc0",
        pattern: "licensedata.json",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/License/LicenseReader.cs",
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
        index: 13512usize,
        id: "ceecb92520384912",
        pattern: "license.txt",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/License/LicenseReader.cs",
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
        index: 8120usize,
        id: "1b5f3ab0bac3df55",
        pattern: "\\p{Pd}",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
        index: 5915usize,
        id: "1f766f37b63b63ab",
        pattern: "[^0-9a-zA-Z\\-_.]",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Utility/UrlEncoding.cs",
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
        index: 5776usize,
        id: "24a515f55fc63aac",
        pattern: "[\\u0060\\u00B4\\u2018\\u2019]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Models/TorznabQuery.cs",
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
        index: 5385usize,
        id: "2591593a83f2e323",
        pattern: "['.\\u0060\\u00B4\\u2018\\u2019]",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/IndexerSearch/Definitions/SearchCriteriaBase.cs",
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
        index: 5912usize,
        id: "3006bc9df97aaf21",
        pattern: "[^0-9a-fA-F]",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.HelpersLib/Cryptographic/TranslatorHelper.cs",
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
        index: 6048usize,
        id: "397ecaaea3eaf38b",
        pattern: "[^a-z ]",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/HealthCheck/HealthCheck.cs",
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
        index: 5947usize,
        id: "67e5df8323aa12f6",
        pattern: "[^A-Za-z0-9_.]",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/ReleaseBuilder/WixHeatBuilder.cs",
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
        index: 5993usize,
        id: "69c9a674fe03ba1e",
        pattern: "[^\\p{L}\\p{N}\\s]",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/src/Jellyfin.Extensions/StringExtensions.cs",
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
        index: 8113usize,
        id: "77981fd17bdd0a57",
        pattern: "\\p{IsArabic}|\\p{IsArmenian}|\\p{IsHebrew}|\\p{IsSyriac}|\\p{IsThaana}",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/src/Jellyfin.Drawing.Skia/StripCollageBuilder.cs",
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
        index: 5950usize,
        id: "78cc62c28223fa92",
        pattern: "[^A-Za-z0-9_]",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/mono/browser/debugger/BrowserDebugProxy/EvaluateExpression.cs",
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
        index: 6028usize,
        id: "8d5f79dc5455bf09",
        pattern: "[^\\w_]",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/mkbundle/mkbundle.cs",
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
        index: 5712usize,
        id: "974e694edb880b78",
        pattern: "[\\r\\n\\t\\u0085\\u2028\\u2029]",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Extensions/OpenApiUrlTreeNodeExtensions.cs",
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
        index: 5736usize,
        id: "aa17603fe49c597c",
        pattern: "[\\s@=/]",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Cli/Microsoft.DotNet.FileBasedPrograms/FileLevelDirectiveHelpers.cs",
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
        index: 5764usize,
        id: "b094722d3023f481",
        pattern: "[\\u0000-\\u0008\\u000A-\\u001F\\u0100-\\uFFFF]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AudioBookBay.cs",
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
        index: 5907usize,
        id: "b54b0209ab5af932",
        pattern: "[^0-9A-Za-z_]",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/SemanticKernel.Core/Functions/KernelPluginFactory.cs",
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
        index: 6034usize,
        id: "cfced97f146c237d",
        pattern: "[^\\x09\\x0A\\x0D\\u0020-\\uD7FF\\uE000-\\uFFFD]",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Indexers/XmlCleaner.cs",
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
];
mod measurements {
    use super::*;
    fn setup_rust_04271bc8332349cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_04271BC8332349CC, GROUP_NAME, "count_rust_d_04271bc8332349cc")]
    #[bench::empty(args = (0usize), setup = setup_rust_04271bc8332349cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04271bc8332349cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04271bc8332349cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04271bc8332349cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04271bc8332349cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04271bc8332349cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04271bc8332349cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04271bc8332349cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04271bc8332349cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04271bc8332349cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04271bc8332349cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04271bc8332349cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04271bc8332349cc)]
    fn rust_04271bc8332349cc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04271bc8332349cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04271bc8332349cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04271BC8332349CC,
        GROUP_NAME,
        "count_rust_d_04271bc8332349cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04271bc8332349cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04271bc8332349cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04271bc8332349cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04271bc8332349cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04271bc8332349cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04271bc8332349cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04271bc8332349cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04271bc8332349cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04271bc8332349cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04271bc8332349cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04271bc8332349cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04271bc8332349cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04271bc8332349cc)]
    fn reference_04271bc8332349cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04271bc8332349cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1827935783dcba5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1827935783DCBA5,
        GROUP_NAME,
        "count_rust_replacer_f1827935783dcba5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1827935783dcba5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1827935783dcba5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1827935783dcba5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1827935783dcba5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1827935783dcba5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1827935783dcba5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1827935783dcba5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1827935783dcba5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1827935783dcba5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1827935783dcba5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1827935783dcba5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1827935783dcba5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1827935783dcba5)]
    fn rust_f1827935783dcba5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1827935783dcba5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1827935783dcba5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1827935783DCBA5,
        GROUP_NAME,
        "count_rust_replacer_f1827935783dcba5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1827935783dcba5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1827935783dcba5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1827935783dcba5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1827935783dcba5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1827935783dcba5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1827935783dcba5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1827935783dcba5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1827935783dcba5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1827935783dcba5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1827935783dcba5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1827935783dcba5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1827935783dcba5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1827935783dcba5)]
    fn reference_f1827935783dcba5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1827935783dcba5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed501256ff2e2899(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED501256FF2E2899,
        GROUP_NAME,
        "count_rust_letter_w_ed501256ff2e2899"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed501256ff2e2899)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed501256ff2e2899)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed501256ff2e2899)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed501256ff2e2899)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed501256ff2e2899)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed501256ff2e2899)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed501256ff2e2899)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed501256ff2e2899)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed501256ff2e2899)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed501256ff2e2899)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed501256ff2e2899)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed501256ff2e2899)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed501256ff2e2899)]
    fn rust_ed501256ff2e2899(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed501256ff2e2899"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed501256ff2e2899(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED501256FF2E2899,
        GROUP_NAME,
        "count_rust_letter_w_ed501256ff2e2899"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed501256ff2e2899)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed501256ff2e2899)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed501256ff2e2899)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed501256ff2e2899)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed501256ff2e2899)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed501256ff2e2899)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed501256ff2e2899)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed501256ff2e2899)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed501256ff2e2899)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed501256ff2e2899)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed501256ff2e2899)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed501256ff2e2899)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed501256ff2e2899)]
    fn reference_ed501256ff2e2899(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed501256ff2e2899"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_082bd6885398effe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_082BD6885398EFFE,
        GROUP_NAME,
        "count_rust_commands_common_082bd6885398effe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_082bd6885398effe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_082bd6885398effe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_082bd6885398effe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_082bd6885398effe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_082bd6885398effe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_082bd6885398effe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_082bd6885398effe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_082bd6885398effe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_082bd6885398effe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_082bd6885398effe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_082bd6885398effe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_082bd6885398effe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_082bd6885398effe)]
    fn rust_082bd6885398effe(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_082bd6885398effe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_082bd6885398effe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_082BD6885398EFFE,
        GROUP_NAME,
        "count_rust_commands_common_082bd6885398effe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_082bd6885398effe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_082bd6885398effe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_082bd6885398effe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_082bd6885398effe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_082bd6885398effe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_082bd6885398effe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_082bd6885398effe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_082bd6885398effe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_082bd6885398effe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_082bd6885398effe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_082bd6885398effe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_082bd6885398effe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_082bd6885398effe)]
    fn reference_082bd6885398effe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_082bd6885398effe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f5d8ead49c2b466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F5D8EAD49C2B466,
        GROUP_NAME,
        "count_rust_agents_v1_0_4f5d8ead49c2b466"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f5d8ead49c2b466)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f5d8ead49c2b466)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f5d8ead49c2b466)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f5d8ead49c2b466)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f5d8ead49c2b466)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f5d8ead49c2b466)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f5d8ead49c2b466)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f5d8ead49c2b466)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f5d8ead49c2b466)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f5d8ead49c2b466)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f5d8ead49c2b466)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f5d8ead49c2b466)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f5d8ead49c2b466)]
    fn rust_4f5d8ead49c2b466(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f5d8ead49c2b466"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f5d8ead49c2b466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F5D8EAD49C2B466,
        GROUP_NAME,
        "count_rust_agents_v1_0_4f5d8ead49c2b466"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f5d8ead49c2b466)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f5d8ead49c2b466)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f5d8ead49c2b466)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f5d8ead49c2b466)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f5d8ead49c2b466)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f5d8ead49c2b466)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f5d8ead49c2b466)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f5d8ead49c2b466)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f5d8ead49c2b466)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f5d8ead49c2b466)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f5d8ead49c2b466)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f5d8ead49c2b466)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f5d8ead49c2b466)]
    fn reference_4f5d8ead49c2b466(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f5d8ead49c2b466"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a478993cb14fbcc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A478993CB14FBCC0,
        GROUP_NAME,
        "count_rust_licensedata_json_a478993cb14fbcc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a478993cb14fbcc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a478993cb14fbcc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a478993cb14fbcc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a478993cb14fbcc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a478993cb14fbcc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a478993cb14fbcc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a478993cb14fbcc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a478993cb14fbcc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a478993cb14fbcc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a478993cb14fbcc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a478993cb14fbcc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a478993cb14fbcc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a478993cb14fbcc0)]
    fn rust_a478993cb14fbcc0(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a478993cb14fbcc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a478993cb14fbcc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A478993CB14FBCC0,
        GROUP_NAME,
        "count_rust_licensedata_json_a478993cb14fbcc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a478993cb14fbcc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a478993cb14fbcc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a478993cb14fbcc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a478993cb14fbcc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a478993cb14fbcc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a478993cb14fbcc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a478993cb14fbcc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a478993cb14fbcc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a478993cb14fbcc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a478993cb14fbcc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a478993cb14fbcc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a478993cb14fbcc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a478993cb14fbcc0)]
    fn reference_a478993cb14fbcc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a478993cb14fbcc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ceecb92520384912(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEECB92520384912,
        GROUP_NAME,
        "count_rust_license_txt_ceecb92520384912"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ceecb92520384912)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ceecb92520384912)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ceecb92520384912)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ceecb92520384912)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ceecb92520384912)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ceecb92520384912)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ceecb92520384912)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ceecb92520384912)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ceecb92520384912)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ceecb92520384912)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ceecb92520384912)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ceecb92520384912)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ceecb92520384912)]
    fn rust_ceecb92520384912(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ceecb92520384912"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ceecb92520384912(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEECB92520384912,
        GROUP_NAME,
        "count_rust_license_txt_ceecb92520384912"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ceecb92520384912)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ceecb92520384912)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ceecb92520384912)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ceecb92520384912)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ceecb92520384912)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ceecb92520384912)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ceecb92520384912)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ceecb92520384912)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ceecb92520384912)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ceecb92520384912)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ceecb92520384912)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ceecb92520384912)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ceecb92520384912)]
    fn reference_ceecb92520384912(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ceecb92520384912"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b5f3ab0bac3df55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1B5F3AB0BAC3DF55, GROUP_NAME, "count_rust_p_pd_1b5f3ab0bac3df55")]
    #[bench::empty(args = (0usize), setup = setup_rust_1b5f3ab0bac3df55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b5f3ab0bac3df55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b5f3ab0bac3df55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b5f3ab0bac3df55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b5f3ab0bac3df55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b5f3ab0bac3df55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b5f3ab0bac3df55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b5f3ab0bac3df55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b5f3ab0bac3df55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b5f3ab0bac3df55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b5f3ab0bac3df55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b5f3ab0bac3df55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b5f3ab0bac3df55)]
    fn rust_1b5f3ab0bac3df55(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b5f3ab0bac3df55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b5f3ab0bac3df55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B5F3AB0BAC3DF55,
        GROUP_NAME,
        "count_rust_p_pd_1b5f3ab0bac3df55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b5f3ab0bac3df55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b5f3ab0bac3df55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b5f3ab0bac3df55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b5f3ab0bac3df55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b5f3ab0bac3df55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b5f3ab0bac3df55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b5f3ab0bac3df55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b5f3ab0bac3df55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b5f3ab0bac3df55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b5f3ab0bac3df55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b5f3ab0bac3df55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b5f3ab0bac3df55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b5f3ab0bac3df55)]
    fn reference_1b5f3ab0bac3df55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b5f3ab0bac3df55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f766f37b63b63ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1F766F37B63B63AB,
        GROUP_NAME,
        "count_rust_0_9a_za_z_1f766f37b63b63ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1f766f37b63b63ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f766f37b63b63ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f766f37b63b63ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f766f37b63b63ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f766f37b63b63ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f766f37b63b63ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f766f37b63b63ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f766f37b63b63ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f766f37b63b63ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f766f37b63b63ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f766f37b63b63ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f766f37b63b63ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f766f37b63b63ab)]
    fn rust_1f766f37b63b63ab(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f766f37b63b63ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f766f37b63b63ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F766F37B63B63AB,
        GROUP_NAME,
        "count_rust_0_9a_za_z_1f766f37b63b63ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f766f37b63b63ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f766f37b63b63ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f766f37b63b63ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f766f37b63b63ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f766f37b63b63ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f766f37b63b63ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f766f37b63b63ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f766f37b63b63ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f766f37b63b63ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f766f37b63b63ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f766f37b63b63ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f766f37b63b63ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f766f37b63b63ab)]
    fn reference_1f766f37b63b63ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f766f37b63b63ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24a515f55fc63aac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24A515F55FC63AAC,
        GROUP_NAME,
        "count_rust_u0060_u00b4_u2018_u2019_24a515f55fc63aac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24a515f55fc63aac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24a515f55fc63aac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24a515f55fc63aac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24a515f55fc63aac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24a515f55fc63aac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24a515f55fc63aac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24a515f55fc63aac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24a515f55fc63aac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24a515f55fc63aac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24a515f55fc63aac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24a515f55fc63aac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24a515f55fc63aac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24a515f55fc63aac)]
    fn rust_24a515f55fc63aac(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24a515f55fc63aac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24a515f55fc63aac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24A515F55FC63AAC,
        GROUP_NAME,
        "count_rust_u0060_u00b4_u2018_u2019_24a515f55fc63aac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24a515f55fc63aac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24a515f55fc63aac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24a515f55fc63aac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24a515f55fc63aac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24a515f55fc63aac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24a515f55fc63aac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24a515f55fc63aac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24a515f55fc63aac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24a515f55fc63aac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24a515f55fc63aac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24a515f55fc63aac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24a515f55fc63aac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24a515f55fc63aac)]
    fn reference_24a515f55fc63aac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24a515f55fc63aac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2591593a83f2e323(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2591593A83F2E323,
        GROUP_NAME,
        "count_rust_u0060_u00b4_u2018_u2019_2591593a83f2e323"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2591593a83f2e323)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2591593a83f2e323)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2591593a83f2e323)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2591593a83f2e323)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2591593a83f2e323)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2591593a83f2e323)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2591593a83f2e323)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2591593a83f2e323)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2591593a83f2e323)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2591593a83f2e323)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2591593a83f2e323)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2591593a83f2e323)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2591593a83f2e323)]
    fn rust_2591593a83f2e323(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2591593a83f2e323"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2591593a83f2e323(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2591593A83F2E323,
        GROUP_NAME,
        "count_rust_u0060_u00b4_u2018_u2019_2591593a83f2e323"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2591593a83f2e323)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2591593a83f2e323)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2591593a83f2e323)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2591593a83f2e323)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2591593a83f2e323)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2591593a83f2e323)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2591593a83f2e323)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2591593a83f2e323)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2591593a83f2e323)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2591593a83f2e323)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2591593a83f2e323)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2591593a83f2e323)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2591593a83f2e323)]
    fn reference_2591593a83f2e323(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2591593a83f2e323"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3006bc9df97aaf21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3006BC9DF97AAF21,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_3006bc9df97aaf21"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3006bc9df97aaf21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3006bc9df97aaf21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3006bc9df97aaf21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3006bc9df97aaf21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3006bc9df97aaf21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3006bc9df97aaf21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3006bc9df97aaf21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3006bc9df97aaf21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3006bc9df97aaf21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3006bc9df97aaf21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3006bc9df97aaf21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3006bc9df97aaf21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3006bc9df97aaf21)]
    fn rust_3006bc9df97aaf21(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3006bc9df97aaf21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3006bc9df97aaf21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3006BC9DF97AAF21,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_3006bc9df97aaf21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3006bc9df97aaf21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3006bc9df97aaf21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3006bc9df97aaf21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3006bc9df97aaf21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3006bc9df97aaf21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3006bc9df97aaf21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3006bc9df97aaf21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3006bc9df97aaf21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3006bc9df97aaf21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3006bc9df97aaf21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3006bc9df97aaf21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3006bc9df97aaf21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3006bc9df97aaf21)]
    fn reference_3006bc9df97aaf21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3006bc9df97aaf21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_397ecaaea3eaf38b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_397ECAAEA3EAF38B, GROUP_NAME, "count_rust_a_z_397ecaaea3eaf38b")]
    #[bench::empty(args = (0usize), setup = setup_rust_397ecaaea3eaf38b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_397ecaaea3eaf38b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_397ecaaea3eaf38b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_397ecaaea3eaf38b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_397ecaaea3eaf38b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_397ecaaea3eaf38b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_397ecaaea3eaf38b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_397ecaaea3eaf38b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_397ecaaea3eaf38b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_397ecaaea3eaf38b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_397ecaaea3eaf38b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_397ecaaea3eaf38b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_397ecaaea3eaf38b)]
    fn rust_397ecaaea3eaf38b(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_397ecaaea3eaf38b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_397ecaaea3eaf38b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_397ECAAEA3EAF38B,
        GROUP_NAME,
        "count_rust_a_z_397ecaaea3eaf38b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_397ecaaea3eaf38b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_397ecaaea3eaf38b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_397ecaaea3eaf38b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_397ecaaea3eaf38b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_397ecaaea3eaf38b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_397ecaaea3eaf38b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_397ecaaea3eaf38b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_397ecaaea3eaf38b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_397ecaaea3eaf38b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_397ecaaea3eaf38b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_397ecaaea3eaf38b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_397ecaaea3eaf38b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_397ecaaea3eaf38b)]
    fn reference_397ecaaea3eaf38b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_397ecaaea3eaf38b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67e5df8323aa12f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67E5DF8323AA12F6,
        GROUP_NAME,
        "count_rust_a_za_z0_9_67e5df8323aa12f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67e5df8323aa12f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67e5df8323aa12f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67e5df8323aa12f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67e5df8323aa12f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67e5df8323aa12f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67e5df8323aa12f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67e5df8323aa12f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67e5df8323aa12f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67e5df8323aa12f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67e5df8323aa12f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67e5df8323aa12f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67e5df8323aa12f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67e5df8323aa12f6)]
    fn rust_67e5df8323aa12f6(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67e5df8323aa12f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67e5df8323aa12f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67E5DF8323AA12F6,
        GROUP_NAME,
        "count_rust_a_za_z0_9_67e5df8323aa12f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67e5df8323aa12f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67e5df8323aa12f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67e5df8323aa12f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67e5df8323aa12f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67e5df8323aa12f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67e5df8323aa12f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67e5df8323aa12f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67e5df8323aa12f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67e5df8323aa12f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67e5df8323aa12f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67e5df8323aa12f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67e5df8323aa12f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67e5df8323aa12f6)]
    fn reference_67e5df8323aa12f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67e5df8323aa12f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69c9a674fe03ba1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69C9A674FE03BA1E,
        GROUP_NAME,
        "count_rust_p_l_p_n_69c9a674fe03ba1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69c9a674fe03ba1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69c9a674fe03ba1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69c9a674fe03ba1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69c9a674fe03ba1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69c9a674fe03ba1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69c9a674fe03ba1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69c9a674fe03ba1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69c9a674fe03ba1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69c9a674fe03ba1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69c9a674fe03ba1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69c9a674fe03ba1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69c9a674fe03ba1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69c9a674fe03ba1e)]
    fn rust_69c9a674fe03ba1e(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69c9a674fe03ba1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69c9a674fe03ba1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69C9A674FE03BA1E,
        GROUP_NAME,
        "count_rust_p_l_p_n_69c9a674fe03ba1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69c9a674fe03ba1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69c9a674fe03ba1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69c9a674fe03ba1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69c9a674fe03ba1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69c9a674fe03ba1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69c9a674fe03ba1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69c9a674fe03ba1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69c9a674fe03ba1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69c9a674fe03ba1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69c9a674fe03ba1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69c9a674fe03ba1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69c9a674fe03ba1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69c9a674fe03ba1e)]
    fn reference_69c9a674fe03ba1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69c9a674fe03ba1e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_77981fd17bdd0a57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_77981FD17BDD0A57,
        GROUP_NAME,
        "count_rust_p_isarabic_p_isarmenian_77981fd17bdd0a57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_77981fd17bdd0a57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_77981fd17bdd0a57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_77981fd17bdd0a57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_77981fd17bdd0a57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_77981fd17bdd0a57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_77981fd17bdd0a57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_77981fd17bdd0a57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_77981fd17bdd0a57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_77981fd17bdd0a57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_77981fd17bdd0a57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_77981fd17bdd0a57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_77981fd17bdd0a57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_77981fd17bdd0a57)]
    fn rust_77981fd17bdd0a57(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_77981fd17bdd0a57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_77981fd17bdd0a57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_77981FD17BDD0A57,
        GROUP_NAME,
        "count_rust_p_isarabic_p_isarmenian_77981fd17bdd0a57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_77981fd17bdd0a57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_77981fd17bdd0a57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_77981fd17bdd0a57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_77981fd17bdd0a57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_77981fd17bdd0a57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_77981fd17bdd0a57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_77981fd17bdd0a57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_77981fd17bdd0a57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_77981fd17bdd0a57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_77981fd17bdd0a57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_77981fd17bdd0a57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_77981fd17bdd0a57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_77981fd17bdd0a57)]
    fn reference_77981fd17bdd0a57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_77981fd17bdd0a57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78cc62c28223fa92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78CC62C28223FA92,
        GROUP_NAME,
        "count_rust_a_za_z0_9_78cc62c28223fa92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78cc62c28223fa92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78cc62c28223fa92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78cc62c28223fa92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78cc62c28223fa92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78cc62c28223fa92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78cc62c28223fa92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78cc62c28223fa92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78cc62c28223fa92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78cc62c28223fa92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78cc62c28223fa92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78cc62c28223fa92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78cc62c28223fa92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78cc62c28223fa92)]
    fn rust_78cc62c28223fa92(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78cc62c28223fa92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78cc62c28223fa92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78CC62C28223FA92,
        GROUP_NAME,
        "count_rust_a_za_z0_9_78cc62c28223fa92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78cc62c28223fa92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78cc62c28223fa92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78cc62c28223fa92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78cc62c28223fa92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78cc62c28223fa92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78cc62c28223fa92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78cc62c28223fa92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78cc62c28223fa92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78cc62c28223fa92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78cc62c28223fa92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78cc62c28223fa92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78cc62c28223fa92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78cc62c28223fa92)]
    fn reference_78cc62c28223fa92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78cc62c28223fa92"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d5f79dc5455bf09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8D5F79DC5455BF09, GROUP_NAME, "count_dotnet_w_8d5f79dc5455bf09")]
    #[bench::empty(args = (0usize), setup = setup_native_8d5f79dc5455bf09)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d5f79dc5455bf09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d5f79dc5455bf09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d5f79dc5455bf09)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d5f79dc5455bf09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d5f79dc5455bf09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d5f79dc5455bf09)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d5f79dc5455bf09)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d5f79dc5455bf09)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d5f79dc5455bf09)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d5f79dc5455bf09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d5f79dc5455bf09)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d5f79dc5455bf09)]
    fn native_8d5f79dc5455bf09(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d5f79dc5455bf09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d5f79dc5455bf09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8D5F79DC5455BF09, GROUP_NAME, "count_rust_w_8d5f79dc5455bf09")]
    #[bench::empty(args = (0usize), setup = setup_rust_8d5f79dc5455bf09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d5f79dc5455bf09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d5f79dc5455bf09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d5f79dc5455bf09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d5f79dc5455bf09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d5f79dc5455bf09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d5f79dc5455bf09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d5f79dc5455bf09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d5f79dc5455bf09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d5f79dc5455bf09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d5f79dc5455bf09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d5f79dc5455bf09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d5f79dc5455bf09)]
    fn rust_8d5f79dc5455bf09(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d5f79dc5455bf09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d5f79dc5455bf09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D5F79DC5455BF09,
        GROUP_NAME,
        "count_rust_w_8d5f79dc5455bf09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d5f79dc5455bf09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d5f79dc5455bf09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d5f79dc5455bf09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d5f79dc5455bf09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d5f79dc5455bf09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d5f79dc5455bf09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d5f79dc5455bf09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d5f79dc5455bf09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d5f79dc5455bf09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d5f79dc5455bf09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d5f79dc5455bf09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d5f79dc5455bf09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d5f79dc5455bf09)]
    fn reference_8d5f79dc5455bf09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d5f79dc5455bf09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_974e694edb880b78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_974E694EDB880B78,
        GROUP_NAME,
        "count_rust_r_n_t_u0085_974e694edb880b78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_974e694edb880b78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_974e694edb880b78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_974e694edb880b78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_974e694edb880b78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_974e694edb880b78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_974e694edb880b78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_974e694edb880b78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_974e694edb880b78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_974e694edb880b78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_974e694edb880b78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_974e694edb880b78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_974e694edb880b78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_974e694edb880b78)]
    fn rust_974e694edb880b78(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_974e694edb880b78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_974e694edb880b78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_974E694EDB880B78,
        GROUP_NAME,
        "count_rust_r_n_t_u0085_974e694edb880b78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_974e694edb880b78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_974e694edb880b78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_974e694edb880b78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_974e694edb880b78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_974e694edb880b78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_974e694edb880b78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_974e694edb880b78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_974e694edb880b78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_974e694edb880b78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_974e694edb880b78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_974e694edb880b78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_974e694edb880b78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_974e694edb880b78)]
    fn reference_974e694edb880b78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_974e694edb880b78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa17603fe49c597c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AA17603FE49C597C, GROUP_NAME, "count_rust_s_aa17603fe49c597c")]
    #[bench::empty(args = (0usize), setup = setup_rust_aa17603fe49c597c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa17603fe49c597c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa17603fe49c597c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa17603fe49c597c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa17603fe49c597c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa17603fe49c597c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa17603fe49c597c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa17603fe49c597c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa17603fe49c597c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa17603fe49c597c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa17603fe49c597c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa17603fe49c597c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa17603fe49c597c)]
    fn rust_aa17603fe49c597c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa17603fe49c597c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa17603fe49c597c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA17603FE49C597C,
        GROUP_NAME,
        "count_rust_s_aa17603fe49c597c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa17603fe49c597c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa17603fe49c597c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa17603fe49c597c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa17603fe49c597c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa17603fe49c597c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa17603fe49c597c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa17603fe49c597c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa17603fe49c597c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa17603fe49c597c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa17603fe49c597c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa17603fe49c597c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa17603fe49c597c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa17603fe49c597c)]
    fn reference_aa17603fe49c597c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa17603fe49c597c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b094722d3023f481(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B094722D3023F481,
        GROUP_NAME,
        "count_rust_u0000_u0008_u000a_u001f_b094722d3023f481"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b094722d3023f481)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b094722d3023f481)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b094722d3023f481)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b094722d3023f481)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b094722d3023f481)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b094722d3023f481)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b094722d3023f481)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b094722d3023f481)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b094722d3023f481)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b094722d3023f481)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b094722d3023f481)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b094722d3023f481)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b094722d3023f481)]
    fn rust_b094722d3023f481(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b094722d3023f481"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b094722d3023f481(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B094722D3023F481,
        GROUP_NAME,
        "count_rust_u0000_u0008_u000a_u001f_b094722d3023f481"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b094722d3023f481)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b094722d3023f481)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b094722d3023f481)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b094722d3023f481)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b094722d3023f481)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b094722d3023f481)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b094722d3023f481)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b094722d3023f481)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b094722d3023f481)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b094722d3023f481)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b094722d3023f481)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b094722d3023f481)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b094722d3023f481)]
    fn reference_b094722d3023f481(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b094722d3023f481"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b54b0209ab5af932(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B54B0209AB5AF932,
        GROUP_NAME,
        "count_rust_0_9a_za_z_b54b0209ab5af932"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b54b0209ab5af932)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b54b0209ab5af932)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b54b0209ab5af932)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b54b0209ab5af932)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b54b0209ab5af932)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b54b0209ab5af932)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b54b0209ab5af932)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b54b0209ab5af932)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b54b0209ab5af932)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b54b0209ab5af932)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b54b0209ab5af932)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b54b0209ab5af932)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b54b0209ab5af932)]
    fn rust_b54b0209ab5af932(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b54b0209ab5af932"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b54b0209ab5af932(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B54B0209AB5AF932,
        GROUP_NAME,
        "count_rust_0_9a_za_z_b54b0209ab5af932"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b54b0209ab5af932)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b54b0209ab5af932)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b54b0209ab5af932)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b54b0209ab5af932)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b54b0209ab5af932)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b54b0209ab5af932)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b54b0209ab5af932)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b54b0209ab5af932)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b54b0209ab5af932)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b54b0209ab5af932)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b54b0209ab5af932)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b54b0209ab5af932)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b54b0209ab5af932)]
    fn reference_b54b0209ab5af932(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b54b0209ab5af932"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cfced97f146c237d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CFCED97F146C237D,
        GROUP_NAME,
        "count_dotnet_x09_x0a_x0d_u0020_cfced97f146c237d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cfced97f146c237d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cfced97f146c237d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cfced97f146c237d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cfced97f146c237d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cfced97f146c237d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cfced97f146c237d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cfced97f146c237d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cfced97f146c237d)]
    #[bench::space_run(args = (8usize), setup = setup_native_cfced97f146c237d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cfced97f146c237d)]
    #[bench::alternating(args = (10usize), setup = setup_native_cfced97f146c237d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cfced97f146c237d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cfced97f146c237d)]
    fn native_cfced97f146c237d(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cfced97f146c237d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cfced97f146c237d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CFCED97F146C237D,
        GROUP_NAME,
        "count_rust_x09_x0a_x0d_u0020_cfced97f146c237d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cfced97f146c237d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cfced97f146c237d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cfced97f146c237d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cfced97f146c237d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cfced97f146c237d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cfced97f146c237d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cfced97f146c237d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cfced97f146c237d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cfced97f146c237d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cfced97f146c237d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cfced97f146c237d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cfced97f146c237d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cfced97f146c237d)]
    fn rust_cfced97f146c237d(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cfced97f146c237d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cfced97f146c237d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFCED97F146C237D,
        GROUP_NAME,
        "count_rust_x09_x0a_x0d_u0020_cfced97f146c237d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cfced97f146c237d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cfced97f146c237d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cfced97f146c237d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cfced97f146c237d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cfced97f146c237d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cfced97f146c237d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cfced97f146c237d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cfced97f146c237d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cfced97f146c237d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cfced97f146c237d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cfced97f146c237d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cfced97f146c237d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cfced97f146c237d)]
    fn reference_cfced97f146c237d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cfced97f146c237d"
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
                criterion::BenchmarkId::new(RUST_04271BC8332349CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04271bc8332349cc(regime);
                    bencher.iter(|| rust_04271bc8332349cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04271BC8332349CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04271bc8332349cc(regime);
                    bencher.iter(|| reference_04271bc8332349cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1827935783DCBA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1827935783dcba5(regime);
                    bencher.iter(|| rust_f1827935783dcba5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1827935783DCBA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1827935783dcba5(regime);
                    bencher.iter(|| reference_f1827935783dcba5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED501256FF2E2899.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed501256ff2e2899(regime);
                    bencher.iter(|| rust_ed501256ff2e2899(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED501256FF2E2899.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed501256ff2e2899(regime);
                    bencher.iter(|| reference_ed501256ff2e2899(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_082BD6885398EFFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_082bd6885398effe(regime);
                    bencher.iter(|| rust_082bd6885398effe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_082BD6885398EFFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_082bd6885398effe(regime);
                    bencher.iter(|| reference_082bd6885398effe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F5D8EAD49C2B466.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f5d8ead49c2b466(regime);
                    bencher.iter(|| rust_4f5d8ead49c2b466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F5D8EAD49C2B466.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f5d8ead49c2b466(regime);
                    bencher.iter(|| reference_4f5d8ead49c2b466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A478993CB14FBCC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a478993cb14fbcc0(regime);
                    bencher.iter(|| rust_a478993cb14fbcc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A478993CB14FBCC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a478993cb14fbcc0(regime);
                    bencher.iter(|| reference_a478993cb14fbcc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEECB92520384912.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ceecb92520384912(regime);
                    bencher.iter(|| rust_ceecb92520384912(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEECB92520384912.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ceecb92520384912(regime);
                    bencher.iter(|| reference_ceecb92520384912(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B5F3AB0BAC3DF55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b5f3ab0bac3df55(regime);
                    bencher.iter(|| rust_1b5f3ab0bac3df55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B5F3AB0BAC3DF55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b5f3ab0bac3df55(regime);
                    bencher.iter(|| reference_1b5f3ab0bac3df55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F766F37B63B63AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f766f37b63b63ab(regime);
                    bencher.iter(|| rust_1f766f37b63b63ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F766F37B63B63AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f766f37b63b63ab(regime);
                    bencher.iter(|| reference_1f766f37b63b63ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24A515F55FC63AAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24a515f55fc63aac(regime);
                    bencher.iter(|| rust_24a515f55fc63aac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24A515F55FC63AAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24a515f55fc63aac(regime);
                    bencher.iter(|| reference_24a515f55fc63aac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2591593A83F2E323.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2591593a83f2e323(regime);
                    bencher.iter(|| rust_2591593a83f2e323(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2591593A83F2E323.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2591593a83f2e323(regime);
                    bencher.iter(|| reference_2591593a83f2e323(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3006BC9DF97AAF21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3006bc9df97aaf21(regime);
                    bencher.iter(|| rust_3006bc9df97aaf21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3006BC9DF97AAF21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3006bc9df97aaf21(regime);
                    bencher.iter(|| reference_3006bc9df97aaf21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_397ECAAEA3EAF38B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_397ecaaea3eaf38b(regime);
                    bencher.iter(|| rust_397ecaaea3eaf38b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_397ECAAEA3EAF38B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_397ecaaea3eaf38b(regime);
                    bencher.iter(|| reference_397ecaaea3eaf38b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67E5DF8323AA12F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67e5df8323aa12f6(regime);
                    bencher.iter(|| rust_67e5df8323aa12f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67E5DF8323AA12F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67e5df8323aa12f6(regime);
                    bencher.iter(|| reference_67e5df8323aa12f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69C9A674FE03BA1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69c9a674fe03ba1e(regime);
                    bencher.iter(|| rust_69c9a674fe03ba1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69C9A674FE03BA1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69c9a674fe03ba1e(regime);
                    bencher.iter(|| reference_69c9a674fe03ba1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_77981FD17BDD0A57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_77981fd17bdd0a57(regime);
                    bencher.iter(|| rust_77981fd17bdd0a57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_77981FD17BDD0A57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_77981fd17bdd0a57(regime);
                    bencher.iter(|| reference_77981fd17bdd0a57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78CC62C28223FA92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78cc62c28223fa92(regime);
                    bencher.iter(|| rust_78cc62c28223fa92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78CC62C28223FA92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78cc62c28223fa92(regime);
                    bencher.iter(|| reference_78cc62c28223fa92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D5F79DC5455BF09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d5f79dc5455bf09(regime);
                    bencher.iter(|| native_8d5f79dc5455bf09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D5F79DC5455BF09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d5f79dc5455bf09(regime);
                    bencher.iter(|| rust_8d5f79dc5455bf09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D5F79DC5455BF09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d5f79dc5455bf09(regime);
                    bencher.iter(|| reference_8d5f79dc5455bf09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_974E694EDB880B78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_974e694edb880b78(regime);
                    bencher.iter(|| rust_974e694edb880b78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_974E694EDB880B78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_974e694edb880b78(regime);
                    bencher.iter(|| reference_974e694edb880b78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA17603FE49C597C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa17603fe49c597c(regime);
                    bencher.iter(|| rust_aa17603fe49c597c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA17603FE49C597C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa17603fe49c597c(regime);
                    bencher.iter(|| reference_aa17603fe49c597c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B094722D3023F481.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b094722d3023f481(regime);
                    bencher.iter(|| rust_b094722d3023f481(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B094722D3023F481.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b094722d3023f481(regime);
                    bencher.iter(|| reference_b094722d3023f481(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B54B0209AB5AF932.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b54b0209ab5af932(regime);
                    bencher.iter(|| rust_b54b0209ab5af932(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B54B0209AB5AF932.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b54b0209ab5af932(regime);
                    bencher.iter(|| reference_b54b0209ab5af932(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CFCED97F146C237D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cfced97f146c237d(regime);
                    bencher.iter(|| native_cfced97f146c237d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFCED97F146C237D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cfced97f146c237d(regime);
                    bencher.iter(|| rust_cfced97f146c237d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFCED97F146C237D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cfced97f146c237d(regime);
                    bencher.iter(|| reference_cfced97f146c237d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_04271BC8332349CC , REFERENCE_04271BC8332349CC , RUST_F1827935783DCBA5 , REFERENCE_F1827935783DCBA5 , RUST_ED501256FF2E2899 , REFERENCE_ED501256FF2E2899 , RUST_082BD6885398EFFE , REFERENCE_082BD6885398EFFE , RUST_4F5D8EAD49C2B466 , REFERENCE_4F5D8EAD49C2B466 , RUST_A478993CB14FBCC0 , REFERENCE_A478993CB14FBCC0 , RUST_CEECB92520384912 , REFERENCE_CEECB92520384912 , RUST_1B5F3AB0BAC3DF55 , REFERENCE_1B5F3AB0BAC3DF55 , RUST_1F766F37B63B63AB , REFERENCE_1F766F37B63B63AB , RUST_24A515F55FC63AAC , REFERENCE_24A515F55FC63AAC , RUST_2591593A83F2E323 , REFERENCE_2591593A83F2E323 , RUST_3006BC9DF97AAF21 , REFERENCE_3006BC9DF97AAF21 , RUST_397ECAAEA3EAF38B , REFERENCE_397ECAAEA3EAF38B , RUST_67E5DF8323AA12F6 , REFERENCE_67E5DF8323AA12F6 , RUST_69C9A674FE03BA1E , REFERENCE_69C9A674FE03BA1E , RUST_77981FD17BDD0A57 , REFERENCE_77981FD17BDD0A57 , RUST_78CC62C28223FA92 , REFERENCE_78CC62C28223FA92 , NATIVE_8D5F79DC5455BF09 , RUST_8D5F79DC5455BF09 , REFERENCE_8D5F79DC5455BF09 , RUST_974E694EDB880B78 , REFERENCE_974E694EDB880B78 , RUST_AA17603FE49C597C , REFERENCE_AA17603FE49C597C , RUST_B094722D3023F481 , REFERENCE_B094722D3023F481 , RUST_B54B0209AB5AF932 , REFERENCE_B54B0209AB5AF932 , NATIVE_CFCED97F146C237D , RUST_CFCED97F146C237D , REFERENCE_CFCED97F146C237D] , } , } ,);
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
