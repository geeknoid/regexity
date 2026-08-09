//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_repeat_unicode_anchored_002";
regexity::regex!(Native0, "^\\s*#endregion\\s*.*$", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\s*#endregion\\s*.*$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^\\s*<!--\\s*<([^/\\s].*)>\\s*-->$",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^\\s*<!--\\s*<([^/\\s].*)>\\s*-->$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\s*<!--\\s*</(.*)>\\s*-->$", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\s*<!--\\s*</(.*)>\\s*-->$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^\\s*\\([^)]*\\)\\s*=>", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^\\s*\\([^)]*\\)\\s*=>", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^\\s*Rule ID\\s*\\|\\s*Category\\s*\\|\\s*\\Severity\\s*\\|\\s*Notes",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^\\s*Rule ID\\s*\\|\\s*Category\\s*\\|\\s*\\Severity\\s*\\|\\s*Notes",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^\\s*Rule ID\\s*\\|\\s*New Category\\s*\\|\\s*New Severity\\s*\\|\\s*Old Category\\s*\\|\\s*Old Severity\\s*\\|\\s*Notes",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^\\s*Rule ID\\s*\\|\\s*New Category\\s*\\|\\s*New Severity\\s*\\|\\s*Old Category\\s*\\|\\s*Old Severity\\s*\\|\\s*Notes",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[+-]?\\d+", dialect = DotNet);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[+-]?\\d+", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^[^\\r\\n\\f<>*%&:?+/\\\\]{0,128}$",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[^\\r\\n\\f<>*%&:?+/\\\\]{0,128}$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(?:tt)?(\\d{1,8})$", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(?:tt)?(\\d{1,8})$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^-?\\d+\\.\\d{1,28}$", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^-?\\d+\\.\\d{1,28}$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^\\|?\\s*Rule ID\\s*\\|\\s*Category\\s*\\|\\s*\\Severity\\s*\\|\\s*Notes\\s*\\|?",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^\\|?\\s*Rule ID\\s*\\|\\s*Category\\s*\\|\\s*\\Severity\\s*\\|\\s*Notes\\s*\\|?",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^\\|?\\s*Rule ID\\s*\\|\\s*New Category\\s*\\|\\s*New Severity\\s*\\|\\s*Old Category\\s*\\|\\s*Old Severity\\s*\\|\\s*Notes\\s*\\|?",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^\\|?\\s*Rule ID\\s*\\|\\s*New Category\\s*\\|\\s*New Severity\\s*\\|\\s*Old Category\\s*\\|\\s*Old Severity\\s*\\|\\s*Notes\\s*\\|?",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[\\w][\\w\\._-]+", dialect = DotNet);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[\\w][\\w\\._-]+", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^\\s\\S{6}\\s(?<codec>[\\w|-]+)\\s+.+$",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^\\s\\S{6}\\s(?<codec>[\\w|-]+)\\s+.+$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^\\s\\S{2,3}\\s(?<filter>[\\w|-]+)\\s+.+$",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^\\s\\S{2,3}\\s(?<filter>[\\w|-]+)\\s+.+$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^\\w:\\\\.*", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^\\w:\\\\.*", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^.:\\\\?", dialect = DotNet);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^.:\\\\?", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^HKEY_LOCAL_MACHINE\\\\Software\\\\Microsoft\\\\Microsoft SDKs\\\\Windows\\\\v(\\d+\\.\\d+)$",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^HKEY_LOCAL_MACHINE\\\\Software\\\\Microsoft\\\\Microsoft SDKs\\\\Windows\\\\v(\\d+\\.\\d+)$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^GraphemeBreakTest-(\\d+\\.\\d+\\.\\d+)\\.txt$",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^GraphemeBreakTest-(\\d+\\.\\d+\\.\\d+)\\.txt$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^data:(?<mediaType>[\\w\\/]+);base64,(?<data>.+)$",
    dialect = DotNet
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^data:(?<mediaType>[\\w\\/]+);base64,(?<data>.+)$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^@(?<mountpoint>[^|]+)\\|(?<url>.+)$",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^@(?<mountpoint>[^|]+)\\|(?<url>.+)$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^https://raw\\.githubusercontent\\.com/([^/]+)/([^/]+)/([^/]+)/(.+)$",
    dialect = DotNet
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^https://raw\\.githubusercontent\\.com/([^/]+)/([^/]+)/([^/]+)/(.+)$",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^/subscriptions/(?<subscriptionId>[^/]+)/resourceGroups/(?<resourceGroupName>[^/]+)/providers/",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^/subscriptions/(?<subscriptionId>[^/]+)/resourceGroups/(?<resourceGroupName>[^/]+)/providers/",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^\\/subscriptions\\/(?<subscriptionName>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.Web\\/hostingEnvironments\\/(?<aseName>[^\\/]+)$",
    dialect = DotNet
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^\\/subscriptions\\/(?<subscriptionName>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.Web\\/hostingEnvironments\\/(?<aseName>[^\\/]+)$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^\\/subscriptions\\/(?<subscriptionName>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.Web\\/sites\\/(?<siteName>[^\\/]+)$",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^\\/subscriptions\\/(?<subscriptionName>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.Web\\/sites\\/(?<siteName>[^\\/]+)$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^\\/subscriptions\\/(?<subscriptionName>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.KeyVault\\/vaults\\/(?<vaultName>[^\\/]+)$",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^\\/subscriptions\\/(?<subscriptionName>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.KeyVault\\/vaults\\/(?<vaultName>[^\\/]+)$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^\\/subscriptions\\/(?<subscriptionName>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.Web\\/serverFarms\\/(?<serverFarmName>[^\\/]+)$",
    dialect = DotNet
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^\\/subscriptions\\/(?<subscriptionName>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.Web\\/serverFarms\\/(?<serverFarmName>[^\\/]+)$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^\\/subscriptions\\/(?<subscriptionName>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.Web\\/sites\\/(?<siteName>[^\\/]+)\\/slots\\/(?<slotName>[^\\/]+)$",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^\\/subscriptions\\/(?<subscriptionName>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.Web\\/sites\\/(?<siteName>[^\\/]+)\\/slots\\/(?<slotName>[^\\/]+)$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^\\/subscriptions\\/(?<subscriptionId>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.MachineLearning\\/(?<resourceTypeName>[^\\/]+)\\/(?<resourceName>[^\\/]+)$",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^\\/subscriptions\\/(?<subscriptionId>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.MachineLearning\\/(?<resourceTypeName>[^\\/]+)\\/(?<resourceName>[^\\/]+)$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "^_content/(?<AssemblyName>[^/]+)/(?<RelativePath>.*)",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "^_content/(?<AssemblyName>[^/]+)/(?<RelativePath>.*)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^\\[(.+)\\]", dialect = DotNet);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^\\[(.+)\\]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^Merge pull request #(\\d+) from",
    dialect = DotNet
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^Merge pull request #(\\d+) from", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12028usize,
        id: "4f6f3435b893a073",
        pattern: "^\\s*#endregion\\s*.*$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Dotnet/Parsers/XmlComment.cs",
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
        index: 12136usize,
        id: "13bb4b0f890fc8f6",
        pattern: "^\\s*<!--\\s*<([^/\\s].*)>\\s*-->$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Dotnet/Parsers/XmlComment.cs",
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
        index: 12137usize,
        id: "ca43e2e430d9f489",
        pattern: "^\\s*<!--\\s*</(.*)>\\s*-->$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Dotnet/Parsers/XmlComment.cs",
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
        index: 12184usize,
        id: "50df8a087eb75c84",
        pattern: "^\\s*\\([^)]*\\)\\s*=>",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/maui/blob/90afade36f072e82f5918ebaf91427fb42310caa/src/Controls/src/SourceGen/CSharpExpressionHelpers.cs",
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
        index: 12163usize,
        id: "67a823093bde0e4b",
        pattern: "^\\s*Rule ID\\s*\\|\\s*Category\\s*\\|\\s*\\Severity\\s*\\|\\s*Notes",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Microsoft.CodeAnalysis.NetAnalyzers/tools/GenerateDocumentationAndConfigFiles/ReleaseTrackingHelper.cs",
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
        index: 12164usize,
        id: "0e716f4d653d7574",
        pattern: "^\\s*Rule ID\\s*\\|\\s*New Category\\s*\\|\\s*New Severity\\s*\\|\\s*Old Category\\s*\\|\\s*Old Severity\\s*\\|\\s*Notes",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Microsoft.CodeAnalysis.NetAnalyzers/tools/GenerateDocumentationAndConfigFiles/ReleaseTrackingHelper.cs",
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
        index: 10977usize,
        id: "2401415d8cc29d3b",
        pattern: "^[+-]?\\d+",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/utils/ClrFacade.cs",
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
        index: 11388usize,
        id: "99d841d641cc037c",
        pattern: "^[^\\r\\n\\f<>*%&:?+/\\\\]{0,128}$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Automation/Automation/Common/RequiresExtensions.cs",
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
        index: 9317usize,
        id: "479fdf367be7ab4c",
        pattern: "^(?:tt)?(\\d{1,8})$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/ParseUtil.cs",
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
        index: 10350usize,
        id: "4594a1b4069b6587",
        pattern: "^-?\\d+\\.\\d{1,28}$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/efcore/blob/92af53b4e2f9b761f8aaf2f4b8bd804d2cd39a2c/src/EFCore.Sqlite.Core/Scaffolding/Internal/SqliteDatabaseModelFactory.cs",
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
        index: 12336usize,
        id: "f2edd535c76f740e",
        pattern: "^\\|?\\s*Rule ID\\s*\\|\\s*Category\\s*\\|\\s*\\Severity\\s*\\|\\s*Notes\\s*\\|?",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/RoslynAnalyzers/Microsoft.CodeAnalysis.Analyzers/Core/MetaAnalyzers/ReleaseTrackingHelper.cs",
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
        index: 12337usize,
        id: "665649a34c0cf997",
        pattern: "^\\|?\\s*Rule ID\\s*\\|\\s*New Category\\s*\\|\\s*New Severity\\s*\\|\\s*Old Category\\s*\\|\\s*Old Severity\\s*\\|\\s*Notes\\s*\\|?",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/RoslynAnalyzers/Microsoft.CodeAnalysis.Analyzers/Core/MetaAnalyzers/ReleaseTrackingHelper.cs",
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
        index: 11304usize,
        id: "e12950dcbc106a2c",
        pattern: "^[\\w][\\w\\._-]+",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/kiota/KiotaHost.cs",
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
        index: 12287usize,
        id: "8c7c9a77e7147eb0",
        pattern: "^\\s\\S{6}\\s(?<codec>[\\w|-]+)\\s+.+$",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/MediaBrowser.MediaEncoding/Encoder/EncoderValidator.cs",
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
        index: 12286usize,
        id: "f0af4c82cd1c5dfd",
        pattern: "^\\s\\S{2,3}\\s(?<filter>[\\w|-]+)\\s+.+$",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/MediaBrowser.MediaEncoding/Encoder/EncoderValidator.cs",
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
        index: 12314usize,
        id: "153709534ab9eafe",
        pattern: "^\\w:\\\\.*",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/Packaging/NupkgWriter.fs",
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
        index: 10410usize,
        id: "51d4490d97d3790e",
        pattern: "^.:\\\\?",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/PaketConfigFiles/ProjectFile.fs",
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
        index: 10727usize,
        id: "a4054003ce243270",
        pattern: "^HKEY_LOCAL_MACHINE\\\\Software\\\\Microsoft\\\\Microsoft SDKs\\\\Windows\\\\v(\\d+\\.\\d+)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Build/Evaluation/IntrinsicFunctions.cs",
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
        index: 10726usize,
        id: "d8a4f7403ba1557e",
        pattern: "^GraphemeBreakTest-(\\d+\\.\\d+\\.\\d+)\\.txt$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/terminal/blob/c7572cde0c69733e4511787dc963eb336f17adbf/src/tools/GraphemeTestTableGen/Program.cs",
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
        index: 12442usize,
        id: "8cc16153baf29995",
        pattern: "^data:(?<mediaType>[\\w\\/]+);base64,(?<data>.+)$",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.HelpersLib/Helpers/WebHelpers.cs",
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
        index: 10631usize,
        id: "c56adc663af34ff7",
        pattern: "^@(?<mountpoint>[^|]+)\\|(?<url>.+)$",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Main/Operation/Common/SourceProviderFactory.cs",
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
        index: 12611usize,
        id: "1262a6e43809e6e5",
        pattern: "^https://raw\\.githubusercontent\\.com/([^/]+)/([^/]+)/([^/]+)/(.+)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Common/Git/GitUtility.cs",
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
        index: 10465usize,
        id: "87cdfab8736b99d7",
        pattern: "^/subscriptions/(?<subscriptionId>[^/]+)/resourceGroups/(?<resourceGroupName>[^/]+)/providers/",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/generated/Kusto/Kusto.Autorest/generated/api/Models/Database.cs",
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
        index: 11841usize,
        id: "4fbfd3af655dc743",
        pattern: "^\\/subscriptions\\/(?<subscriptionName>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.Web\\/hostingEnvironments\\/(?<aseName>[^\\/]+)$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Websites/Websites/Utilities/CmdletHelpers.cs",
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
        index: 11843usize,
        id: "8154ded61e53b57f",
        pattern: "^\\/subscriptions\\/(?<subscriptionName>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.Web\\/sites\\/(?<siteName>[^\\/]+)$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Websites/Websites/Utilities/CmdletHelpers.cs",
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
        index: 11840usize,
        id: "aacc44a7ca7b5a5a",
        pattern: "^\\/subscriptions\\/(?<subscriptionName>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.KeyVault\\/vaults\\/(?<vaultName>[^\\/]+)$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Websites/Websites/Utilities/CmdletHelpers.cs",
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
        index: 11842usize,
        id: "d60046260fba12cf",
        pattern: "^\\/subscriptions\\/(?<subscriptionName>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.Web\\/serverFarms\\/(?<serverFarmName>[^\\/]+)$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Websites/Websites/Utilities/CmdletHelpers.cs",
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
        index: 11844usize,
        id: "755ebb2a9e2f0c1f",
        pattern: "^\\/subscriptions\\/(?<subscriptionName>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.Web\\/sites\\/(?<siteName>[^\\/]+)\\/slots\\/(?<slotName>[^\\/]+)$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Websites/Websites/Utilities/CmdletHelpers.cs",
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
        index: 11839usize,
        id: "cc7a610cf1710cfe",
        pattern: "^\\/subscriptions\\/(?<subscriptionId>[^\\/]+)\\/resourceGroups\\/(?<resourceGroupName>[^\\/]+)\\/providers\\/Microsoft.MachineLearning\\/(?<resourceTypeName>[^\\/]+)\\/(?<resourceName>[^\\/]+)$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/MachineLearning/MachineLearning/Utilities/CmdletHelpers.cs",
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
        index: 12359usize,
        id: "4158a10e909fabc5",
        pattern: "^_content/(?<AssemblyName>[^/]+)/(?<RelativePath>.*)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/maui/blob/90afade36f072e82f5918ebaf91427fb42310caa/src/BlazorWebView/src/SharedSource/StaticContentHotReloadManager.cs",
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
        index: 11880usize,
        id: "3eeae62506ef9825",
        pattern: "^\\[(.+)\\]",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/AdvancedPaste/AdvancedPaste/Helpers/JsonHelper.cs",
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
        index: 10800usize,
        id: "d40fefb23b0ccb46",
        pattern: "^Merge pull request #(\\d+) from",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Tools/dotnet-roslyn-tools/Tool/PRFinder/Hosts/GitHub.cs",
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
    fn setup_native_4f6f3435b893a073(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4F6F3435B893A073,
        GROUP_NAME,
        "count_dotnet_s_endregion_s_4f6f3435b893a073"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4f6f3435b893a073)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4f6f3435b893a073)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4f6f3435b893a073)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4f6f3435b893a073)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4f6f3435b893a073)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4f6f3435b893a073)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4f6f3435b893a073)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4f6f3435b893a073)]
    #[bench::space_run(args = (8usize), setup = setup_native_4f6f3435b893a073)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4f6f3435b893a073)]
    #[bench::alternating(args = (10usize), setup = setup_native_4f6f3435b893a073)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4f6f3435b893a073)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4f6f3435b893a073)]
    fn native_4f6f3435b893a073(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4f6f3435b893a073"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f6f3435b893a073(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F6F3435B893A073,
        GROUP_NAME,
        "count_rust_s_endregion_s_4f6f3435b893a073"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f6f3435b893a073)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f6f3435b893a073)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f6f3435b893a073)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f6f3435b893a073)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f6f3435b893a073)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f6f3435b893a073)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f6f3435b893a073)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f6f3435b893a073)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f6f3435b893a073)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f6f3435b893a073)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f6f3435b893a073)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f6f3435b893a073)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f6f3435b893a073)]
    fn rust_4f6f3435b893a073(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f6f3435b893a073"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f6f3435b893a073(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F6F3435B893A073,
        GROUP_NAME,
        "count_rust_s_endregion_s_4f6f3435b893a073"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f6f3435b893a073)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f6f3435b893a073)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f6f3435b893a073)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f6f3435b893a073)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f6f3435b893a073)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f6f3435b893a073)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f6f3435b893a073)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f6f3435b893a073)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f6f3435b893a073)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f6f3435b893a073)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f6f3435b893a073)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f6f3435b893a073)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f6f3435b893a073)]
    fn reference_4f6f3435b893a073(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f6f3435b893a073"
        );
        std::hint::black_box(result)
    }
    fn setup_native_13bb4b0f890fc8f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_13BB4B0F890FC8F6,
        GROUP_NAME,
        "count_dotnet_s_s_s_s_13bb4b0f890fc8f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_13bb4b0f890fc8f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_13bb4b0f890fc8f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_13bb4b0f890fc8f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_13bb4b0f890fc8f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_13bb4b0f890fc8f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_13bb4b0f890fc8f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_13bb4b0f890fc8f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_13bb4b0f890fc8f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_13bb4b0f890fc8f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_13bb4b0f890fc8f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_13bb4b0f890fc8f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_13bb4b0f890fc8f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_13bb4b0f890fc8f6)]
    fn native_13bb4b0f890fc8f6(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_13bb4b0f890fc8f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_13bb4b0f890fc8f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_13BB4B0F890FC8F6,
        GROUP_NAME,
        "count_rust_s_s_s_s_13bb4b0f890fc8f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_13bb4b0f890fc8f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_13bb4b0f890fc8f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_13bb4b0f890fc8f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_13bb4b0f890fc8f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_13bb4b0f890fc8f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_13bb4b0f890fc8f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_13bb4b0f890fc8f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_13bb4b0f890fc8f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_13bb4b0f890fc8f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_13bb4b0f890fc8f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_13bb4b0f890fc8f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_13bb4b0f890fc8f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_13bb4b0f890fc8f6)]
    fn rust_13bb4b0f890fc8f6(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_13bb4b0f890fc8f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_13bb4b0f890fc8f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_13BB4B0F890FC8F6,
        GROUP_NAME,
        "count_rust_s_s_s_s_13bb4b0f890fc8f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_13bb4b0f890fc8f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_13bb4b0f890fc8f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_13bb4b0f890fc8f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_13bb4b0f890fc8f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_13bb4b0f890fc8f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_13bb4b0f890fc8f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_13bb4b0f890fc8f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_13bb4b0f890fc8f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_13bb4b0f890fc8f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_13bb4b0f890fc8f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_13bb4b0f890fc8f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_13bb4b0f890fc8f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_13bb4b0f890fc8f6)]
    fn reference_13bb4b0f890fc8f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_13bb4b0f890fc8f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca43e2e430d9f489(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA43E2E430D9F489,
        GROUP_NAME,
        "count_dotnet_s_s_s_ca43e2e430d9f489"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca43e2e430d9f489)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca43e2e430d9f489)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca43e2e430d9f489)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca43e2e430d9f489)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca43e2e430d9f489)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca43e2e430d9f489)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca43e2e430d9f489)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca43e2e430d9f489)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca43e2e430d9f489)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca43e2e430d9f489)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca43e2e430d9f489)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca43e2e430d9f489)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca43e2e430d9f489)]
    fn native_ca43e2e430d9f489(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca43e2e430d9f489"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca43e2e430d9f489(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CA43E2E430D9F489, GROUP_NAME, "count_rust_s_s_s_ca43e2e430d9f489")]
    #[bench::empty(args = (0usize), setup = setup_rust_ca43e2e430d9f489)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca43e2e430d9f489)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca43e2e430d9f489)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca43e2e430d9f489)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca43e2e430d9f489)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca43e2e430d9f489)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca43e2e430d9f489)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca43e2e430d9f489)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca43e2e430d9f489)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca43e2e430d9f489)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca43e2e430d9f489)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca43e2e430d9f489)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca43e2e430d9f489)]
    fn rust_ca43e2e430d9f489(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca43e2e430d9f489"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca43e2e430d9f489(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA43E2E430D9F489,
        GROUP_NAME,
        "count_rust_s_s_s_ca43e2e430d9f489"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca43e2e430d9f489)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca43e2e430d9f489)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca43e2e430d9f489)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca43e2e430d9f489)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca43e2e430d9f489)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca43e2e430d9f489)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca43e2e430d9f489)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca43e2e430d9f489)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca43e2e430d9f489)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca43e2e430d9f489)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca43e2e430d9f489)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca43e2e430d9f489)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca43e2e430d9f489)]
    fn reference_ca43e2e430d9f489(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca43e2e430d9f489"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50df8a087eb75c84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_50DF8A087EB75C84, GROUP_NAME, "count_rust_s_s_50df8a087eb75c84")]
    #[bench::empty(args = (0usize), setup = setup_rust_50df8a087eb75c84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50df8a087eb75c84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50df8a087eb75c84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50df8a087eb75c84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50df8a087eb75c84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50df8a087eb75c84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50df8a087eb75c84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50df8a087eb75c84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50df8a087eb75c84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50df8a087eb75c84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50df8a087eb75c84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50df8a087eb75c84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50df8a087eb75c84)]
    fn rust_50df8a087eb75c84(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50df8a087eb75c84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50df8a087eb75c84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50DF8A087EB75C84,
        GROUP_NAME,
        "count_rust_s_s_50df8a087eb75c84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50df8a087eb75c84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50df8a087eb75c84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50df8a087eb75c84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50df8a087eb75c84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50df8a087eb75c84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50df8a087eb75c84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50df8a087eb75c84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50df8a087eb75c84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50df8a087eb75c84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50df8a087eb75c84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50df8a087eb75c84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50df8a087eb75c84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50df8a087eb75c84)]
    fn reference_50df8a087eb75c84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50df8a087eb75c84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67a823093bde0e4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67A823093BDE0E4B,
        GROUP_NAME,
        "count_rust_s_rule_id_s_67a823093bde0e4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67a823093bde0e4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67a823093bde0e4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67a823093bde0e4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67a823093bde0e4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67a823093bde0e4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67a823093bde0e4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67a823093bde0e4b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67a823093bde0e4b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67a823093bde0e4b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67a823093bde0e4b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67a823093bde0e4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67a823093bde0e4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67a823093bde0e4b)]
    fn rust_67a823093bde0e4b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67a823093bde0e4b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67a823093bde0e4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67A823093BDE0E4B,
        GROUP_NAME,
        "count_rust_s_rule_id_s_67a823093bde0e4b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67a823093bde0e4b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67a823093bde0e4b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67a823093bde0e4b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67a823093bde0e4b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67a823093bde0e4b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67a823093bde0e4b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67a823093bde0e4b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67a823093bde0e4b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67a823093bde0e4b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67a823093bde0e4b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67a823093bde0e4b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67a823093bde0e4b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67a823093bde0e4b)]
    fn reference_67a823093bde0e4b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67a823093bde0e4b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e716f4d653d7574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E716F4D653D7574,
        GROUP_NAME,
        "count_rust_s_rule_id_s_0e716f4d653d7574"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e716f4d653d7574)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e716f4d653d7574)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e716f4d653d7574)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e716f4d653d7574)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e716f4d653d7574)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e716f4d653d7574)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e716f4d653d7574)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e716f4d653d7574)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e716f4d653d7574)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e716f4d653d7574)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e716f4d653d7574)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e716f4d653d7574)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e716f4d653d7574)]
    fn rust_0e716f4d653d7574(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e716f4d653d7574"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e716f4d653d7574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E716F4D653D7574,
        GROUP_NAME,
        "count_rust_s_rule_id_s_0e716f4d653d7574"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e716f4d653d7574)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e716f4d653d7574)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e716f4d653d7574)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e716f4d653d7574)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e716f4d653d7574)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e716f4d653d7574)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e716f4d653d7574)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e716f4d653d7574)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e716f4d653d7574)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e716f4d653d7574)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e716f4d653d7574)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e716f4d653d7574)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e716f4d653d7574)]
    fn reference_0e716f4d653d7574(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e716f4d653d7574"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2401415d8cc29d3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2401415D8CC29D3B, GROUP_NAME, "count_rust_d_2401415d8cc29d3b")]
    #[bench::empty(args = (0usize), setup = setup_rust_2401415d8cc29d3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2401415d8cc29d3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2401415d8cc29d3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2401415d8cc29d3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2401415d8cc29d3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2401415d8cc29d3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2401415d8cc29d3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2401415d8cc29d3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2401415d8cc29d3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2401415d8cc29d3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2401415d8cc29d3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2401415d8cc29d3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2401415d8cc29d3b)]
    fn rust_2401415d8cc29d3b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2401415d8cc29d3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2401415d8cc29d3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2401415D8CC29D3B,
        GROUP_NAME,
        "count_rust_d_2401415d8cc29d3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2401415d8cc29d3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2401415d8cc29d3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2401415d8cc29d3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2401415d8cc29d3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2401415d8cc29d3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2401415d8cc29d3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2401415d8cc29d3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2401415d8cc29d3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2401415d8cc29d3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2401415d8cc29d3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2401415d8cc29d3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2401415d8cc29d3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2401415d8cc29d3b)]
    fn reference_2401415d8cc29d3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2401415d8cc29d3b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_99d841d641cc037c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_99D841D641CC037C,
        GROUP_NAME,
        "count_dotnet_r_n_f_0_99d841d641cc037c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_99d841d641cc037c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_99d841d641cc037c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_99d841d641cc037c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_99d841d641cc037c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_99d841d641cc037c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_99d841d641cc037c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_99d841d641cc037c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_99d841d641cc037c)]
    #[bench::space_run(args = (8usize), setup = setup_native_99d841d641cc037c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_99d841d641cc037c)]
    #[bench::alternating(args = (10usize), setup = setup_native_99d841d641cc037c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_99d841d641cc037c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_99d841d641cc037c)]
    fn native_99d841d641cc037c(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_99d841d641cc037c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99d841d641cc037c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99D841D641CC037C,
        GROUP_NAME,
        "count_rust_r_n_f_0_99d841d641cc037c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99d841d641cc037c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99d841d641cc037c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99d841d641cc037c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99d841d641cc037c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99d841d641cc037c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99d841d641cc037c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99d841d641cc037c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99d841d641cc037c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99d841d641cc037c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99d841d641cc037c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99d841d641cc037c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99d841d641cc037c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99d841d641cc037c)]
    fn rust_99d841d641cc037c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99d841d641cc037c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99d841d641cc037c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99D841D641CC037C,
        GROUP_NAME,
        "count_rust_r_n_f_0_99d841d641cc037c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99d841d641cc037c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99d841d641cc037c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99d841d641cc037c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99d841d641cc037c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99d841d641cc037c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99d841d641cc037c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99d841d641cc037c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99d841d641cc037c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99d841d641cc037c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99d841d641cc037c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99d841d641cc037c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99d841d641cc037c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99d841d641cc037c)]
    fn reference_99d841d641cc037c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99d841d641cc037c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_479fdf367be7ab4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_479FDF367BE7AB4C,
        GROUP_NAME,
        "count_dotnet_tt_d_1_8_479fdf367be7ab4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_479fdf367be7ab4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_479fdf367be7ab4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_479fdf367be7ab4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_479fdf367be7ab4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_479fdf367be7ab4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_479fdf367be7ab4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_479fdf367be7ab4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_479fdf367be7ab4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_479fdf367be7ab4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_479fdf367be7ab4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_479fdf367be7ab4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_479fdf367be7ab4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_479fdf367be7ab4c)]
    fn native_479fdf367be7ab4c(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_479fdf367be7ab4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_479fdf367be7ab4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_479FDF367BE7AB4C,
        GROUP_NAME,
        "count_rust_tt_d_1_8_479fdf367be7ab4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_479fdf367be7ab4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_479fdf367be7ab4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_479fdf367be7ab4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_479fdf367be7ab4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_479fdf367be7ab4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_479fdf367be7ab4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_479fdf367be7ab4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_479fdf367be7ab4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_479fdf367be7ab4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_479fdf367be7ab4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_479fdf367be7ab4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_479fdf367be7ab4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_479fdf367be7ab4c)]
    fn rust_479fdf367be7ab4c(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_479fdf367be7ab4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_479fdf367be7ab4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_479FDF367BE7AB4C,
        GROUP_NAME,
        "count_rust_tt_d_1_8_479fdf367be7ab4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_479fdf367be7ab4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_479fdf367be7ab4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_479fdf367be7ab4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_479fdf367be7ab4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_479fdf367be7ab4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_479fdf367be7ab4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_479fdf367be7ab4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_479fdf367be7ab4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_479fdf367be7ab4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_479fdf367be7ab4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_479fdf367be7ab4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_479fdf367be7ab4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_479fdf367be7ab4c)]
    fn reference_479fdf367be7ab4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_479fdf367be7ab4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4594a1b4069b6587(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4594A1B4069B6587,
        GROUP_NAME,
        "count_dotnet_d_d_1_28_4594a1b4069b6587"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4594a1b4069b6587)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4594a1b4069b6587)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4594a1b4069b6587)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4594a1b4069b6587)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4594a1b4069b6587)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4594a1b4069b6587)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4594a1b4069b6587)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4594a1b4069b6587)]
    #[bench::space_run(args = (8usize), setup = setup_native_4594a1b4069b6587)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4594a1b4069b6587)]
    #[bench::alternating(args = (10usize), setup = setup_native_4594a1b4069b6587)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4594a1b4069b6587)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4594a1b4069b6587)]
    fn native_4594a1b4069b6587(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4594a1b4069b6587"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4594a1b4069b6587(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4594A1B4069B6587,
        GROUP_NAME,
        "count_rust_d_d_1_28_4594a1b4069b6587"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4594a1b4069b6587)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4594a1b4069b6587)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4594a1b4069b6587)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4594a1b4069b6587)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4594a1b4069b6587)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4594a1b4069b6587)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4594a1b4069b6587)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4594a1b4069b6587)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4594a1b4069b6587)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4594a1b4069b6587)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4594a1b4069b6587)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4594a1b4069b6587)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4594a1b4069b6587)]
    fn rust_4594a1b4069b6587(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4594a1b4069b6587"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4594a1b4069b6587(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4594A1B4069B6587,
        GROUP_NAME,
        "count_rust_d_d_1_28_4594a1b4069b6587"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4594a1b4069b6587)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4594a1b4069b6587)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4594a1b4069b6587)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4594a1b4069b6587)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4594a1b4069b6587)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4594a1b4069b6587)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4594a1b4069b6587)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4594a1b4069b6587)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4594a1b4069b6587)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4594a1b4069b6587)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4594a1b4069b6587)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4594a1b4069b6587)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4594a1b4069b6587)]
    fn reference_4594a1b4069b6587(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4594a1b4069b6587"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2edd535c76f740e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2EDD535C76F740E,
        GROUP_NAME,
        "count_rust_s_rule_id_s_f2edd535c76f740e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2edd535c76f740e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2edd535c76f740e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2edd535c76f740e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2edd535c76f740e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2edd535c76f740e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2edd535c76f740e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2edd535c76f740e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2edd535c76f740e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2edd535c76f740e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2edd535c76f740e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2edd535c76f740e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2edd535c76f740e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2edd535c76f740e)]
    fn rust_f2edd535c76f740e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2edd535c76f740e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2edd535c76f740e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2EDD535C76F740E,
        GROUP_NAME,
        "count_rust_s_rule_id_s_f2edd535c76f740e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2edd535c76f740e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2edd535c76f740e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2edd535c76f740e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2edd535c76f740e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2edd535c76f740e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2edd535c76f740e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2edd535c76f740e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2edd535c76f740e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2edd535c76f740e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2edd535c76f740e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2edd535c76f740e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2edd535c76f740e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2edd535c76f740e)]
    fn reference_f2edd535c76f740e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2edd535c76f740e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_665649a34c0cf997(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_665649A34C0CF997,
        GROUP_NAME,
        "count_rust_s_rule_id_s_665649a34c0cf997"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_665649a34c0cf997)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_665649a34c0cf997)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_665649a34c0cf997)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_665649a34c0cf997)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_665649a34c0cf997)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_665649a34c0cf997)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_665649a34c0cf997)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_665649a34c0cf997)]
    #[bench::space_run(args = (8usize), setup = setup_rust_665649a34c0cf997)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_665649a34c0cf997)]
    #[bench::alternating(args = (10usize), setup = setup_rust_665649a34c0cf997)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_665649a34c0cf997)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_665649a34c0cf997)]
    fn rust_665649a34c0cf997(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_665649a34c0cf997"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_665649a34c0cf997(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_665649A34C0CF997,
        GROUP_NAME,
        "count_rust_s_rule_id_s_665649a34c0cf997"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_665649a34c0cf997)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_665649a34c0cf997)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_665649a34c0cf997)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_665649a34c0cf997)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_665649a34c0cf997)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_665649a34c0cf997)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_665649a34c0cf997)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_665649a34c0cf997)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_665649a34c0cf997)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_665649a34c0cf997)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_665649a34c0cf997)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_665649a34c0cf997)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_665649a34c0cf997)]
    fn reference_665649a34c0cf997(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_665649a34c0cf997"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e12950dcbc106a2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E12950DCBC106A2C,
        GROUP_NAME,
        "count_dotnet_w_w_e12950dcbc106a2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e12950dcbc106a2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e12950dcbc106a2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e12950dcbc106a2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e12950dcbc106a2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e12950dcbc106a2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e12950dcbc106a2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e12950dcbc106a2c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e12950dcbc106a2c)]
    #[bench::space_run(args = (8usize), setup = setup_native_e12950dcbc106a2c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e12950dcbc106a2c)]
    #[bench::alternating(args = (10usize), setup = setup_native_e12950dcbc106a2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e12950dcbc106a2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e12950dcbc106a2c)]
    fn native_e12950dcbc106a2c(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e12950dcbc106a2c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e12950dcbc106a2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E12950DCBC106A2C, GROUP_NAME, "count_rust_w_w_e12950dcbc106a2c")]
    #[bench::empty(args = (0usize), setup = setup_rust_e12950dcbc106a2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e12950dcbc106a2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e12950dcbc106a2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e12950dcbc106a2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e12950dcbc106a2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e12950dcbc106a2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e12950dcbc106a2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e12950dcbc106a2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e12950dcbc106a2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e12950dcbc106a2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e12950dcbc106a2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e12950dcbc106a2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e12950dcbc106a2c)]
    fn rust_e12950dcbc106a2c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e12950dcbc106a2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e12950dcbc106a2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E12950DCBC106A2C,
        GROUP_NAME,
        "count_rust_w_w_e12950dcbc106a2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e12950dcbc106a2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e12950dcbc106a2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e12950dcbc106a2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e12950dcbc106a2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e12950dcbc106a2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e12950dcbc106a2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e12950dcbc106a2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e12950dcbc106a2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e12950dcbc106a2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e12950dcbc106a2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e12950dcbc106a2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e12950dcbc106a2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e12950dcbc106a2c)]
    fn reference_e12950dcbc106a2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e12950dcbc106a2c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c7c9a77e7147eb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C7C9A77E7147EB0,
        GROUP_NAME,
        "count_dotnet_s_s_6_s_8c7c9a77e7147eb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c7c9a77e7147eb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c7c9a77e7147eb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c7c9a77e7147eb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c7c9a77e7147eb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c7c9a77e7147eb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c7c9a77e7147eb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c7c9a77e7147eb0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c7c9a77e7147eb0)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c7c9a77e7147eb0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c7c9a77e7147eb0)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c7c9a77e7147eb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c7c9a77e7147eb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c7c9a77e7147eb0)]
    fn native_8c7c9a77e7147eb0(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c7c9a77e7147eb0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c7c9a77e7147eb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C7C9A77E7147EB0,
        GROUP_NAME,
        "count_rust_s_s_6_s_8c7c9a77e7147eb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c7c9a77e7147eb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c7c9a77e7147eb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c7c9a77e7147eb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c7c9a77e7147eb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c7c9a77e7147eb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c7c9a77e7147eb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c7c9a77e7147eb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c7c9a77e7147eb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c7c9a77e7147eb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c7c9a77e7147eb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c7c9a77e7147eb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c7c9a77e7147eb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c7c9a77e7147eb0)]
    fn rust_8c7c9a77e7147eb0(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c7c9a77e7147eb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c7c9a77e7147eb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C7C9A77E7147EB0,
        GROUP_NAME,
        "count_rust_s_s_6_s_8c7c9a77e7147eb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c7c9a77e7147eb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c7c9a77e7147eb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c7c9a77e7147eb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c7c9a77e7147eb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c7c9a77e7147eb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c7c9a77e7147eb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c7c9a77e7147eb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c7c9a77e7147eb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c7c9a77e7147eb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c7c9a77e7147eb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c7c9a77e7147eb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c7c9a77e7147eb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c7c9a77e7147eb0)]
    fn reference_8c7c9a77e7147eb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c7c9a77e7147eb0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0af4c82cd1c5dfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0AF4C82CD1C5DFD,
        GROUP_NAME,
        "count_dotnet_s_s_2_3_f0af4c82cd1c5dfd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0af4c82cd1c5dfd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0af4c82cd1c5dfd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0af4c82cd1c5dfd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0af4c82cd1c5dfd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0af4c82cd1c5dfd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0af4c82cd1c5dfd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0af4c82cd1c5dfd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0af4c82cd1c5dfd)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0af4c82cd1c5dfd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0af4c82cd1c5dfd)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0af4c82cd1c5dfd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0af4c82cd1c5dfd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0af4c82cd1c5dfd)]
    fn native_f0af4c82cd1c5dfd(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0af4c82cd1c5dfd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0af4c82cd1c5dfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0AF4C82CD1C5DFD,
        GROUP_NAME,
        "count_rust_s_s_2_3_f0af4c82cd1c5dfd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0af4c82cd1c5dfd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0af4c82cd1c5dfd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0af4c82cd1c5dfd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0af4c82cd1c5dfd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0af4c82cd1c5dfd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0af4c82cd1c5dfd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0af4c82cd1c5dfd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0af4c82cd1c5dfd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0af4c82cd1c5dfd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0af4c82cd1c5dfd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0af4c82cd1c5dfd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0af4c82cd1c5dfd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0af4c82cd1c5dfd)]
    fn rust_f0af4c82cd1c5dfd(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0af4c82cd1c5dfd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0af4c82cd1c5dfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0AF4C82CD1C5DFD,
        GROUP_NAME,
        "count_rust_s_s_2_3_f0af4c82cd1c5dfd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0af4c82cd1c5dfd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0af4c82cd1c5dfd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0af4c82cd1c5dfd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0af4c82cd1c5dfd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0af4c82cd1c5dfd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0af4c82cd1c5dfd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0af4c82cd1c5dfd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0af4c82cd1c5dfd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0af4c82cd1c5dfd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0af4c82cd1c5dfd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0af4c82cd1c5dfd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0af4c82cd1c5dfd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0af4c82cd1c5dfd)]
    fn reference_f0af4c82cd1c5dfd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0af4c82cd1c5dfd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_153709534ab9eafe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_153709534AB9EAFE, GROUP_NAME, "count_dotnet_w_153709534ab9eafe")]
    #[bench::empty(args = (0usize), setup = setup_native_153709534ab9eafe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_153709534ab9eafe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_153709534ab9eafe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_153709534ab9eafe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_153709534ab9eafe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_153709534ab9eafe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_153709534ab9eafe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_153709534ab9eafe)]
    #[bench::space_run(args = (8usize), setup = setup_native_153709534ab9eafe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_153709534ab9eafe)]
    #[bench::alternating(args = (10usize), setup = setup_native_153709534ab9eafe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_153709534ab9eafe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_153709534ab9eafe)]
    fn native_153709534ab9eafe(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_153709534ab9eafe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_153709534ab9eafe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_153709534AB9EAFE, GROUP_NAME, "count_rust_w_153709534ab9eafe")]
    #[bench::empty(args = (0usize), setup = setup_rust_153709534ab9eafe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_153709534ab9eafe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_153709534ab9eafe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_153709534ab9eafe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_153709534ab9eafe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_153709534ab9eafe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_153709534ab9eafe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_153709534ab9eafe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_153709534ab9eafe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_153709534ab9eafe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_153709534ab9eafe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_153709534ab9eafe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_153709534ab9eafe)]
    fn rust_153709534ab9eafe(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_153709534ab9eafe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_153709534ab9eafe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_153709534AB9EAFE,
        GROUP_NAME,
        "count_rust_w_153709534ab9eafe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_153709534ab9eafe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_153709534ab9eafe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_153709534ab9eafe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_153709534ab9eafe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_153709534ab9eafe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_153709534ab9eafe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_153709534ab9eafe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_153709534ab9eafe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_153709534ab9eafe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_153709534ab9eafe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_153709534ab9eafe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_153709534ab9eafe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_153709534ab9eafe)]
    fn reference_153709534ab9eafe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_153709534ab9eafe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51d4490d97d3790e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51D4490D97D3790E,
        GROUP_NAME,
        "count_rust_pattern_51d4490d97d3790e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51d4490d97d3790e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51d4490d97d3790e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51d4490d97d3790e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51d4490d97d3790e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51d4490d97d3790e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51d4490d97d3790e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51d4490d97d3790e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51d4490d97d3790e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51d4490d97d3790e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51d4490d97d3790e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51d4490d97d3790e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51d4490d97d3790e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51d4490d97d3790e)]
    fn rust_51d4490d97d3790e(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51d4490d97d3790e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51d4490d97d3790e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51D4490D97D3790E,
        GROUP_NAME,
        "count_rust_pattern_51d4490d97d3790e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51d4490d97d3790e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51d4490d97d3790e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51d4490d97d3790e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51d4490d97d3790e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51d4490d97d3790e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51d4490d97d3790e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51d4490d97d3790e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51d4490d97d3790e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51d4490d97d3790e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51d4490d97d3790e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51d4490d97d3790e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51d4490d97d3790e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51d4490d97d3790e)]
    fn reference_51d4490d97d3790e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51d4490d97d3790e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a4054003ce243270(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A4054003CE243270,
        GROUP_NAME,
        "count_dotnet_hkey_local_machine_software_a4054003ce243270"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a4054003ce243270)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a4054003ce243270)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a4054003ce243270)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a4054003ce243270)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a4054003ce243270)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a4054003ce243270)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a4054003ce243270)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a4054003ce243270)]
    #[bench::space_run(args = (8usize), setup = setup_native_a4054003ce243270)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a4054003ce243270)]
    #[bench::alternating(args = (10usize), setup = setup_native_a4054003ce243270)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a4054003ce243270)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a4054003ce243270)]
    fn native_a4054003ce243270(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a4054003ce243270"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4054003ce243270(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4054003CE243270,
        GROUP_NAME,
        "count_rust_hkey_local_machine_software_a4054003ce243270"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4054003ce243270)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4054003ce243270)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4054003ce243270)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4054003ce243270)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4054003ce243270)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4054003ce243270)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4054003ce243270)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4054003ce243270)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4054003ce243270)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4054003ce243270)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4054003ce243270)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4054003ce243270)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4054003ce243270)]
    fn rust_a4054003ce243270(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4054003ce243270"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4054003ce243270(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4054003CE243270,
        GROUP_NAME,
        "count_rust_hkey_local_machine_software_a4054003ce243270"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4054003ce243270)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4054003ce243270)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4054003ce243270)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4054003ce243270)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4054003ce243270)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4054003ce243270)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4054003ce243270)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4054003ce243270)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4054003ce243270)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4054003ce243270)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4054003ce243270)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4054003ce243270)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4054003ce243270)]
    fn reference_a4054003ce243270(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4054003ce243270"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8a4f7403ba1557e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8A4F7403BA1557E,
        GROUP_NAME,
        "count_dotnet_graphemebreaktest_d_d_d_d8a4f7403ba1557e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8a4f7403ba1557e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8a4f7403ba1557e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8a4f7403ba1557e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8a4f7403ba1557e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8a4f7403ba1557e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8a4f7403ba1557e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8a4f7403ba1557e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8a4f7403ba1557e)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8a4f7403ba1557e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8a4f7403ba1557e)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8a4f7403ba1557e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8a4f7403ba1557e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8a4f7403ba1557e)]
    fn native_d8a4f7403ba1557e(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8a4f7403ba1557e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8a4f7403ba1557e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8A4F7403BA1557E,
        GROUP_NAME,
        "count_rust_graphemebreaktest_d_d_d_d8a4f7403ba1557e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8a4f7403ba1557e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8a4f7403ba1557e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8a4f7403ba1557e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8a4f7403ba1557e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8a4f7403ba1557e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8a4f7403ba1557e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8a4f7403ba1557e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8a4f7403ba1557e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8a4f7403ba1557e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8a4f7403ba1557e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8a4f7403ba1557e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8a4f7403ba1557e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8a4f7403ba1557e)]
    fn rust_d8a4f7403ba1557e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8a4f7403ba1557e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8a4f7403ba1557e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8A4F7403BA1557E,
        GROUP_NAME,
        "count_rust_graphemebreaktest_d_d_d_d8a4f7403ba1557e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8a4f7403ba1557e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8a4f7403ba1557e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8a4f7403ba1557e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8a4f7403ba1557e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8a4f7403ba1557e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8a4f7403ba1557e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8a4f7403ba1557e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8a4f7403ba1557e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8a4f7403ba1557e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8a4f7403ba1557e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8a4f7403ba1557e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8a4f7403ba1557e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8a4f7403ba1557e)]
    fn reference_d8a4f7403ba1557e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8a4f7403ba1557e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8cc16153baf29995(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8CC16153BAF29995,
        GROUP_NAME,
        "count_dotnet_data_mediatype_w_base64_8cc16153baf29995"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8cc16153baf29995)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8cc16153baf29995)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8cc16153baf29995)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8cc16153baf29995)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8cc16153baf29995)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8cc16153baf29995)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8cc16153baf29995)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8cc16153baf29995)]
    #[bench::space_run(args = (8usize), setup = setup_native_8cc16153baf29995)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8cc16153baf29995)]
    #[bench::alternating(args = (10usize), setup = setup_native_8cc16153baf29995)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8cc16153baf29995)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8cc16153baf29995)]
    fn native_8cc16153baf29995(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8cc16153baf29995"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cc16153baf29995(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CC16153BAF29995,
        GROUP_NAME,
        "count_rust_data_mediatype_w_base64_8cc16153baf29995"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cc16153baf29995)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cc16153baf29995)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cc16153baf29995)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cc16153baf29995)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cc16153baf29995)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cc16153baf29995)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cc16153baf29995)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cc16153baf29995)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cc16153baf29995)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cc16153baf29995)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cc16153baf29995)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cc16153baf29995)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cc16153baf29995)]
    fn rust_8cc16153baf29995(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cc16153baf29995"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cc16153baf29995(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CC16153BAF29995,
        GROUP_NAME,
        "count_rust_data_mediatype_w_base64_8cc16153baf29995"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cc16153baf29995)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cc16153baf29995)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cc16153baf29995)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cc16153baf29995)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cc16153baf29995)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cc16153baf29995)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cc16153baf29995)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cc16153baf29995)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cc16153baf29995)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cc16153baf29995)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cc16153baf29995)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cc16153baf29995)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cc16153baf29995)]
    fn reference_8cc16153baf29995(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cc16153baf29995"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c56adc663af34ff7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C56ADC663AF34FF7,
        GROUP_NAME,
        "count_dotnet_mountpoint_url_c56adc663af34ff7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c56adc663af34ff7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c56adc663af34ff7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c56adc663af34ff7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c56adc663af34ff7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c56adc663af34ff7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c56adc663af34ff7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c56adc663af34ff7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c56adc663af34ff7)]
    #[bench::space_run(args = (8usize), setup = setup_native_c56adc663af34ff7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c56adc663af34ff7)]
    #[bench::alternating(args = (10usize), setup = setup_native_c56adc663af34ff7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c56adc663af34ff7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c56adc663af34ff7)]
    fn native_c56adc663af34ff7(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c56adc663af34ff7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c56adc663af34ff7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C56ADC663AF34FF7,
        GROUP_NAME,
        "count_rust_mountpoint_url_c56adc663af34ff7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c56adc663af34ff7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c56adc663af34ff7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c56adc663af34ff7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c56adc663af34ff7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c56adc663af34ff7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c56adc663af34ff7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c56adc663af34ff7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c56adc663af34ff7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c56adc663af34ff7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c56adc663af34ff7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c56adc663af34ff7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c56adc663af34ff7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c56adc663af34ff7)]
    fn rust_c56adc663af34ff7(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c56adc663af34ff7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c56adc663af34ff7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C56ADC663AF34FF7,
        GROUP_NAME,
        "count_rust_mountpoint_url_c56adc663af34ff7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c56adc663af34ff7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c56adc663af34ff7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c56adc663af34ff7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c56adc663af34ff7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c56adc663af34ff7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c56adc663af34ff7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c56adc663af34ff7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c56adc663af34ff7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c56adc663af34ff7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c56adc663af34ff7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c56adc663af34ff7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c56adc663af34ff7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c56adc663af34ff7)]
    fn reference_c56adc663af34ff7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c56adc663af34ff7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1262a6e43809e6e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1262A6E43809E6E5,
        GROUP_NAME,
        "count_dotnet_https_raw_githubusercontent_1262a6e43809e6e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1262a6e43809e6e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1262a6e43809e6e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1262a6e43809e6e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1262a6e43809e6e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1262a6e43809e6e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1262a6e43809e6e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1262a6e43809e6e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1262a6e43809e6e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_1262a6e43809e6e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1262a6e43809e6e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_1262a6e43809e6e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1262a6e43809e6e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1262a6e43809e6e5)]
    fn native_1262a6e43809e6e5(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1262a6e43809e6e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1262a6e43809e6e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1262A6E43809E6E5,
        GROUP_NAME,
        "count_rust_https_raw_githubusercontent_1262a6e43809e6e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1262a6e43809e6e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1262a6e43809e6e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1262a6e43809e6e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1262a6e43809e6e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1262a6e43809e6e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1262a6e43809e6e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1262a6e43809e6e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1262a6e43809e6e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1262a6e43809e6e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1262a6e43809e6e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1262a6e43809e6e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1262a6e43809e6e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1262a6e43809e6e5)]
    fn rust_1262a6e43809e6e5(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1262a6e43809e6e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1262a6e43809e6e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1262A6E43809E6E5,
        GROUP_NAME,
        "count_rust_https_raw_githubusercontent_1262a6e43809e6e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1262a6e43809e6e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1262a6e43809e6e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1262a6e43809e6e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1262a6e43809e6e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1262a6e43809e6e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1262a6e43809e6e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1262a6e43809e6e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1262a6e43809e6e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1262a6e43809e6e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1262a6e43809e6e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1262a6e43809e6e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1262a6e43809e6e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1262a6e43809e6e5)]
    fn reference_1262a6e43809e6e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1262a6e43809e6e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87cdfab8736b99d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87CDFAB8736B99D7,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionid_87cdfab8736b99d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87cdfab8736b99d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87cdfab8736b99d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87cdfab8736b99d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87cdfab8736b99d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87cdfab8736b99d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87cdfab8736b99d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87cdfab8736b99d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87cdfab8736b99d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87cdfab8736b99d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87cdfab8736b99d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87cdfab8736b99d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87cdfab8736b99d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87cdfab8736b99d7)]
    fn rust_87cdfab8736b99d7(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87cdfab8736b99d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87cdfab8736b99d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87CDFAB8736B99D7,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionid_87cdfab8736b99d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87cdfab8736b99d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87cdfab8736b99d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87cdfab8736b99d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87cdfab8736b99d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87cdfab8736b99d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87cdfab8736b99d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87cdfab8736b99d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87cdfab8736b99d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87cdfab8736b99d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87cdfab8736b99d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87cdfab8736b99d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87cdfab8736b99d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87cdfab8736b99d7)]
    fn reference_87cdfab8736b99d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87cdfab8736b99d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4fbfd3af655dc743(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FBFD3AF655DC743,
        GROUP_NAME,
        "count_dotnet_subscriptions_subscriptionna_4fbfd3af655dc743"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4fbfd3af655dc743)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4fbfd3af655dc743)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4fbfd3af655dc743)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4fbfd3af655dc743)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4fbfd3af655dc743)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4fbfd3af655dc743)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4fbfd3af655dc743)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4fbfd3af655dc743)]
    #[bench::space_run(args = (8usize), setup = setup_native_4fbfd3af655dc743)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4fbfd3af655dc743)]
    #[bench::alternating(args = (10usize), setup = setup_native_4fbfd3af655dc743)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4fbfd3af655dc743)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4fbfd3af655dc743)]
    fn native_4fbfd3af655dc743(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4fbfd3af655dc743"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fbfd3af655dc743(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FBFD3AF655DC743,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionna_4fbfd3af655dc743"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fbfd3af655dc743)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fbfd3af655dc743)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fbfd3af655dc743)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fbfd3af655dc743)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fbfd3af655dc743)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fbfd3af655dc743)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fbfd3af655dc743)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fbfd3af655dc743)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fbfd3af655dc743)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fbfd3af655dc743)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fbfd3af655dc743)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fbfd3af655dc743)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fbfd3af655dc743)]
    fn rust_4fbfd3af655dc743(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fbfd3af655dc743"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fbfd3af655dc743(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FBFD3AF655DC743,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionna_4fbfd3af655dc743"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fbfd3af655dc743)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fbfd3af655dc743)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fbfd3af655dc743)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fbfd3af655dc743)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fbfd3af655dc743)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fbfd3af655dc743)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fbfd3af655dc743)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fbfd3af655dc743)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fbfd3af655dc743)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fbfd3af655dc743)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fbfd3af655dc743)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fbfd3af655dc743)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fbfd3af655dc743)]
    fn reference_4fbfd3af655dc743(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fbfd3af655dc743"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8154ded61e53b57f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8154DED61E53B57F,
        GROUP_NAME,
        "count_dotnet_subscriptions_subscriptionna_8154ded61e53b57f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8154ded61e53b57f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8154ded61e53b57f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8154ded61e53b57f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8154ded61e53b57f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8154ded61e53b57f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8154ded61e53b57f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8154ded61e53b57f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8154ded61e53b57f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8154ded61e53b57f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8154ded61e53b57f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8154ded61e53b57f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8154ded61e53b57f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8154ded61e53b57f)]
    fn native_8154ded61e53b57f(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8154ded61e53b57f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8154ded61e53b57f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8154DED61E53B57F,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionna_8154ded61e53b57f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8154ded61e53b57f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8154ded61e53b57f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8154ded61e53b57f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8154ded61e53b57f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8154ded61e53b57f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8154ded61e53b57f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8154ded61e53b57f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8154ded61e53b57f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8154ded61e53b57f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8154ded61e53b57f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8154ded61e53b57f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8154ded61e53b57f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8154ded61e53b57f)]
    fn rust_8154ded61e53b57f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8154ded61e53b57f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8154ded61e53b57f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8154DED61E53B57F,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionna_8154ded61e53b57f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8154ded61e53b57f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8154ded61e53b57f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8154ded61e53b57f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8154ded61e53b57f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8154ded61e53b57f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8154ded61e53b57f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8154ded61e53b57f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8154ded61e53b57f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8154ded61e53b57f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8154ded61e53b57f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8154ded61e53b57f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8154ded61e53b57f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8154ded61e53b57f)]
    fn reference_8154ded61e53b57f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8154ded61e53b57f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aacc44a7ca7b5a5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AACC44A7CA7B5A5A,
        GROUP_NAME,
        "count_dotnet_subscriptions_subscriptionna_aacc44a7ca7b5a5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aacc44a7ca7b5a5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aacc44a7ca7b5a5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aacc44a7ca7b5a5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aacc44a7ca7b5a5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aacc44a7ca7b5a5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aacc44a7ca7b5a5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aacc44a7ca7b5a5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aacc44a7ca7b5a5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_aacc44a7ca7b5a5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aacc44a7ca7b5a5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_aacc44a7ca7b5a5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aacc44a7ca7b5a5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aacc44a7ca7b5a5a)]
    fn native_aacc44a7ca7b5a5a(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aacc44a7ca7b5a5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aacc44a7ca7b5a5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AACC44A7CA7B5A5A,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionna_aacc44a7ca7b5a5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aacc44a7ca7b5a5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aacc44a7ca7b5a5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aacc44a7ca7b5a5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aacc44a7ca7b5a5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aacc44a7ca7b5a5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aacc44a7ca7b5a5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aacc44a7ca7b5a5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aacc44a7ca7b5a5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aacc44a7ca7b5a5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aacc44a7ca7b5a5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aacc44a7ca7b5a5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aacc44a7ca7b5a5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aacc44a7ca7b5a5a)]
    fn rust_aacc44a7ca7b5a5a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aacc44a7ca7b5a5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aacc44a7ca7b5a5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AACC44A7CA7B5A5A,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionna_aacc44a7ca7b5a5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aacc44a7ca7b5a5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aacc44a7ca7b5a5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aacc44a7ca7b5a5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aacc44a7ca7b5a5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aacc44a7ca7b5a5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aacc44a7ca7b5a5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aacc44a7ca7b5a5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aacc44a7ca7b5a5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aacc44a7ca7b5a5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aacc44a7ca7b5a5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aacc44a7ca7b5a5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aacc44a7ca7b5a5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aacc44a7ca7b5a5a)]
    fn reference_aacc44a7ca7b5a5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aacc44a7ca7b5a5a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d60046260fba12cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D60046260FBA12CF,
        GROUP_NAME,
        "count_dotnet_subscriptions_subscriptionna_d60046260fba12cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d60046260fba12cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d60046260fba12cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d60046260fba12cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d60046260fba12cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d60046260fba12cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d60046260fba12cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d60046260fba12cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d60046260fba12cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_d60046260fba12cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d60046260fba12cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_d60046260fba12cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d60046260fba12cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d60046260fba12cf)]
    fn native_d60046260fba12cf(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d60046260fba12cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d60046260fba12cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D60046260FBA12CF,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionna_d60046260fba12cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d60046260fba12cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d60046260fba12cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d60046260fba12cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d60046260fba12cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d60046260fba12cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d60046260fba12cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d60046260fba12cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d60046260fba12cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d60046260fba12cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d60046260fba12cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d60046260fba12cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d60046260fba12cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d60046260fba12cf)]
    fn rust_d60046260fba12cf(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d60046260fba12cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d60046260fba12cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D60046260FBA12CF,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionna_d60046260fba12cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d60046260fba12cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d60046260fba12cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d60046260fba12cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d60046260fba12cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d60046260fba12cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d60046260fba12cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d60046260fba12cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d60046260fba12cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d60046260fba12cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d60046260fba12cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d60046260fba12cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d60046260fba12cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d60046260fba12cf)]
    fn reference_d60046260fba12cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d60046260fba12cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_755ebb2a9e2f0c1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_755EBB2A9E2F0C1F,
        GROUP_NAME,
        "count_dotnet_subscriptions_subscriptionna_755ebb2a9e2f0c1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_755ebb2a9e2f0c1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_755ebb2a9e2f0c1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_755ebb2a9e2f0c1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_755ebb2a9e2f0c1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_755ebb2a9e2f0c1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_755ebb2a9e2f0c1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_755ebb2a9e2f0c1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_755ebb2a9e2f0c1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_755ebb2a9e2f0c1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_755ebb2a9e2f0c1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_755ebb2a9e2f0c1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_755ebb2a9e2f0c1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_755ebb2a9e2f0c1f)]
    fn native_755ebb2a9e2f0c1f(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_755ebb2a9e2f0c1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_755ebb2a9e2f0c1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_755EBB2A9E2F0C1F,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionna_755ebb2a9e2f0c1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_755ebb2a9e2f0c1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_755ebb2a9e2f0c1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_755ebb2a9e2f0c1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_755ebb2a9e2f0c1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_755ebb2a9e2f0c1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_755ebb2a9e2f0c1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_755ebb2a9e2f0c1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_755ebb2a9e2f0c1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_755ebb2a9e2f0c1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_755ebb2a9e2f0c1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_755ebb2a9e2f0c1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_755ebb2a9e2f0c1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_755ebb2a9e2f0c1f)]
    fn rust_755ebb2a9e2f0c1f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_755ebb2a9e2f0c1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_755ebb2a9e2f0c1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_755EBB2A9E2F0C1F,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionna_755ebb2a9e2f0c1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_755ebb2a9e2f0c1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_755ebb2a9e2f0c1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_755ebb2a9e2f0c1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_755ebb2a9e2f0c1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_755ebb2a9e2f0c1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_755ebb2a9e2f0c1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_755ebb2a9e2f0c1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_755ebb2a9e2f0c1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_755ebb2a9e2f0c1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_755ebb2a9e2f0c1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_755ebb2a9e2f0c1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_755ebb2a9e2f0c1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_755ebb2a9e2f0c1f)]
    fn reference_755ebb2a9e2f0c1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_755ebb2a9e2f0c1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc7a610cf1710cfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC7A610CF1710CFE,
        GROUP_NAME,
        "count_dotnet_subscriptions_subscriptionid_cc7a610cf1710cfe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc7a610cf1710cfe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc7a610cf1710cfe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc7a610cf1710cfe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc7a610cf1710cfe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc7a610cf1710cfe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc7a610cf1710cfe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc7a610cf1710cfe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc7a610cf1710cfe)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc7a610cf1710cfe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc7a610cf1710cfe)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc7a610cf1710cfe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc7a610cf1710cfe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc7a610cf1710cfe)]
    fn native_cc7a610cf1710cfe(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc7a610cf1710cfe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc7a610cf1710cfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC7A610CF1710CFE,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionid_cc7a610cf1710cfe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc7a610cf1710cfe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc7a610cf1710cfe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc7a610cf1710cfe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc7a610cf1710cfe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc7a610cf1710cfe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc7a610cf1710cfe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc7a610cf1710cfe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc7a610cf1710cfe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc7a610cf1710cfe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc7a610cf1710cfe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc7a610cf1710cfe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc7a610cf1710cfe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc7a610cf1710cfe)]
    fn rust_cc7a610cf1710cfe(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc7a610cf1710cfe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc7a610cf1710cfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC7A610CF1710CFE,
        GROUP_NAME,
        "count_rust_subscriptions_subscriptionid_cc7a610cf1710cfe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc7a610cf1710cfe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc7a610cf1710cfe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc7a610cf1710cfe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc7a610cf1710cfe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc7a610cf1710cfe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc7a610cf1710cfe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc7a610cf1710cfe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc7a610cf1710cfe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc7a610cf1710cfe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc7a610cf1710cfe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc7a610cf1710cfe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc7a610cf1710cfe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc7a610cf1710cfe)]
    fn reference_cc7a610cf1710cfe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc7a610cf1710cfe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4158a10e909fabc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4158A10E909FABC5,
        GROUP_NAME,
        "count_dotnet_content_assemblyname_relativ_4158a10e909fabc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4158a10e909fabc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4158a10e909fabc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4158a10e909fabc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4158a10e909fabc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4158a10e909fabc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4158a10e909fabc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4158a10e909fabc5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4158a10e909fabc5)]
    #[bench::space_run(args = (8usize), setup = setup_native_4158a10e909fabc5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4158a10e909fabc5)]
    #[bench::alternating(args = (10usize), setup = setup_native_4158a10e909fabc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4158a10e909fabc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4158a10e909fabc5)]
    fn native_4158a10e909fabc5(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4158a10e909fabc5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4158a10e909fabc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4158A10E909FABC5,
        GROUP_NAME,
        "count_rust_content_assemblyname_relativ_4158a10e909fabc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4158a10e909fabc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4158a10e909fabc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4158a10e909fabc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4158a10e909fabc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4158a10e909fabc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4158a10e909fabc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4158a10e909fabc5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4158a10e909fabc5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4158a10e909fabc5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4158a10e909fabc5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4158a10e909fabc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4158a10e909fabc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4158a10e909fabc5)]
    fn rust_4158a10e909fabc5(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4158a10e909fabc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4158a10e909fabc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4158A10E909FABC5,
        GROUP_NAME,
        "count_rust_content_assemblyname_relativ_4158a10e909fabc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4158a10e909fabc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4158a10e909fabc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4158a10e909fabc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4158a10e909fabc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4158a10e909fabc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4158a10e909fabc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4158a10e909fabc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4158a10e909fabc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4158a10e909fabc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4158a10e909fabc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4158a10e909fabc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4158a10e909fabc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4158a10e909fabc5)]
    fn reference_4158a10e909fabc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4158a10e909fabc5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3eeae62506ef9825(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3EEAE62506EF9825,
        GROUP_NAME,
        "count_dotnet_pattern_3eeae62506ef9825"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3eeae62506ef9825)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3eeae62506ef9825)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3eeae62506ef9825)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3eeae62506ef9825)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3eeae62506ef9825)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3eeae62506ef9825)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3eeae62506ef9825)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3eeae62506ef9825)]
    #[bench::space_run(args = (8usize), setup = setup_native_3eeae62506ef9825)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3eeae62506ef9825)]
    #[bench::alternating(args = (10usize), setup = setup_native_3eeae62506ef9825)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3eeae62506ef9825)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3eeae62506ef9825)]
    fn native_3eeae62506ef9825(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3eeae62506ef9825"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3eeae62506ef9825(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3EEAE62506EF9825,
        GROUP_NAME,
        "count_rust_pattern_3eeae62506ef9825"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3eeae62506ef9825)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3eeae62506ef9825)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3eeae62506ef9825)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3eeae62506ef9825)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3eeae62506ef9825)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3eeae62506ef9825)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3eeae62506ef9825)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3eeae62506ef9825)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3eeae62506ef9825)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3eeae62506ef9825)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3eeae62506ef9825)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3eeae62506ef9825)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3eeae62506ef9825)]
    fn rust_3eeae62506ef9825(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3eeae62506ef9825"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3eeae62506ef9825(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3EEAE62506EF9825,
        GROUP_NAME,
        "count_rust_pattern_3eeae62506ef9825"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3eeae62506ef9825)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3eeae62506ef9825)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3eeae62506ef9825)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3eeae62506ef9825)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3eeae62506ef9825)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3eeae62506ef9825)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3eeae62506ef9825)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3eeae62506ef9825)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3eeae62506ef9825)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3eeae62506ef9825)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3eeae62506ef9825)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3eeae62506ef9825)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3eeae62506ef9825)]
    fn reference_3eeae62506ef9825(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3eeae62506ef9825"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d40fefb23b0ccb46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D40FEFB23B0CCB46,
        GROUP_NAME,
        "count_dotnet_merge_pull_request_d_d40fefb23b0ccb46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d40fefb23b0ccb46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d40fefb23b0ccb46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d40fefb23b0ccb46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d40fefb23b0ccb46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d40fefb23b0ccb46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d40fefb23b0ccb46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d40fefb23b0ccb46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d40fefb23b0ccb46)]
    #[bench::space_run(args = (8usize), setup = setup_native_d40fefb23b0ccb46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d40fefb23b0ccb46)]
    #[bench::alternating(args = (10usize), setup = setup_native_d40fefb23b0ccb46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d40fefb23b0ccb46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d40fefb23b0ccb46)]
    fn native_d40fefb23b0ccb46(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d40fefb23b0ccb46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d40fefb23b0ccb46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D40FEFB23B0CCB46,
        GROUP_NAME,
        "count_rust_merge_pull_request_d_d40fefb23b0ccb46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d40fefb23b0ccb46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d40fefb23b0ccb46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d40fefb23b0ccb46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d40fefb23b0ccb46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d40fefb23b0ccb46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d40fefb23b0ccb46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d40fefb23b0ccb46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d40fefb23b0ccb46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d40fefb23b0ccb46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d40fefb23b0ccb46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d40fefb23b0ccb46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d40fefb23b0ccb46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d40fefb23b0ccb46)]
    fn rust_d40fefb23b0ccb46(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d40fefb23b0ccb46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d40fefb23b0ccb46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D40FEFB23B0CCB46,
        GROUP_NAME,
        "count_rust_merge_pull_request_d_d40fefb23b0ccb46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d40fefb23b0ccb46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d40fefb23b0ccb46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d40fefb23b0ccb46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d40fefb23b0ccb46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d40fefb23b0ccb46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d40fefb23b0ccb46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d40fefb23b0ccb46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d40fefb23b0ccb46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d40fefb23b0ccb46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d40fefb23b0ccb46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d40fefb23b0ccb46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d40fefb23b0ccb46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d40fefb23b0ccb46)]
    fn reference_d40fefb23b0ccb46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d40fefb23b0ccb46"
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
                criterion::BenchmarkId::new(NATIVE_4F6F3435B893A073.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4f6f3435b893a073(regime);
                    bencher.iter(|| native_4f6f3435b893a073(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F6F3435B893A073.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f6f3435b893a073(regime);
                    bencher.iter(|| rust_4f6f3435b893a073(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F6F3435B893A073.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f6f3435b893a073(regime);
                    bencher.iter(|| reference_4f6f3435b893a073(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_13BB4B0F890FC8F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_13bb4b0f890fc8f6(regime);
                    bencher.iter(|| native_13bb4b0f890fc8f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_13BB4B0F890FC8F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_13bb4b0f890fc8f6(regime);
                    bencher.iter(|| rust_13bb4b0f890fc8f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_13BB4B0F890FC8F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_13bb4b0f890fc8f6(regime);
                    bencher.iter(|| reference_13bb4b0f890fc8f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA43E2E430D9F489.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca43e2e430d9f489(regime);
                    bencher.iter(|| native_ca43e2e430d9f489(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA43E2E430D9F489.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca43e2e430d9f489(regime);
                    bencher.iter(|| rust_ca43e2e430d9f489(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA43E2E430D9F489.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca43e2e430d9f489(regime);
                    bencher.iter(|| reference_ca43e2e430d9f489(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50DF8A087EB75C84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50df8a087eb75c84(regime);
                    bencher.iter(|| rust_50df8a087eb75c84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50DF8A087EB75C84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50df8a087eb75c84(regime);
                    bencher.iter(|| reference_50df8a087eb75c84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67A823093BDE0E4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67a823093bde0e4b(regime);
                    bencher.iter(|| rust_67a823093bde0e4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67A823093BDE0E4B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67a823093bde0e4b(regime);
                    bencher.iter(|| reference_67a823093bde0e4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E716F4D653D7574.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e716f4d653d7574(regime);
                    bencher.iter(|| rust_0e716f4d653d7574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E716F4D653D7574.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e716f4d653d7574(regime);
                    bencher.iter(|| reference_0e716f4d653d7574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2401415D8CC29D3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2401415d8cc29d3b(regime);
                    bencher.iter(|| rust_2401415d8cc29d3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2401415D8CC29D3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2401415d8cc29d3b(regime);
                    bencher.iter(|| reference_2401415d8cc29d3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_99D841D641CC037C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_99d841d641cc037c(regime);
                    bencher.iter(|| native_99d841d641cc037c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99D841D641CC037C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99d841d641cc037c(regime);
                    bencher.iter(|| rust_99d841d641cc037c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99D841D641CC037C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99d841d641cc037c(regime);
                    bencher.iter(|| reference_99d841d641cc037c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_479FDF367BE7AB4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_479fdf367be7ab4c(regime);
                    bencher.iter(|| native_479fdf367be7ab4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_479FDF367BE7AB4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_479fdf367be7ab4c(regime);
                    bencher.iter(|| rust_479fdf367be7ab4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_479FDF367BE7AB4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_479fdf367be7ab4c(regime);
                    bencher.iter(|| reference_479fdf367be7ab4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4594A1B4069B6587.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4594a1b4069b6587(regime);
                    bencher.iter(|| native_4594a1b4069b6587(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4594A1B4069B6587.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4594a1b4069b6587(regime);
                    bencher.iter(|| rust_4594a1b4069b6587(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4594A1B4069B6587.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4594a1b4069b6587(regime);
                    bencher.iter(|| reference_4594a1b4069b6587(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2EDD535C76F740E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2edd535c76f740e(regime);
                    bencher.iter(|| rust_f2edd535c76f740e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2EDD535C76F740E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2edd535c76f740e(regime);
                    bencher.iter(|| reference_f2edd535c76f740e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_665649A34C0CF997.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_665649a34c0cf997(regime);
                    bencher.iter(|| rust_665649a34c0cf997(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_665649A34C0CF997.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_665649a34c0cf997(regime);
                    bencher.iter(|| reference_665649a34c0cf997(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E12950DCBC106A2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e12950dcbc106a2c(regime);
                    bencher.iter(|| native_e12950dcbc106a2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E12950DCBC106A2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e12950dcbc106a2c(regime);
                    bencher.iter(|| rust_e12950dcbc106a2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E12950DCBC106A2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e12950dcbc106a2c(regime);
                    bencher.iter(|| reference_e12950dcbc106a2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C7C9A77E7147EB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c7c9a77e7147eb0(regime);
                    bencher.iter(|| native_8c7c9a77e7147eb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C7C9A77E7147EB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c7c9a77e7147eb0(regime);
                    bencher.iter(|| rust_8c7c9a77e7147eb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C7C9A77E7147EB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c7c9a77e7147eb0(regime);
                    bencher.iter(|| reference_8c7c9a77e7147eb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0AF4C82CD1C5DFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0af4c82cd1c5dfd(regime);
                    bencher.iter(|| native_f0af4c82cd1c5dfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0AF4C82CD1C5DFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0af4c82cd1c5dfd(regime);
                    bencher.iter(|| rust_f0af4c82cd1c5dfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0AF4C82CD1C5DFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0af4c82cd1c5dfd(regime);
                    bencher.iter(|| reference_f0af4c82cd1c5dfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_153709534AB9EAFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_153709534ab9eafe(regime);
                    bencher.iter(|| native_153709534ab9eafe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_153709534AB9EAFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_153709534ab9eafe(regime);
                    bencher.iter(|| rust_153709534ab9eafe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_153709534AB9EAFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_153709534ab9eafe(regime);
                    bencher.iter(|| reference_153709534ab9eafe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51D4490D97D3790E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51d4490d97d3790e(regime);
                    bencher.iter(|| rust_51d4490d97d3790e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51D4490D97D3790E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51d4490d97d3790e(regime);
                    bencher.iter(|| reference_51d4490d97d3790e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A4054003CE243270.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a4054003ce243270(regime);
                    bencher.iter(|| native_a4054003ce243270(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4054003CE243270.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4054003ce243270(regime);
                    bencher.iter(|| rust_a4054003ce243270(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4054003CE243270.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4054003ce243270(regime);
                    bencher.iter(|| reference_a4054003ce243270(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8A4F7403BA1557E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8a4f7403ba1557e(regime);
                    bencher.iter(|| native_d8a4f7403ba1557e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8A4F7403BA1557E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8a4f7403ba1557e(regime);
                    bencher.iter(|| rust_d8a4f7403ba1557e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8A4F7403BA1557E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8a4f7403ba1557e(regime);
                    bencher.iter(|| reference_d8a4f7403ba1557e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8CC16153BAF29995.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8cc16153baf29995(regime);
                    bencher.iter(|| native_8cc16153baf29995(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CC16153BAF29995.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cc16153baf29995(regime);
                    bencher.iter(|| rust_8cc16153baf29995(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CC16153BAF29995.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cc16153baf29995(regime);
                    bencher.iter(|| reference_8cc16153baf29995(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C56ADC663AF34FF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c56adc663af34ff7(regime);
                    bencher.iter(|| native_c56adc663af34ff7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C56ADC663AF34FF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c56adc663af34ff7(regime);
                    bencher.iter(|| rust_c56adc663af34ff7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C56ADC663AF34FF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c56adc663af34ff7(regime);
                    bencher.iter(|| reference_c56adc663af34ff7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1262A6E43809E6E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1262a6e43809e6e5(regime);
                    bencher.iter(|| native_1262a6e43809e6e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1262A6E43809E6E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1262a6e43809e6e5(regime);
                    bencher.iter(|| rust_1262a6e43809e6e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1262A6E43809E6E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1262a6e43809e6e5(regime);
                    bencher.iter(|| reference_1262a6e43809e6e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87CDFAB8736B99D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87cdfab8736b99d7(regime);
                    bencher.iter(|| rust_87cdfab8736b99d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87CDFAB8736B99D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87cdfab8736b99d7(regime);
                    bencher.iter(|| reference_87cdfab8736b99d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FBFD3AF655DC743.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4fbfd3af655dc743(regime);
                    bencher.iter(|| native_4fbfd3af655dc743(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FBFD3AF655DC743.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fbfd3af655dc743(regime);
                    bencher.iter(|| rust_4fbfd3af655dc743(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FBFD3AF655DC743.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fbfd3af655dc743(regime);
                    bencher.iter(|| reference_4fbfd3af655dc743(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8154DED61E53B57F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8154ded61e53b57f(regime);
                    bencher.iter(|| native_8154ded61e53b57f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8154DED61E53B57F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8154ded61e53b57f(regime);
                    bencher.iter(|| rust_8154ded61e53b57f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8154DED61E53B57F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8154ded61e53b57f(regime);
                    bencher.iter(|| reference_8154ded61e53b57f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AACC44A7CA7B5A5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aacc44a7ca7b5a5a(regime);
                    bencher.iter(|| native_aacc44a7ca7b5a5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AACC44A7CA7B5A5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aacc44a7ca7b5a5a(regime);
                    bencher.iter(|| rust_aacc44a7ca7b5a5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AACC44A7CA7B5A5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aacc44a7ca7b5a5a(regime);
                    bencher.iter(|| reference_aacc44a7ca7b5a5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D60046260FBA12CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d60046260fba12cf(regime);
                    bencher.iter(|| native_d60046260fba12cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D60046260FBA12CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d60046260fba12cf(regime);
                    bencher.iter(|| rust_d60046260fba12cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D60046260FBA12CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d60046260fba12cf(regime);
                    bencher.iter(|| reference_d60046260fba12cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_755EBB2A9E2F0C1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_755ebb2a9e2f0c1f(regime);
                    bencher.iter(|| native_755ebb2a9e2f0c1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_755EBB2A9E2F0C1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_755ebb2a9e2f0c1f(regime);
                    bencher.iter(|| rust_755ebb2a9e2f0c1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_755EBB2A9E2F0C1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_755ebb2a9e2f0c1f(regime);
                    bencher.iter(|| reference_755ebb2a9e2f0c1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC7A610CF1710CFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc7a610cf1710cfe(regime);
                    bencher.iter(|| native_cc7a610cf1710cfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC7A610CF1710CFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc7a610cf1710cfe(regime);
                    bencher.iter(|| rust_cc7a610cf1710cfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC7A610CF1710CFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc7a610cf1710cfe(regime);
                    bencher.iter(|| reference_cc7a610cf1710cfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4158A10E909FABC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4158a10e909fabc5(regime);
                    bencher.iter(|| native_4158a10e909fabc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4158A10E909FABC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4158a10e909fabc5(regime);
                    bencher.iter(|| rust_4158a10e909fabc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4158A10E909FABC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4158a10e909fabc5(regime);
                    bencher.iter(|| reference_4158a10e909fabc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3EEAE62506EF9825.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3eeae62506ef9825(regime);
                    bencher.iter(|| native_3eeae62506ef9825(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3EEAE62506EF9825.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3eeae62506ef9825(regime);
                    bencher.iter(|| rust_3eeae62506ef9825(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3EEAE62506EF9825.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3eeae62506ef9825(regime);
                    bencher.iter(|| reference_3eeae62506ef9825(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D40FEFB23B0CCB46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d40fefb23b0ccb46(regime);
                    bencher.iter(|| native_d40fefb23b0ccb46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D40FEFB23B0CCB46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d40fefb23b0ccb46(regime);
                    bencher.iter(|| rust_d40fefb23b0ccb46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D40FEFB23B0CCB46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d40fefb23b0ccb46(regime);
                    bencher.iter(|| reference_d40fefb23b0ccb46(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_4F6F3435B893A073 , RUST_4F6F3435B893A073 , REFERENCE_4F6F3435B893A073 , NATIVE_13BB4B0F890FC8F6 , RUST_13BB4B0F890FC8F6 , REFERENCE_13BB4B0F890FC8F6 , NATIVE_CA43E2E430D9F489 , RUST_CA43E2E430D9F489 , REFERENCE_CA43E2E430D9F489 , RUST_50DF8A087EB75C84 , REFERENCE_50DF8A087EB75C84 , RUST_67A823093BDE0E4B , REFERENCE_67A823093BDE0E4B , RUST_0E716F4D653D7574 , REFERENCE_0E716F4D653D7574 , RUST_2401415D8CC29D3B , REFERENCE_2401415D8CC29D3B , NATIVE_99D841D641CC037C , RUST_99D841D641CC037C , REFERENCE_99D841D641CC037C , NATIVE_479FDF367BE7AB4C , RUST_479FDF367BE7AB4C , REFERENCE_479FDF367BE7AB4C , NATIVE_4594A1B4069B6587 , RUST_4594A1B4069B6587 , REFERENCE_4594A1B4069B6587 , RUST_F2EDD535C76F740E , REFERENCE_F2EDD535C76F740E , RUST_665649A34C0CF997 , REFERENCE_665649A34C0CF997 , NATIVE_E12950DCBC106A2C , RUST_E12950DCBC106A2C , REFERENCE_E12950DCBC106A2C , NATIVE_8C7C9A77E7147EB0 , RUST_8C7C9A77E7147EB0 , REFERENCE_8C7C9A77E7147EB0 , NATIVE_F0AF4C82CD1C5DFD , RUST_F0AF4C82CD1C5DFD , REFERENCE_F0AF4C82CD1C5DFD , NATIVE_153709534AB9EAFE , RUST_153709534AB9EAFE , REFERENCE_153709534AB9EAFE , RUST_51D4490D97D3790E , REFERENCE_51D4490D97D3790E , NATIVE_A4054003CE243270 , RUST_A4054003CE243270 , REFERENCE_A4054003CE243270 , NATIVE_D8A4F7403BA1557E , RUST_D8A4F7403BA1557E , REFERENCE_D8A4F7403BA1557E , NATIVE_8CC16153BAF29995 , RUST_8CC16153BAF29995 , REFERENCE_8CC16153BAF29995 , NATIVE_C56ADC663AF34FF7 , RUST_C56ADC663AF34FF7 , REFERENCE_C56ADC663AF34FF7 , NATIVE_1262A6E43809E6E5 , RUST_1262A6E43809E6E5 , REFERENCE_1262A6E43809E6E5 , RUST_87CDFAB8736B99D7 , REFERENCE_87CDFAB8736B99D7 , NATIVE_4FBFD3AF655DC743 , RUST_4FBFD3AF655DC743 , REFERENCE_4FBFD3AF655DC743 , NATIVE_8154DED61E53B57F , RUST_8154DED61E53B57F , REFERENCE_8154DED61E53B57F , NATIVE_AACC44A7CA7B5A5A , RUST_AACC44A7CA7B5A5A , REFERENCE_AACC44A7CA7B5A5A , NATIVE_D60046260FBA12CF , RUST_D60046260FBA12CF , REFERENCE_D60046260FBA12CF , NATIVE_755EBB2A9E2F0C1F , RUST_755EBB2A9E2F0C1F , REFERENCE_755EBB2A9E2F0C1F , NATIVE_CC7A610CF1710CFE , RUST_CC7A610CF1710CFE , REFERENCE_CC7A610CF1710CFE , NATIVE_4158A10E909FABC5 , RUST_4158A10E909FABC5 , REFERENCE_4158A10E909FABC5 , NATIVE_3EEAE62506EF9825 , RUST_3EEAE62506EF9825 , REFERENCE_3EEAE62506EF9825 , NATIVE_D40FEFB23B0CCB46 , RUST_D40FEFB23B0CCB46 , REFERENCE_D40FEFB23B0CCB46] , } , } ,);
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
