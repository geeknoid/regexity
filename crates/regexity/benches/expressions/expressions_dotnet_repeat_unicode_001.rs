//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_repeat_unicode_001";
regexity::regex!(
    Native0,
    "(.*?)/resourcegroups/(?<rgname>\\S+)/providers/(.*?)",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(.*?)/resourcegroups/(?<rgname>\\S+)/providers/(.*?)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(.*?)/providers/microsoft.apimanagement/service/(?<serviceName>[^/]+)/users/(?<userId>[^/]+)",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(.*?)/providers/microsoft.apimanagement/service/(?<serviceName>[^/]+)/users/(?<userId>[^/]+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(.*?)/providers/microsoft.apimanagement/service/(?<serviceName>[^/]+)/loggers/(?<loggerId>[^/]+)",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(.*?)/providers/microsoft.apimanagement/service/(?<serviceName>[^/]+)/loggers/(?<loggerId>[^/]+)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(.*?)/providers/microsoft.apimanagement/service/(?<serviceName>[^/]+)/products/(?<productId>[^/]+)",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(.*?)/providers/microsoft.apimanagement/service/(?<serviceName>[^/]+)/products/(?<productId>[^/]+)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(.*?)/providers/microsoft.apimanagement/service/(?<serviceName>[^/]+)/apiVersionSets/(?<apiVersionSetId>[^/]+)",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(.*?)/providers/microsoft.apimanagement/service/(?<serviceName>[^/]+)/apiVersionSets/(?<apiVersionSetId>[^/]+)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?<extendedId>.*?)/providers/microsoft.security.*?",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(?<extendedId>.*?)/providers/microsoft.security.*?",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?<name>.*)\\((?<year>[0-9]{4})\\)",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(?<name>.*)\\((?<year>[0-9]{4})\\)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?<NetTypeName>.*)#(?<CimNamespace>.*)[/\\\\](?<CimClassName>.*)",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(?<NetTypeName>.*)#(?<CimNamespace>.*)[/\\\\](?<CimClassName>.*)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?<name>.*) \\((?<instrument>.*)\\)",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(?<name>.*) \\((?<instrument>.*)\\)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(.*) \\([ ]*AKA[ ]+(.*)\\)", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(.*) \\([ ]*AKA[ ]+(.*)\\)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "([\\s-])Х+([\\)\\]])", dialect = DotNet);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "([\\s-])Х+([\\)\\]])", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "([\\s-])Х+([\\s\\)\\]])", dialect = DotNet);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "([\\s-])Х+([\\s\\)\\]])", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(?<field>\\d):\\s+(?<value>\\d+)",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(?<field>\\d):\\s+(?<value>\\d+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(src)\\s*=\\s*\"(content/[^\"]+)\"",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(src)\\s*=\\s*\"(content/[^\"]+)\"", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(srcset)\\s*=\\s*\"(content/[^\"]+)\"",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(srcset)\\s*=\\s*\"(content/[^\"]+)\"",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[\\[\\(]([^\\]\\)]+)[\\]\\)]", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[\\[\\(]([^\\]\\)]+)[\\]\\)]", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[S|s]\\d+[E|e]\\d+", dialect = DotNet);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[S|s]\\d+[E|e]\\d+", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[\\[\\(]\\s*[\\)\\]]", dialect = DotNet);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[\\[\\(]\\s*[\\)\\]]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\d+(\\.\\d +) + ", dialect = DotNet);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\d+(\\.\\d +) + ", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\d+[\\.:/]\\d+", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\d+[\\.:/]\\d+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, ".+ \\[(.+)\\]", dialect = DotNet);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, ".+ \\[(.+)\\]", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, ".+'(.+)'.+'(.+)'.+", dialect = DotNet);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, ".+'(.+)'.+'(.+)'.+", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[^/+]+\\+", dialect = DotNet);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[^/+]+\\+", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\d{3,4}p", dialect = DotNet);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\d{3,4}p", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "[\\p{Ll}\\p{Lu}\\p{Lt}\\p{Lo}\\p{Lm}]{1,100}-[\\p{Ll}\\p{Lu}\\p{Lt}\\p{Lo}\\p{Lm}\\p{Nd}]{1,100}",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "[\\p{Ll}\\p{Lu}\\p{Lt}\\p{Lo}\\p{Lm}]{1,100}-[\\p{Ll}\\p{Lu}\\p{Lt}\\p{Lo}\\p{Lm}\\p{Nd}]{1,100}",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\d{2}-\\d{2}-\\d{4} \\d{2}:\\d{2}",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\d{2}-\\d{2}-\\d{4} \\d{2}:\\d{2}", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\d{4}-\\d{2}-\\d{2} \\d{2}:\\d{2} [AaPp][Mm]",
    dialect = DotNet
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\d{4}-\\d{2}-\\d{2} \\d{2}:\\d{2} [AaPp][Mm]",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\s*?([\\d\\.]+)\\s*?([^\\d\\s\\.]+)\\s*?",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\s*?([\\d\\.]+)\\s*?([^\\d\\s\\.]+)\\s*?",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\s*(.*?)\\|(.*?) = (.*?)\\|(.+)",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\s*(.*?)\\|(.*?) = (.*?)\\|(.+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\s*(?<name>.*) = \"(?<value>.*)\"",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\s*(?<name>.*) = \"(?<value>.*)\"", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\s*([^'])\\{[^{}]*\\}", dialect = DotNet);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\s*([^'])\\{[^{}]*\\}", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\s*(?:[<>?*|])", dialect = DotNet);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\s*(?:[<>?*|])", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 678usize,
        id: "e36ca34755376885",
        pattern: "(.*?)/resourcegroups/(?<rgname>\\S+)/providers/(.*?)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Compute/Compute/Generated/ComputeAutomationBaseCmdlet.cs",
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
        index: 677usize,
        id: "2390e67bea983611",
        pattern: "(.*?)/providers/microsoft.apimanagement/service/(?<serviceName>[^/]+)/users/(?<userId>[^/]+)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/ApiManagement/ApiManagement.ServiceManagement/Helpers/Utils.cs",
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
        index: 675usize,
        id: "308d4bc812443e6b",
        pattern: "(.*?)/providers/microsoft.apimanagement/service/(?<serviceName>[^/]+)/loggers/(?<loggerId>[^/]+)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/ApiManagement/ApiManagement.ServiceManagement/Helpers/Utils.cs",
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
        index: 676usize,
        id: "c2ae866c8b1212b9",
        pattern: "(.*?)/providers/microsoft.apimanagement/service/(?<serviceName>[^/]+)/products/(?<productId>[^/]+)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/ApiManagement/ApiManagement.ServiceManagement/Helpers/Utils.cs",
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
        index: 674usize,
        id: "fcd8db640a56fb8d",
        pattern: "(.*?)/providers/microsoft.apimanagement/service/(?<serviceName>[^/]+)/apiVersionSets/(?<apiVersionSetId>[^/]+)",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/ApiManagement/ApiManagement.ServiceManagement/Helpers/Utils.cs",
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
        index: 1321usize,
        id: "2c81a3efa18feedd",
        pattern: "(?<extendedId>.*?)/providers/microsoft.security.*?",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Security/Security/Common/AzureIdUtilities.cs",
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
        index: 1348usize,
        id: "b6d702c3c98c7b38",
        pattern: "(?<name>.*)\\((?<year>[0-9]{4})\\)",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Emby.Naming/Book/BookFileNameParser.cs",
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
        index: 1309usize,
        id: "8cd3a4b4d0e39dcd",
        pattern: "(?<NetTypeName>.*)#(?<CimNamespace>.*)[/\\\\](?<CimClassName>.*)",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/engine/parser/TypeInferenceVisitor.cs",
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
        index: 1345usize,
        id: "76f6926f9d2d04d2",
        pattern: "(?<name>.*) \\((?<instrument>.*)\\)",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/MediaBrowser.MediaEncoding/Probing/ProbeResultNormalizer.cs",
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
        index: 634usize,
        id: "8fff19bdbb9c7726",
        pattern: "(.*) \\([ ]*AKA[ ]+(.*)\\)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 2424usize,
        id: "c1f535c6682a2c79",
        pattern: "([\\s-])Х+([\\)\\]])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Toloka.cs",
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
        index: 2425usize,
        id: "c6d29849cd1e1e3c",
        pattern: "([\\s-])Х+([\\s\\)\\]])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
        index: 1323usize,
        id: "78c1b416ab6be47d",
        pattern: "(?<field>\\d):\\s+(?<value>\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Microsoft.Win32.Msi/ProgressEventArgs.cs",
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
        index: 3188usize,
        id: "6b3d8bf823c5b663",
        pattern: "(src)\\s*=\\s*\"(content/[^\"]+)\"",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs/Utilities/MarkdownToHtml.cs",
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
        index: 3189usize,
        id: "dbcb4d778bf40bd1",
        pattern: "(srcset)\\s*=\\s*\"(content/[^\"]+)\"",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs/Utilities/MarkdownToHtml.cs",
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
        index: 5636usize,
        id: "9082e55cb270091a",
        pattern: "[\\[\\(]([^\\]\\)]+)[\\]\\)]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/DivxTotal.cs",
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
        index: 5607usize,
        id: "3e47ac0b551a5ff1",
        pattern: "[S|s]\\d+[E|e]\\d+",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/MejorTorrent.cs",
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
        index: 5639usize,
        id: "c6efd9e7d2c702df",
        pattern: "[\\[\\(]\\s*[\\)\\]]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
        index: 8021usize,
        id: "f4f2f203dda143e3",
        pattern: "\\d+(\\.\\d +) + ",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/mkbundle/mkbundle.cs",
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
        index: 8029usize,
        id: "497f7e4418b26022",
        pattern: "\\d+[\\.:/]\\d+",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/launcher/Plugins/Microsoft.PowerToys.Run.Plugin.TimeDate/Components/SearchController.cs",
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
        index: 3525usize,
        id: "c4e7720a58a65526",
        pattern: ".+ \\[(.+)\\]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/BrasilTracker.cs",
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
        index: 3527usize,
        id: "fd83bea9862a807a",
        pattern: ".+'(.+)'.+'(.+)'.+",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/fsharp/blob/c251d06dc38db89fa6df30b0b17a233e0ffe403d/vsintegration/src/FSharp.Editor/CodeFixes/RenameParamToMatchSignature.fs",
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
        index: 5892usize,
        id: "0b9a5fb0f9d93dc7",
        pattern: "[^/+]+\\+",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Configuration/StructuredMimeTypesCollection.cs",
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
        index: 8052usize,
        id: "4fc864da615f0796",
        pattern: "\\d{3,4}p",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/SubsPlease.cs",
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
        index: 5699usize,
        id: "1a5b0fb4519d78ec",
        pattern: "[\\p{Ll}\\p{Lu}\\p{Lt}\\p{Lo}\\p{Lm}]{1,100}-[\\p{Ll}\\p{Lu}\\p{Lt}\\p{Lo}\\p{Lm}\\p{Nd}]{1,100}",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/cimSupport/cmdletization/ScriptWriter.cs",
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
        index: 8051usize,
        id: "3a72de91e5337823",
        pattern: "\\d{2}-\\d{2}-\\d{4} \\d{2}:\\d{2}",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/XSpeeds.cs",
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
        index: 8053usize,
        id: "550ff8f631f15ac1",
        pattern: "\\d{4}-\\d{2}-\\d{2} \\d{2}:\\d{2} [AaPp][Mm]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/ImmortalSeed.cs",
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
        index: 8235usize,
        id: "2f3bac3443f3262a",
        pattern: "\\s*?([\\d\\.]+)\\s*?([^\\d\\s\\.]+)\\s*?",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/DateTimeUtil.cs",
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
        index: 8173usize,
        id: "653c4d4355b7d3df",
        pattern: "\\s*(.*?)\\|(.*?) = (.*?)\\|(.+)",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/xbuild/SolutionParser.cs",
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
        index: 8187usize,
        id: "b4be8385865d5d73",
        pattern: "\\s*(?<name>.*) = \"(?<value>.*)\"",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/xbuild/SolutionParser.cs",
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
        index: 8203usize,
        id: "fc8fe0c088d3666a",
        pattern: "\\s*([^'])\\{[^{}]*\\}",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/coreclr/ilasm/GrammarExtractor/Program.cs",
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
        index: 8184usize,
        id: "7972a67b0a86de1f",
        pattern: "\\s*(?:[<>?*|])",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
    fn setup_native_e36ca34755376885(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E36CA34755376885,
        GROUP_NAME,
        "count_dotnet_resourcegroups_rgname_s_prov_e36ca34755376885"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e36ca34755376885)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e36ca34755376885)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e36ca34755376885)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e36ca34755376885)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e36ca34755376885)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e36ca34755376885)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e36ca34755376885)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e36ca34755376885)]
    #[bench::space_run(args = (8usize), setup = setup_native_e36ca34755376885)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e36ca34755376885)]
    #[bench::alternating(args = (10usize), setup = setup_native_e36ca34755376885)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e36ca34755376885)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e36ca34755376885)]
    fn native_e36ca34755376885(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e36ca34755376885"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e36ca34755376885(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E36CA34755376885,
        GROUP_NAME,
        "count_rust_resourcegroups_rgname_s_prov_e36ca34755376885"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e36ca34755376885)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e36ca34755376885)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e36ca34755376885)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e36ca34755376885)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e36ca34755376885)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e36ca34755376885)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e36ca34755376885)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e36ca34755376885)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e36ca34755376885)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e36ca34755376885)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e36ca34755376885)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e36ca34755376885)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e36ca34755376885)]
    fn rust_e36ca34755376885(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e36ca34755376885"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e36ca34755376885(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E36CA34755376885,
        GROUP_NAME,
        "count_rust_resourcegroups_rgname_s_prov_e36ca34755376885"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e36ca34755376885)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e36ca34755376885)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e36ca34755376885)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e36ca34755376885)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e36ca34755376885)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e36ca34755376885)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e36ca34755376885)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e36ca34755376885)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e36ca34755376885)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e36ca34755376885)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e36ca34755376885)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e36ca34755376885)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e36ca34755376885)]
    fn reference_e36ca34755376885(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e36ca34755376885"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2390e67bea983611(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2390E67BEA983611,
        GROUP_NAME,
        "count_dotnet_providers_microsoft_apimanag_2390e67bea983611"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2390e67bea983611)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2390e67bea983611)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2390e67bea983611)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2390e67bea983611)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2390e67bea983611)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2390e67bea983611)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2390e67bea983611)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2390e67bea983611)]
    #[bench::space_run(args = (8usize), setup = setup_native_2390e67bea983611)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2390e67bea983611)]
    #[bench::alternating(args = (10usize), setup = setup_native_2390e67bea983611)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2390e67bea983611)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2390e67bea983611)]
    fn native_2390e67bea983611(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2390e67bea983611"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2390e67bea983611(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2390E67BEA983611,
        GROUP_NAME,
        "count_rust_providers_microsoft_apimanag_2390e67bea983611"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2390e67bea983611)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2390e67bea983611)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2390e67bea983611)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2390e67bea983611)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2390e67bea983611)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2390e67bea983611)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2390e67bea983611)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2390e67bea983611)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2390e67bea983611)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2390e67bea983611)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2390e67bea983611)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2390e67bea983611)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2390e67bea983611)]
    fn rust_2390e67bea983611(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2390e67bea983611"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2390e67bea983611(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2390E67BEA983611,
        GROUP_NAME,
        "count_rust_providers_microsoft_apimanag_2390e67bea983611"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2390e67bea983611)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2390e67bea983611)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2390e67bea983611)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2390e67bea983611)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2390e67bea983611)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2390e67bea983611)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2390e67bea983611)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2390e67bea983611)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2390e67bea983611)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2390e67bea983611)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2390e67bea983611)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2390e67bea983611)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2390e67bea983611)]
    fn reference_2390e67bea983611(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2390e67bea983611"
        );
        std::hint::black_box(result)
    }
    fn setup_native_308d4bc812443e6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_308D4BC812443E6B,
        GROUP_NAME,
        "count_dotnet_providers_microsoft_apimanag_308d4bc812443e6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_308d4bc812443e6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_308d4bc812443e6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_308d4bc812443e6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_308d4bc812443e6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_308d4bc812443e6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_308d4bc812443e6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_308d4bc812443e6b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_308d4bc812443e6b)]
    #[bench::space_run(args = (8usize), setup = setup_native_308d4bc812443e6b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_308d4bc812443e6b)]
    #[bench::alternating(args = (10usize), setup = setup_native_308d4bc812443e6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_308d4bc812443e6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_308d4bc812443e6b)]
    fn native_308d4bc812443e6b(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_308d4bc812443e6b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_308d4bc812443e6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_308D4BC812443E6B,
        GROUP_NAME,
        "count_rust_providers_microsoft_apimanag_308d4bc812443e6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_308d4bc812443e6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_308d4bc812443e6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_308d4bc812443e6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_308d4bc812443e6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_308d4bc812443e6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_308d4bc812443e6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_308d4bc812443e6b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_308d4bc812443e6b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_308d4bc812443e6b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_308d4bc812443e6b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_308d4bc812443e6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_308d4bc812443e6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_308d4bc812443e6b)]
    fn rust_308d4bc812443e6b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_308d4bc812443e6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_308d4bc812443e6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_308D4BC812443E6B,
        GROUP_NAME,
        "count_rust_providers_microsoft_apimanag_308d4bc812443e6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_308d4bc812443e6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_308d4bc812443e6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_308d4bc812443e6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_308d4bc812443e6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_308d4bc812443e6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_308d4bc812443e6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_308d4bc812443e6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_308d4bc812443e6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_308d4bc812443e6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_308d4bc812443e6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_308d4bc812443e6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_308d4bc812443e6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_308d4bc812443e6b)]
    fn reference_308d4bc812443e6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_308d4bc812443e6b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c2ae866c8b1212b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C2AE866C8B1212B9,
        GROUP_NAME,
        "count_dotnet_providers_microsoft_apimanag_c2ae866c8b1212b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c2ae866c8b1212b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c2ae866c8b1212b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c2ae866c8b1212b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c2ae866c8b1212b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c2ae866c8b1212b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c2ae866c8b1212b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c2ae866c8b1212b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c2ae866c8b1212b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_c2ae866c8b1212b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c2ae866c8b1212b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_c2ae866c8b1212b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c2ae866c8b1212b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c2ae866c8b1212b9)]
    fn native_c2ae866c8b1212b9(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c2ae866c8b1212b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2ae866c8b1212b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2AE866C8B1212B9,
        GROUP_NAME,
        "count_rust_providers_microsoft_apimanag_c2ae866c8b1212b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2ae866c8b1212b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2ae866c8b1212b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2ae866c8b1212b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2ae866c8b1212b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2ae866c8b1212b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2ae866c8b1212b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2ae866c8b1212b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2ae866c8b1212b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2ae866c8b1212b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2ae866c8b1212b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2ae866c8b1212b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2ae866c8b1212b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2ae866c8b1212b9)]
    fn rust_c2ae866c8b1212b9(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2ae866c8b1212b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2ae866c8b1212b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2AE866C8B1212B9,
        GROUP_NAME,
        "count_rust_providers_microsoft_apimanag_c2ae866c8b1212b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2ae866c8b1212b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2ae866c8b1212b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2ae866c8b1212b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2ae866c8b1212b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2ae866c8b1212b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2ae866c8b1212b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2ae866c8b1212b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2ae866c8b1212b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2ae866c8b1212b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2ae866c8b1212b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2ae866c8b1212b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2ae866c8b1212b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2ae866c8b1212b9)]
    fn reference_c2ae866c8b1212b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2ae866c8b1212b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fcd8db640a56fb8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FCD8DB640A56FB8D,
        GROUP_NAME,
        "count_dotnet_providers_microsoft_apimanag_fcd8db640a56fb8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fcd8db640a56fb8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fcd8db640a56fb8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fcd8db640a56fb8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fcd8db640a56fb8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fcd8db640a56fb8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fcd8db640a56fb8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fcd8db640a56fb8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fcd8db640a56fb8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_fcd8db640a56fb8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fcd8db640a56fb8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_fcd8db640a56fb8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fcd8db640a56fb8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fcd8db640a56fb8d)]
    fn native_fcd8db640a56fb8d(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fcd8db640a56fb8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcd8db640a56fb8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCD8DB640A56FB8D,
        GROUP_NAME,
        "count_rust_providers_microsoft_apimanag_fcd8db640a56fb8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fcd8db640a56fb8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcd8db640a56fb8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcd8db640a56fb8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcd8db640a56fb8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcd8db640a56fb8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcd8db640a56fb8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcd8db640a56fb8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcd8db640a56fb8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcd8db640a56fb8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcd8db640a56fb8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcd8db640a56fb8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcd8db640a56fb8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcd8db640a56fb8d)]
    fn rust_fcd8db640a56fb8d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcd8db640a56fb8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcd8db640a56fb8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCD8DB640A56FB8D,
        GROUP_NAME,
        "count_rust_providers_microsoft_apimanag_fcd8db640a56fb8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcd8db640a56fb8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcd8db640a56fb8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcd8db640a56fb8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcd8db640a56fb8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcd8db640a56fb8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcd8db640a56fb8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcd8db640a56fb8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcd8db640a56fb8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcd8db640a56fb8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcd8db640a56fb8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcd8db640a56fb8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcd8db640a56fb8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcd8db640a56fb8d)]
    fn reference_fcd8db640a56fb8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcd8db640a56fb8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c81a3efa18feedd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C81A3EFA18FEEDD,
        GROUP_NAME,
        "count_dotnet_extendedid_providers_microso_2c81a3efa18feedd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c81a3efa18feedd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c81a3efa18feedd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c81a3efa18feedd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c81a3efa18feedd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c81a3efa18feedd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c81a3efa18feedd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c81a3efa18feedd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c81a3efa18feedd)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c81a3efa18feedd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c81a3efa18feedd)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c81a3efa18feedd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c81a3efa18feedd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c81a3efa18feedd)]
    fn native_2c81a3efa18feedd(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c81a3efa18feedd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c81a3efa18feedd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C81A3EFA18FEEDD,
        GROUP_NAME,
        "count_rust_extendedid_providers_microso_2c81a3efa18feedd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c81a3efa18feedd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c81a3efa18feedd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c81a3efa18feedd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c81a3efa18feedd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c81a3efa18feedd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c81a3efa18feedd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c81a3efa18feedd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c81a3efa18feedd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c81a3efa18feedd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c81a3efa18feedd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c81a3efa18feedd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c81a3efa18feedd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c81a3efa18feedd)]
    fn rust_2c81a3efa18feedd(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c81a3efa18feedd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c81a3efa18feedd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C81A3EFA18FEEDD,
        GROUP_NAME,
        "count_rust_extendedid_providers_microso_2c81a3efa18feedd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c81a3efa18feedd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c81a3efa18feedd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c81a3efa18feedd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c81a3efa18feedd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c81a3efa18feedd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c81a3efa18feedd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c81a3efa18feedd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c81a3efa18feedd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c81a3efa18feedd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c81a3efa18feedd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c81a3efa18feedd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c81a3efa18feedd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c81a3efa18feedd)]
    fn reference_2c81a3efa18feedd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c81a3efa18feedd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6d702c3c98c7b38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6D702C3C98C7B38,
        GROUP_NAME,
        "count_dotnet_name_year_0_9_b6d702c3c98c7b38"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6d702c3c98c7b38)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6d702c3c98c7b38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6d702c3c98c7b38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6d702c3c98c7b38)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6d702c3c98c7b38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6d702c3c98c7b38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6d702c3c98c7b38)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6d702c3c98c7b38)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6d702c3c98c7b38)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6d702c3c98c7b38)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6d702c3c98c7b38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6d702c3c98c7b38)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6d702c3c98c7b38)]
    fn native_b6d702c3c98c7b38(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6d702c3c98c7b38"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6d702c3c98c7b38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6D702C3C98C7B38,
        GROUP_NAME,
        "count_rust_name_year_0_9_b6d702c3c98c7b38"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6d702c3c98c7b38)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6d702c3c98c7b38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6d702c3c98c7b38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6d702c3c98c7b38)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6d702c3c98c7b38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6d702c3c98c7b38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6d702c3c98c7b38)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6d702c3c98c7b38)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6d702c3c98c7b38)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6d702c3c98c7b38)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6d702c3c98c7b38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6d702c3c98c7b38)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6d702c3c98c7b38)]
    fn rust_b6d702c3c98c7b38(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6d702c3c98c7b38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6d702c3c98c7b38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6D702C3C98C7B38,
        GROUP_NAME,
        "count_rust_name_year_0_9_b6d702c3c98c7b38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6d702c3c98c7b38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6d702c3c98c7b38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6d702c3c98c7b38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6d702c3c98c7b38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6d702c3c98c7b38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6d702c3c98c7b38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6d702c3c98c7b38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6d702c3c98c7b38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6d702c3c98c7b38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6d702c3c98c7b38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6d702c3c98c7b38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6d702c3c98c7b38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6d702c3c98c7b38)]
    fn reference_b6d702c3c98c7b38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6d702c3c98c7b38"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8cd3a4b4d0e39dcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8CD3A4B4D0E39DCD,
        GROUP_NAME,
        "count_dotnet_nettypename_cimnamespace_cim_8cd3a4b4d0e39dcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8cd3a4b4d0e39dcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8cd3a4b4d0e39dcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8cd3a4b4d0e39dcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8cd3a4b4d0e39dcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8cd3a4b4d0e39dcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8cd3a4b4d0e39dcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8cd3a4b4d0e39dcd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8cd3a4b4d0e39dcd)]
    #[bench::space_run(args = (8usize), setup = setup_native_8cd3a4b4d0e39dcd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8cd3a4b4d0e39dcd)]
    #[bench::alternating(args = (10usize), setup = setup_native_8cd3a4b4d0e39dcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8cd3a4b4d0e39dcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8cd3a4b4d0e39dcd)]
    fn native_8cd3a4b4d0e39dcd(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8cd3a4b4d0e39dcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8cd3a4b4d0e39dcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8CD3A4B4D0E39DCD,
        GROUP_NAME,
        "count_rust_nettypename_cimnamespace_cim_8cd3a4b4d0e39dcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8cd3a4b4d0e39dcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8cd3a4b4d0e39dcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8cd3a4b4d0e39dcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8cd3a4b4d0e39dcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8cd3a4b4d0e39dcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8cd3a4b4d0e39dcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8cd3a4b4d0e39dcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8cd3a4b4d0e39dcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8cd3a4b4d0e39dcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8cd3a4b4d0e39dcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8cd3a4b4d0e39dcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8cd3a4b4d0e39dcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8cd3a4b4d0e39dcd)]
    fn rust_8cd3a4b4d0e39dcd(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8cd3a4b4d0e39dcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8cd3a4b4d0e39dcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8CD3A4B4D0E39DCD,
        GROUP_NAME,
        "count_rust_nettypename_cimnamespace_cim_8cd3a4b4d0e39dcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8cd3a4b4d0e39dcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8cd3a4b4d0e39dcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8cd3a4b4d0e39dcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8cd3a4b4d0e39dcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8cd3a4b4d0e39dcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8cd3a4b4d0e39dcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8cd3a4b4d0e39dcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8cd3a4b4d0e39dcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8cd3a4b4d0e39dcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8cd3a4b4d0e39dcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8cd3a4b4d0e39dcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8cd3a4b4d0e39dcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8cd3a4b4d0e39dcd)]
    fn reference_8cd3a4b4d0e39dcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8cd3a4b4d0e39dcd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_76f6926f9d2d04d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_76F6926F9D2D04D2,
        GROUP_NAME,
        "count_dotnet_name_instrument_76f6926f9d2d04d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_76f6926f9d2d04d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_76f6926f9d2d04d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_76f6926f9d2d04d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_76f6926f9d2d04d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_76f6926f9d2d04d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_76f6926f9d2d04d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_76f6926f9d2d04d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_76f6926f9d2d04d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_76f6926f9d2d04d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_76f6926f9d2d04d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_76f6926f9d2d04d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_76f6926f9d2d04d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_76f6926f9d2d04d2)]
    fn native_76f6926f9d2d04d2(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_76f6926f9d2d04d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_76f6926f9d2d04d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_76F6926F9D2D04D2,
        GROUP_NAME,
        "count_rust_name_instrument_76f6926f9d2d04d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_76f6926f9d2d04d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_76f6926f9d2d04d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_76f6926f9d2d04d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_76f6926f9d2d04d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_76f6926f9d2d04d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_76f6926f9d2d04d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_76f6926f9d2d04d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_76f6926f9d2d04d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_76f6926f9d2d04d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_76f6926f9d2d04d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_76f6926f9d2d04d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_76f6926f9d2d04d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_76f6926f9d2d04d2)]
    fn rust_76f6926f9d2d04d2(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_76f6926f9d2d04d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76f6926f9d2d04d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76F6926F9D2D04D2,
        GROUP_NAME,
        "count_rust_name_instrument_76f6926f9d2d04d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76f6926f9d2d04d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76f6926f9d2d04d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76f6926f9d2d04d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76f6926f9d2d04d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76f6926f9d2d04d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76f6926f9d2d04d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76f6926f9d2d04d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76f6926f9d2d04d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76f6926f9d2d04d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76f6926f9d2d04d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76f6926f9d2d04d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76f6926f9d2d04d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76f6926f9d2d04d2)]
    fn reference_76f6926f9d2d04d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76f6926f9d2d04d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fff19bdbb9c7726(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FFF19BDBB9C7726,
        GROUP_NAME,
        "count_dotnet_aka_8fff19bdbb9c7726"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8fff19bdbb9c7726)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fff19bdbb9c7726)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fff19bdbb9c7726)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fff19bdbb9c7726)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fff19bdbb9c7726)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fff19bdbb9c7726)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fff19bdbb9c7726)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fff19bdbb9c7726)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fff19bdbb9c7726)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fff19bdbb9c7726)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fff19bdbb9c7726)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fff19bdbb9c7726)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fff19bdbb9c7726)]
    fn native_8fff19bdbb9c7726(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fff19bdbb9c7726"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fff19bdbb9c7726(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8FFF19BDBB9C7726, GROUP_NAME, "count_rust_aka_8fff19bdbb9c7726")]
    #[bench::empty(args = (0usize), setup = setup_rust_8fff19bdbb9c7726)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fff19bdbb9c7726)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fff19bdbb9c7726)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fff19bdbb9c7726)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fff19bdbb9c7726)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fff19bdbb9c7726)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fff19bdbb9c7726)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fff19bdbb9c7726)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fff19bdbb9c7726)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fff19bdbb9c7726)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fff19bdbb9c7726)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fff19bdbb9c7726)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fff19bdbb9c7726)]
    fn rust_8fff19bdbb9c7726(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fff19bdbb9c7726"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fff19bdbb9c7726(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FFF19BDBB9C7726,
        GROUP_NAME,
        "count_rust_aka_8fff19bdbb9c7726"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fff19bdbb9c7726)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fff19bdbb9c7726)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fff19bdbb9c7726)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fff19bdbb9c7726)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fff19bdbb9c7726)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fff19bdbb9c7726)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fff19bdbb9c7726)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fff19bdbb9c7726)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fff19bdbb9c7726)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fff19bdbb9c7726)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fff19bdbb9c7726)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fff19bdbb9c7726)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fff19bdbb9c7726)]
    fn reference_8fff19bdbb9c7726(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fff19bdbb9c7726"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1f535c6682a2c79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C1F535C6682A2C79, GROUP_NAME, "count_rust_s_c1f535c6682a2c79")]
    #[bench::empty(args = (0usize), setup = setup_rust_c1f535c6682a2c79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1f535c6682a2c79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1f535c6682a2c79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1f535c6682a2c79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1f535c6682a2c79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1f535c6682a2c79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1f535c6682a2c79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1f535c6682a2c79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1f535c6682a2c79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1f535c6682a2c79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1f535c6682a2c79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1f535c6682a2c79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1f535c6682a2c79)]
    fn rust_c1f535c6682a2c79(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1f535c6682a2c79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1f535c6682a2c79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1F535C6682A2C79,
        GROUP_NAME,
        "count_rust_s_c1f535c6682a2c79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1f535c6682a2c79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1f535c6682a2c79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1f535c6682a2c79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1f535c6682a2c79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1f535c6682a2c79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1f535c6682a2c79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1f535c6682a2c79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1f535c6682a2c79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1f535c6682a2c79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1f535c6682a2c79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1f535c6682a2c79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1f535c6682a2c79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1f535c6682a2c79)]
    fn reference_c1f535c6682a2c79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1f535c6682a2c79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6d29849cd1e1e3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C6D29849CD1E1E3C, GROUP_NAME, "count_rust_s_s_c6d29849cd1e1e3c")]
    #[bench::empty(args = (0usize), setup = setup_rust_c6d29849cd1e1e3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6d29849cd1e1e3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6d29849cd1e1e3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6d29849cd1e1e3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6d29849cd1e1e3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6d29849cd1e1e3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6d29849cd1e1e3c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6d29849cd1e1e3c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6d29849cd1e1e3c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6d29849cd1e1e3c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6d29849cd1e1e3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6d29849cd1e1e3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6d29849cd1e1e3c)]
    fn rust_c6d29849cd1e1e3c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6d29849cd1e1e3c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6d29849cd1e1e3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6D29849CD1E1E3C,
        GROUP_NAME,
        "count_rust_s_s_c6d29849cd1e1e3c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6d29849cd1e1e3c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6d29849cd1e1e3c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6d29849cd1e1e3c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6d29849cd1e1e3c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6d29849cd1e1e3c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6d29849cd1e1e3c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6d29849cd1e1e3c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6d29849cd1e1e3c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6d29849cd1e1e3c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6d29849cd1e1e3c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6d29849cd1e1e3c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6d29849cd1e1e3c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6d29849cd1e1e3c)]
    fn reference_c6d29849cd1e1e3c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6d29849cd1e1e3c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78c1b416ab6be47d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78C1B416AB6BE47D,
        GROUP_NAME,
        "count_dotnet_field_d_s_value_78c1b416ab6be47d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78c1b416ab6be47d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78c1b416ab6be47d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78c1b416ab6be47d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78c1b416ab6be47d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78c1b416ab6be47d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78c1b416ab6be47d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78c1b416ab6be47d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78c1b416ab6be47d)]
    #[bench::space_run(args = (8usize), setup = setup_native_78c1b416ab6be47d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78c1b416ab6be47d)]
    #[bench::alternating(args = (10usize), setup = setup_native_78c1b416ab6be47d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78c1b416ab6be47d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78c1b416ab6be47d)]
    fn native_78c1b416ab6be47d(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78c1b416ab6be47d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78c1b416ab6be47d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78C1B416AB6BE47D,
        GROUP_NAME,
        "count_rust_field_d_s_value_78c1b416ab6be47d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78c1b416ab6be47d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78c1b416ab6be47d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78c1b416ab6be47d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78c1b416ab6be47d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78c1b416ab6be47d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78c1b416ab6be47d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78c1b416ab6be47d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78c1b416ab6be47d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78c1b416ab6be47d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78c1b416ab6be47d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78c1b416ab6be47d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78c1b416ab6be47d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78c1b416ab6be47d)]
    fn rust_78c1b416ab6be47d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78c1b416ab6be47d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78c1b416ab6be47d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78C1B416AB6BE47D,
        GROUP_NAME,
        "count_rust_field_d_s_value_78c1b416ab6be47d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78c1b416ab6be47d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78c1b416ab6be47d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78c1b416ab6be47d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78c1b416ab6be47d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78c1b416ab6be47d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78c1b416ab6be47d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78c1b416ab6be47d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78c1b416ab6be47d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78c1b416ab6be47d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78c1b416ab6be47d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78c1b416ab6be47d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78c1b416ab6be47d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78c1b416ab6be47d)]
    fn reference_78c1b416ab6be47d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78c1b416ab6be47d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b3d8bf823c5b663(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B3D8BF823C5B663,
        GROUP_NAME,
        "count_rust_src_s_s_content_6b3d8bf823c5b663"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b3d8bf823c5b663)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b3d8bf823c5b663)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b3d8bf823c5b663)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b3d8bf823c5b663)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b3d8bf823c5b663)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b3d8bf823c5b663)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b3d8bf823c5b663)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b3d8bf823c5b663)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b3d8bf823c5b663)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b3d8bf823c5b663)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b3d8bf823c5b663)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b3d8bf823c5b663)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b3d8bf823c5b663)]
    fn rust_6b3d8bf823c5b663(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b3d8bf823c5b663"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b3d8bf823c5b663(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B3D8BF823C5B663,
        GROUP_NAME,
        "count_rust_src_s_s_content_6b3d8bf823c5b663"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b3d8bf823c5b663)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b3d8bf823c5b663)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b3d8bf823c5b663)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b3d8bf823c5b663)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b3d8bf823c5b663)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b3d8bf823c5b663)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b3d8bf823c5b663)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b3d8bf823c5b663)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b3d8bf823c5b663)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b3d8bf823c5b663)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b3d8bf823c5b663)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b3d8bf823c5b663)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b3d8bf823c5b663)]
    fn reference_6b3d8bf823c5b663(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b3d8bf823c5b663"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbcb4d778bf40bd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBCB4D778BF40BD1,
        GROUP_NAME,
        "count_rust_srcset_s_s_content_dbcb4d778bf40bd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbcb4d778bf40bd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbcb4d778bf40bd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbcb4d778bf40bd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbcb4d778bf40bd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbcb4d778bf40bd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbcb4d778bf40bd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbcb4d778bf40bd1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbcb4d778bf40bd1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbcb4d778bf40bd1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbcb4d778bf40bd1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbcb4d778bf40bd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbcb4d778bf40bd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbcb4d778bf40bd1)]
    fn rust_dbcb4d778bf40bd1(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbcb4d778bf40bd1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbcb4d778bf40bd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBCB4D778BF40BD1,
        GROUP_NAME,
        "count_rust_srcset_s_s_content_dbcb4d778bf40bd1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbcb4d778bf40bd1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbcb4d778bf40bd1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbcb4d778bf40bd1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbcb4d778bf40bd1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbcb4d778bf40bd1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbcb4d778bf40bd1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbcb4d778bf40bd1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbcb4d778bf40bd1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbcb4d778bf40bd1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbcb4d778bf40bd1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbcb4d778bf40bd1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbcb4d778bf40bd1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbcb4d778bf40bd1)]
    fn reference_dbcb4d778bf40bd1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbcb4d778bf40bd1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9082e55cb270091a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9082E55CB270091A,
        GROUP_NAME,
        "count_dotnet_pattern_9082e55cb270091a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9082e55cb270091a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9082e55cb270091a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9082e55cb270091a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9082e55cb270091a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9082e55cb270091a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9082e55cb270091a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9082e55cb270091a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9082e55cb270091a)]
    #[bench::space_run(args = (8usize), setup = setup_native_9082e55cb270091a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9082e55cb270091a)]
    #[bench::alternating(args = (10usize), setup = setup_native_9082e55cb270091a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9082e55cb270091a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9082e55cb270091a)]
    fn native_9082e55cb270091a(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9082e55cb270091a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9082e55cb270091a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9082E55CB270091A,
        GROUP_NAME,
        "count_rust_pattern_9082e55cb270091a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9082e55cb270091a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9082e55cb270091a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9082e55cb270091a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9082e55cb270091a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9082e55cb270091a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9082e55cb270091a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9082e55cb270091a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9082e55cb270091a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9082e55cb270091a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9082e55cb270091a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9082e55cb270091a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9082e55cb270091a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9082e55cb270091a)]
    fn rust_9082e55cb270091a(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9082e55cb270091a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9082e55cb270091a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9082E55CB270091A,
        GROUP_NAME,
        "count_rust_pattern_9082e55cb270091a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9082e55cb270091a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9082e55cb270091a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9082e55cb270091a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9082e55cb270091a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9082e55cb270091a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9082e55cb270091a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9082e55cb270091a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9082e55cb270091a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9082e55cb270091a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9082e55cb270091a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9082e55cb270091a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9082e55cb270091a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9082e55cb270091a)]
    fn reference_9082e55cb270091a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9082e55cb270091a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e47ac0b551a5ff1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E47AC0B551A5FF1,
        GROUP_NAME,
        "count_rust_s_s_d_e_3e47ac0b551a5ff1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e47ac0b551a5ff1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e47ac0b551a5ff1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e47ac0b551a5ff1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e47ac0b551a5ff1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e47ac0b551a5ff1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e47ac0b551a5ff1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e47ac0b551a5ff1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e47ac0b551a5ff1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e47ac0b551a5ff1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e47ac0b551a5ff1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e47ac0b551a5ff1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e47ac0b551a5ff1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e47ac0b551a5ff1)]
    fn rust_3e47ac0b551a5ff1(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e47ac0b551a5ff1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e47ac0b551a5ff1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E47AC0B551A5FF1,
        GROUP_NAME,
        "count_rust_s_s_d_e_3e47ac0b551a5ff1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e47ac0b551a5ff1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e47ac0b551a5ff1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e47ac0b551a5ff1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e47ac0b551a5ff1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e47ac0b551a5ff1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e47ac0b551a5ff1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e47ac0b551a5ff1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e47ac0b551a5ff1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e47ac0b551a5ff1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e47ac0b551a5ff1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e47ac0b551a5ff1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e47ac0b551a5ff1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e47ac0b551a5ff1)]
    fn reference_3e47ac0b551a5ff1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e47ac0b551a5ff1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6efd9e7d2c702df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C6EFD9E7D2C702DF, GROUP_NAME, "count_rust_s_c6efd9e7d2c702df")]
    #[bench::empty(args = (0usize), setup = setup_rust_c6efd9e7d2c702df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6efd9e7d2c702df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6efd9e7d2c702df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6efd9e7d2c702df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6efd9e7d2c702df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6efd9e7d2c702df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6efd9e7d2c702df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6efd9e7d2c702df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6efd9e7d2c702df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6efd9e7d2c702df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6efd9e7d2c702df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6efd9e7d2c702df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6efd9e7d2c702df)]
    fn rust_c6efd9e7d2c702df(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6efd9e7d2c702df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6efd9e7d2c702df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6EFD9E7D2C702DF,
        GROUP_NAME,
        "count_rust_s_c6efd9e7d2c702df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6efd9e7d2c702df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6efd9e7d2c702df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6efd9e7d2c702df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6efd9e7d2c702df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6efd9e7d2c702df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6efd9e7d2c702df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6efd9e7d2c702df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6efd9e7d2c702df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6efd9e7d2c702df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6efd9e7d2c702df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6efd9e7d2c702df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6efd9e7d2c702df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6efd9e7d2c702df)]
    fn reference_c6efd9e7d2c702df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6efd9e7d2c702df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4f2f203dda143e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4F2F203DDA143E3,
        GROUP_NAME,
        "count_dotnet_d_d_f4f2f203dda143e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4f2f203dda143e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4f2f203dda143e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4f2f203dda143e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4f2f203dda143e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4f2f203dda143e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4f2f203dda143e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4f2f203dda143e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4f2f203dda143e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4f2f203dda143e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4f2f203dda143e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4f2f203dda143e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4f2f203dda143e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4f2f203dda143e3)]
    fn native_f4f2f203dda143e3(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4f2f203dda143e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4f2f203dda143e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F4F2F203DDA143E3, GROUP_NAME, "count_rust_d_d_f4f2f203dda143e3")]
    #[bench::empty(args = (0usize), setup = setup_rust_f4f2f203dda143e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4f2f203dda143e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4f2f203dda143e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4f2f203dda143e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4f2f203dda143e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4f2f203dda143e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4f2f203dda143e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4f2f203dda143e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4f2f203dda143e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4f2f203dda143e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4f2f203dda143e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4f2f203dda143e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4f2f203dda143e3)]
    fn rust_f4f2f203dda143e3(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4f2f203dda143e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4f2f203dda143e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4F2F203DDA143E3,
        GROUP_NAME,
        "count_rust_d_d_f4f2f203dda143e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4f2f203dda143e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4f2f203dda143e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4f2f203dda143e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4f2f203dda143e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4f2f203dda143e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4f2f203dda143e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4f2f203dda143e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4f2f203dda143e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4f2f203dda143e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4f2f203dda143e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4f2f203dda143e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4f2f203dda143e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4f2f203dda143e3)]
    fn reference_f4f2f203dda143e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4f2f203dda143e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_497f7e4418b26022(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_497F7E4418B26022, GROUP_NAME, "count_rust_d_d_497f7e4418b26022")]
    #[bench::empty(args = (0usize), setup = setup_rust_497f7e4418b26022)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_497f7e4418b26022)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_497f7e4418b26022)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_497f7e4418b26022)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_497f7e4418b26022)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_497f7e4418b26022)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_497f7e4418b26022)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_497f7e4418b26022)]
    #[bench::space_run(args = (8usize), setup = setup_rust_497f7e4418b26022)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_497f7e4418b26022)]
    #[bench::alternating(args = (10usize), setup = setup_rust_497f7e4418b26022)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_497f7e4418b26022)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_497f7e4418b26022)]
    fn rust_497f7e4418b26022(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_497f7e4418b26022"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_497f7e4418b26022(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_497F7E4418B26022,
        GROUP_NAME,
        "count_rust_d_d_497f7e4418b26022"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_497f7e4418b26022)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_497f7e4418b26022)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_497f7e4418b26022)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_497f7e4418b26022)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_497f7e4418b26022)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_497f7e4418b26022)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_497f7e4418b26022)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_497f7e4418b26022)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_497f7e4418b26022)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_497f7e4418b26022)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_497f7e4418b26022)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_497f7e4418b26022)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_497f7e4418b26022)]
    fn reference_497f7e4418b26022(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_497f7e4418b26022"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c4e7720a58a65526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C4E7720A58A65526,
        GROUP_NAME,
        "count_dotnet_pattern_c4e7720a58a65526"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c4e7720a58a65526)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c4e7720a58a65526)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c4e7720a58a65526)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c4e7720a58a65526)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c4e7720a58a65526)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c4e7720a58a65526)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c4e7720a58a65526)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c4e7720a58a65526)]
    #[bench::space_run(args = (8usize), setup = setup_native_c4e7720a58a65526)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c4e7720a58a65526)]
    #[bench::alternating(args = (10usize), setup = setup_native_c4e7720a58a65526)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c4e7720a58a65526)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c4e7720a58a65526)]
    fn native_c4e7720a58a65526(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c4e7720a58a65526"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4e7720a58a65526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4E7720A58A65526,
        GROUP_NAME,
        "count_rust_pattern_c4e7720a58a65526"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4e7720a58a65526)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4e7720a58a65526)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4e7720a58a65526)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4e7720a58a65526)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4e7720a58a65526)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4e7720a58a65526)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4e7720a58a65526)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4e7720a58a65526)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4e7720a58a65526)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4e7720a58a65526)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4e7720a58a65526)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4e7720a58a65526)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4e7720a58a65526)]
    fn rust_c4e7720a58a65526(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4e7720a58a65526"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4e7720a58a65526(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4E7720A58A65526,
        GROUP_NAME,
        "count_rust_pattern_c4e7720a58a65526"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4e7720a58a65526)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4e7720a58a65526)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4e7720a58a65526)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4e7720a58a65526)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4e7720a58a65526)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4e7720a58a65526)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4e7720a58a65526)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4e7720a58a65526)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4e7720a58a65526)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4e7720a58a65526)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4e7720a58a65526)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4e7720a58a65526)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4e7720a58a65526)]
    fn reference_c4e7720a58a65526(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4e7720a58a65526"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fd83bea9862a807a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FD83BEA9862A807A,
        GROUP_NAME,
        "count_dotnet_pattern_fd83bea9862a807a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fd83bea9862a807a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fd83bea9862a807a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fd83bea9862a807a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fd83bea9862a807a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fd83bea9862a807a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fd83bea9862a807a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fd83bea9862a807a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fd83bea9862a807a)]
    #[bench::space_run(args = (8usize), setup = setup_native_fd83bea9862a807a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fd83bea9862a807a)]
    #[bench::alternating(args = (10usize), setup = setup_native_fd83bea9862a807a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fd83bea9862a807a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fd83bea9862a807a)]
    fn native_fd83bea9862a807a(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fd83bea9862a807a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd83bea9862a807a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD83BEA9862A807A,
        GROUP_NAME,
        "count_rust_pattern_fd83bea9862a807a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd83bea9862a807a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd83bea9862a807a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd83bea9862a807a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd83bea9862a807a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd83bea9862a807a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd83bea9862a807a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd83bea9862a807a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd83bea9862a807a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd83bea9862a807a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd83bea9862a807a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd83bea9862a807a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd83bea9862a807a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd83bea9862a807a)]
    fn rust_fd83bea9862a807a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd83bea9862a807a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd83bea9862a807a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD83BEA9862A807A,
        GROUP_NAME,
        "count_rust_pattern_fd83bea9862a807a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd83bea9862a807a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd83bea9862a807a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd83bea9862a807a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd83bea9862a807a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd83bea9862a807a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd83bea9862a807a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd83bea9862a807a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd83bea9862a807a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd83bea9862a807a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd83bea9862a807a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd83bea9862a807a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd83bea9862a807a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd83bea9862a807a)]
    fn reference_fd83bea9862a807a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd83bea9862a807a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b9a5fb0f9d93dc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B9A5FB0F9D93DC7,
        GROUP_NAME,
        "count_rust_pattern_0b9a5fb0f9d93dc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b9a5fb0f9d93dc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b9a5fb0f9d93dc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b9a5fb0f9d93dc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b9a5fb0f9d93dc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b9a5fb0f9d93dc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b9a5fb0f9d93dc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b9a5fb0f9d93dc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b9a5fb0f9d93dc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b9a5fb0f9d93dc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b9a5fb0f9d93dc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b9a5fb0f9d93dc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b9a5fb0f9d93dc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b9a5fb0f9d93dc7)]
    fn rust_0b9a5fb0f9d93dc7(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b9a5fb0f9d93dc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b9a5fb0f9d93dc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B9A5FB0F9D93DC7,
        GROUP_NAME,
        "count_rust_pattern_0b9a5fb0f9d93dc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b9a5fb0f9d93dc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b9a5fb0f9d93dc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b9a5fb0f9d93dc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b9a5fb0f9d93dc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b9a5fb0f9d93dc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b9a5fb0f9d93dc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b9a5fb0f9d93dc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b9a5fb0f9d93dc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b9a5fb0f9d93dc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b9a5fb0f9d93dc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b9a5fb0f9d93dc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b9a5fb0f9d93dc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b9a5fb0f9d93dc7)]
    fn reference_0b9a5fb0f9d93dc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b9a5fb0f9d93dc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fc864da615f0796(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FC864DA615F0796,
        GROUP_NAME,
        "count_rust_d_3_4_p_4fc864da615f0796"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fc864da615f0796)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fc864da615f0796)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fc864da615f0796)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fc864da615f0796)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fc864da615f0796)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fc864da615f0796)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fc864da615f0796)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fc864da615f0796)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fc864da615f0796)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fc864da615f0796)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fc864da615f0796)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fc864da615f0796)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fc864da615f0796)]
    fn rust_4fc864da615f0796(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fc864da615f0796"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fc864da615f0796(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FC864DA615F0796,
        GROUP_NAME,
        "count_rust_d_3_4_p_4fc864da615f0796"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fc864da615f0796)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fc864da615f0796)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fc864da615f0796)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fc864da615f0796)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fc864da615f0796)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fc864da615f0796)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fc864da615f0796)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fc864da615f0796)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fc864da615f0796)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fc864da615f0796)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fc864da615f0796)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fc864da615f0796)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fc864da615f0796)]
    fn reference_4fc864da615f0796(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fc864da615f0796"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a5b0fb4519d78ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A5B0FB4519D78EC,
        GROUP_NAME,
        "count_rust_p_ll_p_lu_1a5b0fb4519d78ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a5b0fb4519d78ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a5b0fb4519d78ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a5b0fb4519d78ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a5b0fb4519d78ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a5b0fb4519d78ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a5b0fb4519d78ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a5b0fb4519d78ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a5b0fb4519d78ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a5b0fb4519d78ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a5b0fb4519d78ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a5b0fb4519d78ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a5b0fb4519d78ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a5b0fb4519d78ec)]
    fn rust_1a5b0fb4519d78ec(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a5b0fb4519d78ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a5b0fb4519d78ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A5B0FB4519D78EC,
        GROUP_NAME,
        "count_rust_p_ll_p_lu_1a5b0fb4519d78ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a5b0fb4519d78ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a5b0fb4519d78ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a5b0fb4519d78ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a5b0fb4519d78ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a5b0fb4519d78ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a5b0fb4519d78ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a5b0fb4519d78ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a5b0fb4519d78ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a5b0fb4519d78ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a5b0fb4519d78ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a5b0fb4519d78ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a5b0fb4519d78ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a5b0fb4519d78ec)]
    fn reference_1a5b0fb4519d78ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a5b0fb4519d78ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a72de91e5337823(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A72DE91E5337823,
        GROUP_NAME,
        "count_rust_d_2_d_2_3a72de91e5337823"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a72de91e5337823)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a72de91e5337823)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a72de91e5337823)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a72de91e5337823)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a72de91e5337823)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a72de91e5337823)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a72de91e5337823)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a72de91e5337823)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a72de91e5337823)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a72de91e5337823)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a72de91e5337823)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a72de91e5337823)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a72de91e5337823)]
    fn rust_3a72de91e5337823(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a72de91e5337823"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a72de91e5337823(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A72DE91E5337823,
        GROUP_NAME,
        "count_rust_d_2_d_2_3a72de91e5337823"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a72de91e5337823)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a72de91e5337823)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a72de91e5337823)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a72de91e5337823)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a72de91e5337823)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a72de91e5337823)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a72de91e5337823)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a72de91e5337823)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a72de91e5337823)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a72de91e5337823)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a72de91e5337823)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a72de91e5337823)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a72de91e5337823)]
    fn reference_3a72de91e5337823(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a72de91e5337823"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_550ff8f631f15ac1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_550FF8F631F15AC1,
        GROUP_NAME,
        "count_rust_d_4_d_2_550ff8f631f15ac1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_550ff8f631f15ac1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_550ff8f631f15ac1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_550ff8f631f15ac1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_550ff8f631f15ac1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_550ff8f631f15ac1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_550ff8f631f15ac1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_550ff8f631f15ac1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_550ff8f631f15ac1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_550ff8f631f15ac1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_550ff8f631f15ac1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_550ff8f631f15ac1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_550ff8f631f15ac1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_550ff8f631f15ac1)]
    fn rust_550ff8f631f15ac1(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_550ff8f631f15ac1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_550ff8f631f15ac1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_550FF8F631F15AC1,
        GROUP_NAME,
        "count_rust_d_4_d_2_550ff8f631f15ac1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_550ff8f631f15ac1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_550ff8f631f15ac1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_550ff8f631f15ac1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_550ff8f631f15ac1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_550ff8f631f15ac1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_550ff8f631f15ac1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_550ff8f631f15ac1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_550ff8f631f15ac1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_550ff8f631f15ac1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_550ff8f631f15ac1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_550ff8f631f15ac1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_550ff8f631f15ac1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_550ff8f631f15ac1)]
    fn reference_550ff8f631f15ac1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_550ff8f631f15ac1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f3bac3443f3262a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F3BAC3443F3262A,
        GROUP_NAME,
        "count_dotnet_s_d_s_d_2f3bac3443f3262a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f3bac3443f3262a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f3bac3443f3262a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f3bac3443f3262a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f3bac3443f3262a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f3bac3443f3262a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f3bac3443f3262a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f3bac3443f3262a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f3bac3443f3262a)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f3bac3443f3262a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f3bac3443f3262a)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f3bac3443f3262a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f3bac3443f3262a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f3bac3443f3262a)]
    fn native_2f3bac3443f3262a(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f3bac3443f3262a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f3bac3443f3262a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F3BAC3443F3262A,
        GROUP_NAME,
        "count_rust_s_d_s_d_2f3bac3443f3262a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f3bac3443f3262a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f3bac3443f3262a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f3bac3443f3262a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f3bac3443f3262a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f3bac3443f3262a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f3bac3443f3262a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f3bac3443f3262a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f3bac3443f3262a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f3bac3443f3262a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f3bac3443f3262a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f3bac3443f3262a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f3bac3443f3262a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f3bac3443f3262a)]
    fn rust_2f3bac3443f3262a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f3bac3443f3262a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f3bac3443f3262a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F3BAC3443F3262A,
        GROUP_NAME,
        "count_rust_s_d_s_d_2f3bac3443f3262a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f3bac3443f3262a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f3bac3443f3262a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f3bac3443f3262a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f3bac3443f3262a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f3bac3443f3262a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f3bac3443f3262a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f3bac3443f3262a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f3bac3443f3262a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f3bac3443f3262a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f3bac3443f3262a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f3bac3443f3262a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f3bac3443f3262a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f3bac3443f3262a)]
    fn reference_2f3bac3443f3262a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f3bac3443f3262a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_653c4d4355b7d3df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_653C4D4355B7D3DF, GROUP_NAME, "count_dotnet_s_653c4d4355b7d3df")]
    #[bench::empty(args = (0usize), setup = setup_native_653c4d4355b7d3df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_653c4d4355b7d3df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_653c4d4355b7d3df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_653c4d4355b7d3df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_653c4d4355b7d3df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_653c4d4355b7d3df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_653c4d4355b7d3df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_653c4d4355b7d3df)]
    #[bench::space_run(args = (8usize), setup = setup_native_653c4d4355b7d3df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_653c4d4355b7d3df)]
    #[bench::alternating(args = (10usize), setup = setup_native_653c4d4355b7d3df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_653c4d4355b7d3df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_653c4d4355b7d3df)]
    fn native_653c4d4355b7d3df(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_653c4d4355b7d3df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_653c4d4355b7d3df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_653C4D4355B7D3DF, GROUP_NAME, "count_rust_s_653c4d4355b7d3df")]
    #[bench::empty(args = (0usize), setup = setup_rust_653c4d4355b7d3df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_653c4d4355b7d3df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_653c4d4355b7d3df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_653c4d4355b7d3df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_653c4d4355b7d3df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_653c4d4355b7d3df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_653c4d4355b7d3df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_653c4d4355b7d3df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_653c4d4355b7d3df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_653c4d4355b7d3df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_653c4d4355b7d3df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_653c4d4355b7d3df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_653c4d4355b7d3df)]
    fn rust_653c4d4355b7d3df(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_653c4d4355b7d3df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_653c4d4355b7d3df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_653C4D4355B7D3DF,
        GROUP_NAME,
        "count_rust_s_653c4d4355b7d3df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_653c4d4355b7d3df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_653c4d4355b7d3df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_653c4d4355b7d3df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_653c4d4355b7d3df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_653c4d4355b7d3df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_653c4d4355b7d3df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_653c4d4355b7d3df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_653c4d4355b7d3df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_653c4d4355b7d3df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_653c4d4355b7d3df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_653c4d4355b7d3df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_653c4d4355b7d3df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_653c4d4355b7d3df)]
    fn reference_653c4d4355b7d3df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_653c4d4355b7d3df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b4be8385865d5d73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B4BE8385865D5D73,
        GROUP_NAME,
        "count_dotnet_s_name_value_b4be8385865d5d73"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b4be8385865d5d73)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b4be8385865d5d73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b4be8385865d5d73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b4be8385865d5d73)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b4be8385865d5d73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b4be8385865d5d73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b4be8385865d5d73)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b4be8385865d5d73)]
    #[bench::space_run(args = (8usize), setup = setup_native_b4be8385865d5d73)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b4be8385865d5d73)]
    #[bench::alternating(args = (10usize), setup = setup_native_b4be8385865d5d73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b4be8385865d5d73)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b4be8385865d5d73)]
    fn native_b4be8385865d5d73(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b4be8385865d5d73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4be8385865d5d73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4BE8385865D5D73,
        GROUP_NAME,
        "count_rust_s_name_value_b4be8385865d5d73"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4be8385865d5d73)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4be8385865d5d73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4be8385865d5d73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4be8385865d5d73)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4be8385865d5d73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4be8385865d5d73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4be8385865d5d73)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4be8385865d5d73)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4be8385865d5d73)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4be8385865d5d73)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4be8385865d5d73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4be8385865d5d73)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4be8385865d5d73)]
    fn rust_b4be8385865d5d73(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4be8385865d5d73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4be8385865d5d73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4BE8385865D5D73,
        GROUP_NAME,
        "count_rust_s_name_value_b4be8385865d5d73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4be8385865d5d73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4be8385865d5d73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4be8385865d5d73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4be8385865d5d73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4be8385865d5d73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4be8385865d5d73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4be8385865d5d73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4be8385865d5d73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4be8385865d5d73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4be8385865d5d73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4be8385865d5d73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4be8385865d5d73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4be8385865d5d73)]
    fn reference_b4be8385865d5d73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4be8385865d5d73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc8fe0c088d3666a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FC8FE0C088D3666A, GROUP_NAME, "count_rust_s_fc8fe0c088d3666a")]
    #[bench::empty(args = (0usize), setup = setup_rust_fc8fe0c088d3666a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc8fe0c088d3666a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc8fe0c088d3666a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc8fe0c088d3666a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc8fe0c088d3666a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc8fe0c088d3666a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc8fe0c088d3666a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc8fe0c088d3666a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc8fe0c088d3666a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc8fe0c088d3666a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc8fe0c088d3666a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc8fe0c088d3666a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc8fe0c088d3666a)]
    fn rust_fc8fe0c088d3666a(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc8fe0c088d3666a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc8fe0c088d3666a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC8FE0C088D3666A,
        GROUP_NAME,
        "count_rust_s_fc8fe0c088d3666a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc8fe0c088d3666a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc8fe0c088d3666a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc8fe0c088d3666a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc8fe0c088d3666a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc8fe0c088d3666a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc8fe0c088d3666a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc8fe0c088d3666a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc8fe0c088d3666a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc8fe0c088d3666a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc8fe0c088d3666a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc8fe0c088d3666a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc8fe0c088d3666a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc8fe0c088d3666a)]
    fn reference_fc8fe0c088d3666a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc8fe0c088d3666a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7972a67b0a86de1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7972A67B0A86DE1F, GROUP_NAME, "count_rust_s_7972a67b0a86de1f")]
    #[bench::empty(args = (0usize), setup = setup_rust_7972a67b0a86de1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7972a67b0a86de1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7972a67b0a86de1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7972a67b0a86de1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7972a67b0a86de1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7972a67b0a86de1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7972a67b0a86de1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7972a67b0a86de1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7972a67b0a86de1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7972a67b0a86de1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7972a67b0a86de1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7972a67b0a86de1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7972a67b0a86de1f)]
    fn rust_7972a67b0a86de1f(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7972a67b0a86de1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7972a67b0a86de1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7972A67B0A86DE1F,
        GROUP_NAME,
        "count_rust_s_7972a67b0a86de1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7972a67b0a86de1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7972a67b0a86de1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7972a67b0a86de1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7972a67b0a86de1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7972a67b0a86de1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7972a67b0a86de1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7972a67b0a86de1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7972a67b0a86de1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7972a67b0a86de1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7972a67b0a86de1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7972a67b0a86de1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7972a67b0a86de1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7972a67b0a86de1f)]
    fn reference_7972a67b0a86de1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7972a67b0a86de1f"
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
                criterion::BenchmarkId::new(NATIVE_E36CA34755376885.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e36ca34755376885(regime);
                    bencher.iter(|| native_e36ca34755376885(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E36CA34755376885.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e36ca34755376885(regime);
                    bencher.iter(|| rust_e36ca34755376885(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E36CA34755376885.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e36ca34755376885(regime);
                    bencher.iter(|| reference_e36ca34755376885(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2390E67BEA983611.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2390e67bea983611(regime);
                    bencher.iter(|| native_2390e67bea983611(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2390E67BEA983611.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2390e67bea983611(regime);
                    bencher.iter(|| rust_2390e67bea983611(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2390E67BEA983611.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2390e67bea983611(regime);
                    bencher.iter(|| reference_2390e67bea983611(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_308D4BC812443E6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_308d4bc812443e6b(regime);
                    bencher.iter(|| native_308d4bc812443e6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_308D4BC812443E6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_308d4bc812443e6b(regime);
                    bencher.iter(|| rust_308d4bc812443e6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_308D4BC812443E6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_308d4bc812443e6b(regime);
                    bencher.iter(|| reference_308d4bc812443e6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C2AE866C8B1212B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c2ae866c8b1212b9(regime);
                    bencher.iter(|| native_c2ae866c8b1212b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2AE866C8B1212B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2ae866c8b1212b9(regime);
                    bencher.iter(|| rust_c2ae866c8b1212b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2AE866C8B1212B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2ae866c8b1212b9(regime);
                    bencher.iter(|| reference_c2ae866c8b1212b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FCD8DB640A56FB8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fcd8db640a56fb8d(regime);
                    bencher.iter(|| native_fcd8db640a56fb8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCD8DB640A56FB8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcd8db640a56fb8d(regime);
                    bencher.iter(|| rust_fcd8db640a56fb8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCD8DB640A56FB8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcd8db640a56fb8d(regime);
                    bencher.iter(|| reference_fcd8db640a56fb8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C81A3EFA18FEEDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c81a3efa18feedd(regime);
                    bencher.iter(|| native_2c81a3efa18feedd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C81A3EFA18FEEDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c81a3efa18feedd(regime);
                    bencher.iter(|| rust_2c81a3efa18feedd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C81A3EFA18FEEDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c81a3efa18feedd(regime);
                    bencher.iter(|| reference_2c81a3efa18feedd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6D702C3C98C7B38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6d702c3c98c7b38(regime);
                    bencher.iter(|| native_b6d702c3c98c7b38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6D702C3C98C7B38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6d702c3c98c7b38(regime);
                    bencher.iter(|| rust_b6d702c3c98c7b38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6D702C3C98C7B38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6d702c3c98c7b38(regime);
                    bencher.iter(|| reference_b6d702c3c98c7b38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8CD3A4B4D0E39DCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8cd3a4b4d0e39dcd(regime);
                    bencher.iter(|| native_8cd3a4b4d0e39dcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8CD3A4B4D0E39DCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8cd3a4b4d0e39dcd(regime);
                    bencher.iter(|| rust_8cd3a4b4d0e39dcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8CD3A4B4D0E39DCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8cd3a4b4d0e39dcd(regime);
                    bencher.iter(|| reference_8cd3a4b4d0e39dcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_76F6926F9D2D04D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_76f6926f9d2d04d2(regime);
                    bencher.iter(|| native_76f6926f9d2d04d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_76F6926F9D2D04D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_76f6926f9d2d04d2(regime);
                    bencher.iter(|| rust_76f6926f9d2d04d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76F6926F9D2D04D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76f6926f9d2d04d2(regime);
                    bencher.iter(|| reference_76f6926f9d2d04d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FFF19BDBB9C7726.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fff19bdbb9c7726(regime);
                    bencher.iter(|| native_8fff19bdbb9c7726(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FFF19BDBB9C7726.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fff19bdbb9c7726(regime);
                    bencher.iter(|| rust_8fff19bdbb9c7726(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FFF19BDBB9C7726.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fff19bdbb9c7726(regime);
                    bencher.iter(|| reference_8fff19bdbb9c7726(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1F535C6682A2C79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1f535c6682a2c79(regime);
                    bencher.iter(|| rust_c1f535c6682a2c79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1F535C6682A2C79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1f535c6682a2c79(regime);
                    bencher.iter(|| reference_c1f535c6682a2c79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6D29849CD1E1E3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6d29849cd1e1e3c(regime);
                    bencher.iter(|| rust_c6d29849cd1e1e3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6D29849CD1E1E3C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6d29849cd1e1e3c(regime);
                    bencher.iter(|| reference_c6d29849cd1e1e3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78C1B416AB6BE47D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78c1b416ab6be47d(regime);
                    bencher.iter(|| native_78c1b416ab6be47d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78C1B416AB6BE47D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78c1b416ab6be47d(regime);
                    bencher.iter(|| rust_78c1b416ab6be47d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78C1B416AB6BE47D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78c1b416ab6be47d(regime);
                    bencher.iter(|| reference_78c1b416ab6be47d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B3D8BF823C5B663.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b3d8bf823c5b663(regime);
                    bencher.iter(|| rust_6b3d8bf823c5b663(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B3D8BF823C5B663.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b3d8bf823c5b663(regime);
                    bencher.iter(|| reference_6b3d8bf823c5b663(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBCB4D778BF40BD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbcb4d778bf40bd1(regime);
                    bencher.iter(|| rust_dbcb4d778bf40bd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBCB4D778BF40BD1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbcb4d778bf40bd1(regime);
                    bencher.iter(|| reference_dbcb4d778bf40bd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9082E55CB270091A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9082e55cb270091a(regime);
                    bencher.iter(|| native_9082e55cb270091a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9082E55CB270091A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9082e55cb270091a(regime);
                    bencher.iter(|| rust_9082e55cb270091a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9082E55CB270091A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9082e55cb270091a(regime);
                    bencher.iter(|| reference_9082e55cb270091a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E47AC0B551A5FF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e47ac0b551a5ff1(regime);
                    bencher.iter(|| rust_3e47ac0b551a5ff1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E47AC0B551A5FF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e47ac0b551a5ff1(regime);
                    bencher.iter(|| reference_3e47ac0b551a5ff1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6EFD9E7D2C702DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6efd9e7d2c702df(regime);
                    bencher.iter(|| rust_c6efd9e7d2c702df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6EFD9E7D2C702DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6efd9e7d2c702df(regime);
                    bencher.iter(|| reference_c6efd9e7d2c702df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4F2F203DDA143E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4f2f203dda143e3(regime);
                    bencher.iter(|| native_f4f2f203dda143e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4F2F203DDA143E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4f2f203dda143e3(regime);
                    bencher.iter(|| rust_f4f2f203dda143e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4F2F203DDA143E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4f2f203dda143e3(regime);
                    bencher.iter(|| reference_f4f2f203dda143e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_497F7E4418B26022.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_497f7e4418b26022(regime);
                    bencher.iter(|| rust_497f7e4418b26022(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_497F7E4418B26022.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_497f7e4418b26022(regime);
                    bencher.iter(|| reference_497f7e4418b26022(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C4E7720A58A65526.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c4e7720a58a65526(regime);
                    bencher.iter(|| native_c4e7720a58a65526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4E7720A58A65526.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4e7720a58a65526(regime);
                    bencher.iter(|| rust_c4e7720a58a65526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4E7720A58A65526.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4e7720a58a65526(regime);
                    bencher.iter(|| reference_c4e7720a58a65526(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FD83BEA9862A807A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fd83bea9862a807a(regime);
                    bencher.iter(|| native_fd83bea9862a807a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD83BEA9862A807A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd83bea9862a807a(regime);
                    bencher.iter(|| rust_fd83bea9862a807a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD83BEA9862A807A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd83bea9862a807a(regime);
                    bencher.iter(|| reference_fd83bea9862a807a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B9A5FB0F9D93DC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b9a5fb0f9d93dc7(regime);
                    bencher.iter(|| rust_0b9a5fb0f9d93dc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B9A5FB0F9D93DC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b9a5fb0f9d93dc7(regime);
                    bencher.iter(|| reference_0b9a5fb0f9d93dc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FC864DA615F0796.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fc864da615f0796(regime);
                    bencher.iter(|| rust_4fc864da615f0796(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FC864DA615F0796.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fc864da615f0796(regime);
                    bencher.iter(|| reference_4fc864da615f0796(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A5B0FB4519D78EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a5b0fb4519d78ec(regime);
                    bencher.iter(|| rust_1a5b0fb4519d78ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A5B0FB4519D78EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a5b0fb4519d78ec(regime);
                    bencher.iter(|| reference_1a5b0fb4519d78ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A72DE91E5337823.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a72de91e5337823(regime);
                    bencher.iter(|| rust_3a72de91e5337823(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A72DE91E5337823.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a72de91e5337823(regime);
                    bencher.iter(|| reference_3a72de91e5337823(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_550FF8F631F15AC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_550ff8f631f15ac1(regime);
                    bencher.iter(|| rust_550ff8f631f15ac1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_550FF8F631F15AC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_550ff8f631f15ac1(regime);
                    bencher.iter(|| reference_550ff8f631f15ac1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F3BAC3443F3262A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f3bac3443f3262a(regime);
                    bencher.iter(|| native_2f3bac3443f3262a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F3BAC3443F3262A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f3bac3443f3262a(regime);
                    bencher.iter(|| rust_2f3bac3443f3262a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F3BAC3443F3262A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f3bac3443f3262a(regime);
                    bencher.iter(|| reference_2f3bac3443f3262a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_653C4D4355B7D3DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_653c4d4355b7d3df(regime);
                    bencher.iter(|| native_653c4d4355b7d3df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_653C4D4355B7D3DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_653c4d4355b7d3df(regime);
                    bencher.iter(|| rust_653c4d4355b7d3df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_653C4D4355B7D3DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_653c4d4355b7d3df(regime);
                    bencher.iter(|| reference_653c4d4355b7d3df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B4BE8385865D5D73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b4be8385865d5d73(regime);
                    bencher.iter(|| native_b4be8385865d5d73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4BE8385865D5D73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4be8385865d5d73(regime);
                    bencher.iter(|| rust_b4be8385865d5d73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4BE8385865D5D73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4be8385865d5d73(regime);
                    bencher.iter(|| reference_b4be8385865d5d73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC8FE0C088D3666A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc8fe0c088d3666a(regime);
                    bencher.iter(|| rust_fc8fe0c088d3666a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC8FE0C088D3666A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc8fe0c088d3666a(regime);
                    bencher.iter(|| reference_fc8fe0c088d3666a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7972A67B0A86DE1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7972a67b0a86de1f(regime);
                    bencher.iter(|| rust_7972a67b0a86de1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7972A67B0A86DE1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7972a67b0a86de1f(regime);
                    bencher.iter(|| reference_7972a67b0a86de1f(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E36CA34755376885 , RUST_E36CA34755376885 , REFERENCE_E36CA34755376885 , NATIVE_2390E67BEA983611 , RUST_2390E67BEA983611 , REFERENCE_2390E67BEA983611 , NATIVE_308D4BC812443E6B , RUST_308D4BC812443E6B , REFERENCE_308D4BC812443E6B , NATIVE_C2AE866C8B1212B9 , RUST_C2AE866C8B1212B9 , REFERENCE_C2AE866C8B1212B9 , NATIVE_FCD8DB640A56FB8D , RUST_FCD8DB640A56FB8D , REFERENCE_FCD8DB640A56FB8D , NATIVE_2C81A3EFA18FEEDD , RUST_2C81A3EFA18FEEDD , REFERENCE_2C81A3EFA18FEEDD , NATIVE_B6D702C3C98C7B38 , RUST_B6D702C3C98C7B38 , REFERENCE_B6D702C3C98C7B38 , NATIVE_8CD3A4B4D0E39DCD , RUST_8CD3A4B4D0E39DCD , REFERENCE_8CD3A4B4D0E39DCD , NATIVE_76F6926F9D2D04D2 , RUST_76F6926F9D2D04D2 , REFERENCE_76F6926F9D2D04D2 , NATIVE_8FFF19BDBB9C7726 , RUST_8FFF19BDBB9C7726 , REFERENCE_8FFF19BDBB9C7726 , RUST_C1F535C6682A2C79 , REFERENCE_C1F535C6682A2C79 , RUST_C6D29849CD1E1E3C , REFERENCE_C6D29849CD1E1E3C , NATIVE_78C1B416AB6BE47D , RUST_78C1B416AB6BE47D , REFERENCE_78C1B416AB6BE47D , RUST_6B3D8BF823C5B663 , REFERENCE_6B3D8BF823C5B663 , RUST_DBCB4D778BF40BD1 , REFERENCE_DBCB4D778BF40BD1 , NATIVE_9082E55CB270091A , RUST_9082E55CB270091A , REFERENCE_9082E55CB270091A , RUST_3E47AC0B551A5FF1 , REFERENCE_3E47AC0B551A5FF1 , RUST_C6EFD9E7D2C702DF , REFERENCE_C6EFD9E7D2C702DF , NATIVE_F4F2F203DDA143E3 , RUST_F4F2F203DDA143E3 , REFERENCE_F4F2F203DDA143E3 , RUST_497F7E4418B26022 , REFERENCE_497F7E4418B26022 , NATIVE_C4E7720A58A65526 , RUST_C4E7720A58A65526 , REFERENCE_C4E7720A58A65526 , NATIVE_FD83BEA9862A807A , RUST_FD83BEA9862A807A , REFERENCE_FD83BEA9862A807A , RUST_0B9A5FB0F9D93DC7 , REFERENCE_0B9A5FB0F9D93DC7 , RUST_4FC864DA615F0796 , REFERENCE_4FC864DA615F0796 , RUST_1A5B0FB4519D78EC , REFERENCE_1A5B0FB4519D78EC , RUST_3A72DE91E5337823 , REFERENCE_3A72DE91E5337823 , RUST_550FF8F631F15AC1 , REFERENCE_550FF8F631F15AC1 , NATIVE_2F3BAC3443F3262A , RUST_2F3BAC3443F3262A , REFERENCE_2F3BAC3443F3262A , NATIVE_653C4D4355B7D3DF , RUST_653C4D4355B7D3DF , REFERENCE_653C4D4355B7D3DF , NATIVE_B4BE8385865D5D73 , RUST_B4BE8385865D5D73 , REFERENCE_B4BE8385865D5D73 , RUST_FC8FE0C088D3666A , REFERENCE_FC8FE0C088D3666A , RUST_7972A67B0A86DE1F , REFERENCE_7972A67B0A86DE1F] , } , } ,);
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
