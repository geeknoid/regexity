//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_repeat_unicode_003";
regexity::regex!(Native0, "file_id=(\\w+)", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "file_id=(\\w+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "=@(\\w+)", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "=@(\\w+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(?:\\/LabPlans\\/)([^\\/]+){1}", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(?:\\/LabPlans\\/)([^\\/]+){1}", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "tt(\\d+)", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "tt(\\d+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "https://github\\.com/MudBlazor/MudBlazor/compare/(?<range>[^\\s)]+)",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "https://github\\.com/MudBlazor/MudBlazor/compare/(?<range>[^\\s)]+)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(?:\\/labs\\/)([^\\/]+){1}", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(?:\\/labs\\/)([^\\/]+){1}", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(?:\\/users\\/)([^\\/]+){1}", dialect = DotNet);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(?:\\/users\\/)([^\\/]+){1}", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\[QUESTION\\](?<question>.+)", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\[QUESTION\\](?<question>.+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?:\\/resourceGroups\\/)([-\\w\\._\\(\\)]+){1}",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(?:\\/resourceGroups\\/)([-\\w\\._\\(\\)]+){1}",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "r(?<number>\\d+)", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "r(?<number>\\d+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "#define V8_BUILD_NUMBER (\\d+)", dialect = DotNet);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "#define V8_BUILD_NUMBER (\\d+)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(?:\\/schedules\\/)([^\\/]+){1}",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(?:\\/schedules\\/)([^\\/]+){1}", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "v(?<major>\\d+)\\.(?<minor>\\d+)\\.(?<build>\\d+)",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "v(?<major>\\d+)\\.(?<minor>\\d+)\\.(?<build>\\d+)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "[(][(](?<cast>[^)]+)[)](?<arg>[^)]+)[)]",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "[(][(](?<cast>[^)]+)[)](?<arg>[^)]+)[)]",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "name=\"(?<name>[^\"]+)\"", dialect = DotNet);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "name=\"(?<name>[^\"]+)\"", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "Format: (.+) \\/", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "Format: (.+) \\/", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "device=\"(?<device>[^\"]+)\"", dialect = DotNet);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "device=\"(?<device>[^\"]+)\"", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "name=\\\\\"a\\\\\" value=\\\\\"([^\"]+)\\\\\"",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "name=\\\\\"a\\\\\" value=\\\\\"([^\"]+)\\\\\"",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "tmpdir=\"(?<tmpdir>[^\"]+)\"", dialect = DotNet);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "tmpdir=\"(?<tmpdir>[^\"]+)\"", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\$\\{(?<var>[\\w.]+)\\}", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\$\\{(?<var>[\\w.]+)\\}", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "Matched (\\d+) files", dialect = DotNet);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "Matched (\\d+) files", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "mountpoint=\"(?<mountpoint>[^\"]+)\"",
    dialect = DotNet
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "mountpoint=\"(?<mountpoint>[^\"]+)\"",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "Bitrate: (.+)File", dialect = DotNet);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "Bitrate: (.+)File", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\%(?<win>\\w+)\\%", dialect = DotNet);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\%(?<win>\\w+)\\%", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\%OPTION\\:(?<name>[^\\%]+)\\%",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\%OPTION\\:(?<name>[^\\%]+)\\%", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "&([#\\w]+);", dialect = DotNet);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "&([#\\w]+);", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "S(\\d+)(?:E\\d*)", dialect = DotNet);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "S(\\d+)(?:E\\d*)", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "settings_(\\d{1,19})", dialect = DotNet);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "settings_(\\d{1,19})", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "https://github\\.com/MudBlazor/MudBlazor/pull/(?<id>\\d{3,6})",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "https://github\\.com/MudBlazor/MudBlazor/pull/(?<id>\\d{3,6})",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "PowerToys_settings_(\\d{1,19})", dialect = DotNet);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "PowerToys_settings_(\\d{1,19})", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "settings_(\\d{1,19}).ptb", dialect = DotNet);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "settings_(\\d{1,19}).ptb", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "<Copyright>(.*?)<\\/Copyright>", dialect = DotNet);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "<Copyright>(.*?)<\\/Copyright>", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13278usize,
        id: "8464da886f9d1e19",
        pattern: "file_id=(\\w+)",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.UploadersLib/FileUploaders/SendSpace.cs",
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
        index: 4496usize,
        id: "935a1943ed3e889d",
        pattern: "=@(\\w+)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Extensions/OpenApiUrlTreeNodeExtensions.cs",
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
        index: 963usize,
        id: "afad898f68202788",
        pattern: "(?:\\/LabPlans\\/)([^\\/]+){1}",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/LabServices/LabServices.Autorest/custom/Models.cs",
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
        index: 13827usize,
        id: "ba40a0675615148f",
        pattern: "tt(\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/PixelHD.cs",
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
        index: 13395usize,
        id: "c69e8e812d8b177b",
        pattern: "https://github\\.com/MudBlazor/MudBlazor/compare/(?<range>[^\\s)]+)",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs/Utilities/MarkdownToHtml.cs",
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
        index: 968usize,
        id: "ca19b02afd5f4a95",
        pattern: "(?:\\/labs\\/)([^\\/]+){1}",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/LabServices/LabServices.Autorest/custom/Models.cs",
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
        index: 972usize,
        id: "cb433ca82422228b",
        pattern: "(?:\\/users\\/)([^\\/]+){1}",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/LabServices/LabServices.Autorest/custom/Models.cs",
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
        index: 7391usize,
        id: "d59e01085322b5be",
        pattern: "\\[QUESTION\\](?<question>.+)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/Experimental/Orchestration.Flow/Execution/FlowExecutor.cs",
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
        index: 969usize,
        id: "dc5eeaa41f310a54",
        pattern: "(?:\\/resourceGroups\\/)([-\\w\\._\\(\\)]+){1}",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/LabServices/LabServices.Autorest/custom/Models.cs",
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
        index: 13682usize,
        id: "e4453f986dedadc5",
        pattern: "r(?<number>\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/UnitTest/GeneralBlackBoxTesting.cs",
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
        index: 336usize,
        id: "ed4827d0f9e2d0da",
        pattern: "#define V8_BUILD_NUMBER (\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/tasks/WasmBuildTasks/UpdateChromeVersions.cs",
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
        index: 970usize,
        id: "f08967fbb5ea241d",
        pattern: "(?:\\/schedules\\/)([^\\/]+){1}",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/LabServices/LabServices.Autorest/custom/Models.cs",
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
        index: 13866usize,
        id: "cf40ddcb99421216",
        pattern: "v(?<major>\\d+)\\.(?<minor>\\d+)\\.(?<build>\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Services/UpdateService.cs",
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
        index: 5395usize,
        id: "95bc187f76c4753a",
        pattern: "[(][(](?<cast>[^)]+)[)](?<arg>[^)]+)[)]",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/libraries/System.Private.Xml/src/System/Xml/Serialization/SourceInfo.cs",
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
        index: 13574usize,
        id: "0e4ebaa0d8cb8243",
        pattern: "name=\"(?<name>[^\"]+)\"",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Backend/OAuthHelper/MultipartItem.cs",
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
        index: 4845usize,
        id: "152c83ec51328037",
        pattern: "Format: (.+) \\/",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AudioBookBay.cs",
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
        index: 13210usize,
        id: "294e4c441c326211",
        pattern: "device=\"(?<device>[^\"]+)\"",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Snapshots/LinuxSnapshot.cs",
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
        index: 13575usize,
        id: "73c210b607b4579e",
        pattern: "name=\\\\\"a\\\\\" value=\\\\\"([^\"]+)\\\\\"",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/SpeedCD.cs",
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
        index: 13813usize,
        id: "9e9a1b3d42c74361",
        pattern: "tmpdir=\"(?<tmpdir>[^\"]+)\"",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Snapshots/LinuxSnapshot.cs",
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
        index: 6307usize,
        id: "a7ececbeeebc428c",
        pattern: "\\$\\{(?<var>[\\w.]+)\\}",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/sqlmetal/src/DbMetal/Utility/VariablesExtension.cs",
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
        index: 4965usize,
        id: "ace8415a054855b8",
        pattern: "Matched (\\d+) files",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/UnitTest/Issue4812.cs",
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
        index: 13563usize,
        id: "bbd6a1a34414de53",
        pattern: "mountpoint=\"(?<mountpoint>[^\"]+)\"",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Snapshots/LinuxSnapshot.cs",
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
        index: 4663usize,
        id: "bcfc8579e19e9028",
        pattern: "Bitrate: (.+)File",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AudioBookBay.cs",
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
        index: 6354usize,
        id: "d332114652fa9b0f",
        pattern: "\\%(?<win>\\w+)\\%",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Utility/Utility.cs",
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
        index: 6359usize,
        id: "e4cfaba680d42a9f",
        pattern: "\\%OPTION\\:(?<name>[^\\%]+)\\%",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/CommandLine/CLI/Help.cs",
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
        index: 435usize,
        id: "f5d2b61c4cd5e2c4",
        pattern: "&([#\\w]+);",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.MarkdigEngine.Extensions/ExtensionsHelper.cs",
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
        index: 5126usize,
        id: "b3c4e7fb3f73c4cb",
        pattern: "S(\\d+)(?:E\\d*)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AniDUB.cs",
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
        index: 13737usize,
        id: "55486fc7f64abfc1",
        pattern: "settings_(\\d{1,19})",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/settings-ui/Settings.UI.Library/SettingsBackupAndRestoreUtils.cs",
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
        index: 13396usize,
        id: "99ae9a4d2c6bc981",
        pattern: "https://github\\.com/MudBlazor/MudBlazor/pull/(?<id>\\d{3,6})",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs/Utilities/MarkdownToHtml.cs",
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
        index: 5085usize,
        id: "cd53d2d1bced67d6",
        pattern: "PowerToys_settings_(\\d{1,19})",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/settings-ui/Settings.UI.Library/SettingsBackupAndRestoreUtils.cs",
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
        index: 13738usize,
        id: "5210f08ef46742c1",
        pattern: "settings_(\\d{1,19}).ptb",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/settings-ui/Settings.UI.Library/SettingsBackupAndRestoreUtils.cs",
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
        index: 4293usize,
        id: "1b4ec8456c323f2a",
        pattern: "<Copyright>(.*?)<\\/Copyright>",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/BuildTools/LicenseUpdater/Fragments.cs",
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
    fn setup_native_8464da886f9d1e19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8464DA886F9D1E19,
        GROUP_NAME,
        "count_dotnet_file_id_w_8464da886f9d1e19"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8464da886f9d1e19)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8464da886f9d1e19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8464da886f9d1e19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8464da886f9d1e19)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8464da886f9d1e19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8464da886f9d1e19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8464da886f9d1e19)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8464da886f9d1e19)]
    #[bench::space_run(args = (8usize), setup = setup_native_8464da886f9d1e19)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8464da886f9d1e19)]
    #[bench::alternating(args = (10usize), setup = setup_native_8464da886f9d1e19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8464da886f9d1e19)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8464da886f9d1e19)]
    fn native_8464da886f9d1e19(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8464da886f9d1e19"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8464da886f9d1e19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8464DA886F9D1E19,
        GROUP_NAME,
        "count_rust_file_id_w_8464da886f9d1e19"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8464da886f9d1e19)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8464da886f9d1e19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8464da886f9d1e19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8464da886f9d1e19)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8464da886f9d1e19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8464da886f9d1e19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8464da886f9d1e19)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8464da886f9d1e19)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8464da886f9d1e19)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8464da886f9d1e19)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8464da886f9d1e19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8464da886f9d1e19)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8464da886f9d1e19)]
    fn rust_8464da886f9d1e19(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8464da886f9d1e19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8464da886f9d1e19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8464DA886F9D1E19,
        GROUP_NAME,
        "count_rust_file_id_w_8464da886f9d1e19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8464da886f9d1e19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8464da886f9d1e19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8464da886f9d1e19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8464da886f9d1e19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8464da886f9d1e19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8464da886f9d1e19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8464da886f9d1e19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8464da886f9d1e19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8464da886f9d1e19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8464da886f9d1e19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8464da886f9d1e19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8464da886f9d1e19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8464da886f9d1e19)]
    fn reference_8464da886f9d1e19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8464da886f9d1e19"
        );
        std::hint::black_box(result)
    }
    fn setup_native_935a1943ed3e889d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_935A1943ED3E889D, GROUP_NAME, "count_dotnet_w_935a1943ed3e889d")]
    #[bench::empty(args = (0usize), setup = setup_native_935a1943ed3e889d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_935a1943ed3e889d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_935a1943ed3e889d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_935a1943ed3e889d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_935a1943ed3e889d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_935a1943ed3e889d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_935a1943ed3e889d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_935a1943ed3e889d)]
    #[bench::space_run(args = (8usize), setup = setup_native_935a1943ed3e889d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_935a1943ed3e889d)]
    #[bench::alternating(args = (10usize), setup = setup_native_935a1943ed3e889d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_935a1943ed3e889d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_935a1943ed3e889d)]
    fn native_935a1943ed3e889d(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_935a1943ed3e889d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_935a1943ed3e889d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_935A1943ED3E889D, GROUP_NAME, "count_rust_w_935a1943ed3e889d")]
    #[bench::empty(args = (0usize), setup = setup_rust_935a1943ed3e889d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_935a1943ed3e889d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_935a1943ed3e889d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_935a1943ed3e889d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_935a1943ed3e889d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_935a1943ed3e889d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_935a1943ed3e889d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_935a1943ed3e889d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_935a1943ed3e889d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_935a1943ed3e889d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_935a1943ed3e889d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_935a1943ed3e889d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_935a1943ed3e889d)]
    fn rust_935a1943ed3e889d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_935a1943ed3e889d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_935a1943ed3e889d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_935A1943ED3E889D,
        GROUP_NAME,
        "count_rust_w_935a1943ed3e889d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_935a1943ed3e889d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_935a1943ed3e889d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_935a1943ed3e889d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_935a1943ed3e889d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_935a1943ed3e889d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_935a1943ed3e889d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_935a1943ed3e889d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_935a1943ed3e889d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_935a1943ed3e889d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_935a1943ed3e889d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_935a1943ed3e889d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_935a1943ed3e889d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_935a1943ed3e889d)]
    fn reference_935a1943ed3e889d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_935a1943ed3e889d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afad898f68202788(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFAD898F68202788,
        GROUP_NAME,
        "count_rust_labplans_1_afad898f68202788"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afad898f68202788)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afad898f68202788)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afad898f68202788)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afad898f68202788)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afad898f68202788)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afad898f68202788)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afad898f68202788)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afad898f68202788)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afad898f68202788)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afad898f68202788)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afad898f68202788)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afad898f68202788)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afad898f68202788)]
    fn rust_afad898f68202788(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afad898f68202788"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afad898f68202788(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFAD898F68202788,
        GROUP_NAME,
        "count_rust_labplans_1_afad898f68202788"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afad898f68202788)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afad898f68202788)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afad898f68202788)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afad898f68202788)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afad898f68202788)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afad898f68202788)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afad898f68202788)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afad898f68202788)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afad898f68202788)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afad898f68202788)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afad898f68202788)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afad898f68202788)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afad898f68202788)]
    fn reference_afad898f68202788(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afad898f68202788"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba40a0675615148f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA40A0675615148F,
        GROUP_NAME,
        "count_dotnet_tt_d_ba40a0675615148f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba40a0675615148f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba40a0675615148f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba40a0675615148f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba40a0675615148f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba40a0675615148f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba40a0675615148f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba40a0675615148f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba40a0675615148f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba40a0675615148f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba40a0675615148f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba40a0675615148f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba40a0675615148f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba40a0675615148f)]
    fn native_ba40a0675615148f(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba40a0675615148f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ba40a0675615148f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BA40A0675615148F, GROUP_NAME, "count_rust_tt_d_ba40a0675615148f")]
    #[bench::empty(args = (0usize), setup = setup_rust_ba40a0675615148f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ba40a0675615148f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ba40a0675615148f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ba40a0675615148f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ba40a0675615148f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ba40a0675615148f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ba40a0675615148f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ba40a0675615148f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ba40a0675615148f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ba40a0675615148f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ba40a0675615148f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ba40a0675615148f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ba40a0675615148f)]
    fn rust_ba40a0675615148f(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ba40a0675615148f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba40a0675615148f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA40A0675615148F,
        GROUP_NAME,
        "count_rust_tt_d_ba40a0675615148f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba40a0675615148f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba40a0675615148f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba40a0675615148f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba40a0675615148f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba40a0675615148f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba40a0675615148f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba40a0675615148f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba40a0675615148f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba40a0675615148f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba40a0675615148f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba40a0675615148f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba40a0675615148f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba40a0675615148f)]
    fn reference_ba40a0675615148f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba40a0675615148f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c69e8e812d8b177b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C69E8E812D8B177B,
        GROUP_NAME,
        "count_rust_https_github_com_mudblazor_c69e8e812d8b177b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c69e8e812d8b177b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c69e8e812d8b177b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c69e8e812d8b177b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c69e8e812d8b177b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c69e8e812d8b177b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c69e8e812d8b177b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c69e8e812d8b177b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c69e8e812d8b177b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c69e8e812d8b177b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c69e8e812d8b177b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c69e8e812d8b177b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c69e8e812d8b177b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c69e8e812d8b177b)]
    fn rust_c69e8e812d8b177b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c69e8e812d8b177b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c69e8e812d8b177b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C69E8E812D8B177B,
        GROUP_NAME,
        "count_rust_https_github_com_mudblazor_c69e8e812d8b177b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c69e8e812d8b177b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c69e8e812d8b177b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c69e8e812d8b177b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c69e8e812d8b177b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c69e8e812d8b177b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c69e8e812d8b177b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c69e8e812d8b177b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c69e8e812d8b177b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c69e8e812d8b177b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c69e8e812d8b177b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c69e8e812d8b177b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c69e8e812d8b177b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c69e8e812d8b177b)]
    fn reference_c69e8e812d8b177b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c69e8e812d8b177b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca19b02afd5f4a95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA19B02AFD5F4A95,
        GROUP_NAME,
        "count_rust_labs_1_ca19b02afd5f4a95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca19b02afd5f4a95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca19b02afd5f4a95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca19b02afd5f4a95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca19b02afd5f4a95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca19b02afd5f4a95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca19b02afd5f4a95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca19b02afd5f4a95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca19b02afd5f4a95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca19b02afd5f4a95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca19b02afd5f4a95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca19b02afd5f4a95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca19b02afd5f4a95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca19b02afd5f4a95)]
    fn rust_ca19b02afd5f4a95(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca19b02afd5f4a95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca19b02afd5f4a95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA19B02AFD5F4A95,
        GROUP_NAME,
        "count_rust_labs_1_ca19b02afd5f4a95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca19b02afd5f4a95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca19b02afd5f4a95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca19b02afd5f4a95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca19b02afd5f4a95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca19b02afd5f4a95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca19b02afd5f4a95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca19b02afd5f4a95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca19b02afd5f4a95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca19b02afd5f4a95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca19b02afd5f4a95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca19b02afd5f4a95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca19b02afd5f4a95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca19b02afd5f4a95)]
    fn reference_ca19b02afd5f4a95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca19b02afd5f4a95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb433ca82422228b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB433CA82422228B,
        GROUP_NAME,
        "count_rust_users_1_cb433ca82422228b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb433ca82422228b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb433ca82422228b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb433ca82422228b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb433ca82422228b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb433ca82422228b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb433ca82422228b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb433ca82422228b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb433ca82422228b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb433ca82422228b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb433ca82422228b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb433ca82422228b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb433ca82422228b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb433ca82422228b)]
    fn rust_cb433ca82422228b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb433ca82422228b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb433ca82422228b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB433CA82422228B,
        GROUP_NAME,
        "count_rust_users_1_cb433ca82422228b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb433ca82422228b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb433ca82422228b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb433ca82422228b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb433ca82422228b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb433ca82422228b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb433ca82422228b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb433ca82422228b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb433ca82422228b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb433ca82422228b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb433ca82422228b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb433ca82422228b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb433ca82422228b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb433ca82422228b)]
    fn reference_cb433ca82422228b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb433ca82422228b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d59e01085322b5be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D59E01085322B5BE,
        GROUP_NAME,
        "count_rust_question_question_d59e01085322b5be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d59e01085322b5be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d59e01085322b5be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d59e01085322b5be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d59e01085322b5be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d59e01085322b5be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d59e01085322b5be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d59e01085322b5be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d59e01085322b5be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d59e01085322b5be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d59e01085322b5be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d59e01085322b5be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d59e01085322b5be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d59e01085322b5be)]
    fn rust_d59e01085322b5be(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d59e01085322b5be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d59e01085322b5be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D59E01085322B5BE,
        GROUP_NAME,
        "count_rust_question_question_d59e01085322b5be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d59e01085322b5be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d59e01085322b5be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d59e01085322b5be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d59e01085322b5be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d59e01085322b5be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d59e01085322b5be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d59e01085322b5be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d59e01085322b5be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d59e01085322b5be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d59e01085322b5be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d59e01085322b5be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d59e01085322b5be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d59e01085322b5be)]
    fn reference_d59e01085322b5be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d59e01085322b5be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc5eeaa41f310a54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC5EEAA41F310A54,
        GROUP_NAME,
        "count_dotnet_resourcegroups_w_1_dc5eeaa41f310a54"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc5eeaa41f310a54)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc5eeaa41f310a54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc5eeaa41f310a54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc5eeaa41f310a54)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc5eeaa41f310a54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc5eeaa41f310a54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc5eeaa41f310a54)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc5eeaa41f310a54)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc5eeaa41f310a54)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc5eeaa41f310a54)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc5eeaa41f310a54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc5eeaa41f310a54)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc5eeaa41f310a54)]
    fn native_dc5eeaa41f310a54(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc5eeaa41f310a54"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc5eeaa41f310a54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC5EEAA41F310A54,
        GROUP_NAME,
        "count_rust_resourcegroups_w_1_dc5eeaa41f310a54"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc5eeaa41f310a54)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc5eeaa41f310a54)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc5eeaa41f310a54)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc5eeaa41f310a54)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc5eeaa41f310a54)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc5eeaa41f310a54)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc5eeaa41f310a54)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc5eeaa41f310a54)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc5eeaa41f310a54)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc5eeaa41f310a54)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc5eeaa41f310a54)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc5eeaa41f310a54)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc5eeaa41f310a54)]
    fn rust_dc5eeaa41f310a54(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc5eeaa41f310a54"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc5eeaa41f310a54(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC5EEAA41F310A54,
        GROUP_NAME,
        "count_rust_resourcegroups_w_1_dc5eeaa41f310a54"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc5eeaa41f310a54)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc5eeaa41f310a54)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc5eeaa41f310a54)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc5eeaa41f310a54)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc5eeaa41f310a54)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc5eeaa41f310a54)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc5eeaa41f310a54)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc5eeaa41f310a54)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc5eeaa41f310a54)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc5eeaa41f310a54)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc5eeaa41f310a54)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc5eeaa41f310a54)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc5eeaa41f310a54)]
    fn reference_dc5eeaa41f310a54(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc5eeaa41f310a54"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4453f986dedadc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4453F986DEDADC5,
        GROUP_NAME,
        "count_dotnet_r_number_d_e4453f986dedadc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4453f986dedadc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4453f986dedadc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4453f986dedadc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4453f986dedadc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4453f986dedadc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4453f986dedadc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4453f986dedadc5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4453f986dedadc5)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4453f986dedadc5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4453f986dedadc5)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4453f986dedadc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4453f986dedadc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4453f986dedadc5)]
    fn native_e4453f986dedadc5(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4453f986dedadc5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4453f986dedadc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4453F986DEDADC5,
        GROUP_NAME,
        "count_rust_r_number_d_e4453f986dedadc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4453f986dedadc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4453f986dedadc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4453f986dedadc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4453f986dedadc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4453f986dedadc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4453f986dedadc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4453f986dedadc5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4453f986dedadc5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4453f986dedadc5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4453f986dedadc5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4453f986dedadc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4453f986dedadc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4453f986dedadc5)]
    fn rust_e4453f986dedadc5(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4453f986dedadc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4453f986dedadc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4453F986DEDADC5,
        GROUP_NAME,
        "count_rust_r_number_d_e4453f986dedadc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4453f986dedadc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4453f986dedadc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4453f986dedadc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4453f986dedadc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4453f986dedadc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4453f986dedadc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4453f986dedadc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4453f986dedadc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4453f986dedadc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4453f986dedadc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4453f986dedadc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4453f986dedadc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4453f986dedadc5)]
    fn reference_e4453f986dedadc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4453f986dedadc5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed4827d0f9e2d0da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ED4827D0F9E2D0DA,
        GROUP_NAME,
        "count_dotnet_define_v8_build_number_ed4827d0f9e2d0da"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ed4827d0f9e2d0da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed4827d0f9e2d0da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed4827d0f9e2d0da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed4827d0f9e2d0da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed4827d0f9e2d0da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed4827d0f9e2d0da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed4827d0f9e2d0da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed4827d0f9e2d0da)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed4827d0f9e2d0da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed4827d0f9e2d0da)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed4827d0f9e2d0da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed4827d0f9e2d0da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed4827d0f9e2d0da)]
    fn native_ed4827d0f9e2d0da(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed4827d0f9e2d0da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed4827d0f9e2d0da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED4827D0F9E2D0DA,
        GROUP_NAME,
        "count_rust_define_v8_build_number_ed4827d0f9e2d0da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed4827d0f9e2d0da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed4827d0f9e2d0da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed4827d0f9e2d0da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed4827d0f9e2d0da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed4827d0f9e2d0da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed4827d0f9e2d0da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed4827d0f9e2d0da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed4827d0f9e2d0da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed4827d0f9e2d0da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed4827d0f9e2d0da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed4827d0f9e2d0da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed4827d0f9e2d0da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed4827d0f9e2d0da)]
    fn rust_ed4827d0f9e2d0da(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed4827d0f9e2d0da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed4827d0f9e2d0da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED4827D0F9E2D0DA,
        GROUP_NAME,
        "count_rust_define_v8_build_number_ed4827d0f9e2d0da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed4827d0f9e2d0da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed4827d0f9e2d0da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed4827d0f9e2d0da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed4827d0f9e2d0da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed4827d0f9e2d0da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed4827d0f9e2d0da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed4827d0f9e2d0da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed4827d0f9e2d0da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed4827d0f9e2d0da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed4827d0f9e2d0da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed4827d0f9e2d0da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed4827d0f9e2d0da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed4827d0f9e2d0da)]
    fn reference_ed4827d0f9e2d0da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed4827d0f9e2d0da"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f08967fbb5ea241d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F08967FBB5EA241D,
        GROUP_NAME,
        "count_rust_schedules_1_f08967fbb5ea241d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f08967fbb5ea241d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f08967fbb5ea241d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f08967fbb5ea241d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f08967fbb5ea241d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f08967fbb5ea241d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f08967fbb5ea241d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f08967fbb5ea241d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f08967fbb5ea241d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f08967fbb5ea241d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f08967fbb5ea241d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f08967fbb5ea241d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f08967fbb5ea241d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f08967fbb5ea241d)]
    fn rust_f08967fbb5ea241d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f08967fbb5ea241d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f08967fbb5ea241d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F08967FBB5EA241D,
        GROUP_NAME,
        "count_rust_schedules_1_f08967fbb5ea241d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f08967fbb5ea241d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f08967fbb5ea241d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f08967fbb5ea241d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f08967fbb5ea241d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f08967fbb5ea241d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f08967fbb5ea241d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f08967fbb5ea241d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f08967fbb5ea241d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f08967fbb5ea241d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f08967fbb5ea241d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f08967fbb5ea241d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f08967fbb5ea241d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f08967fbb5ea241d)]
    fn reference_f08967fbb5ea241d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f08967fbb5ea241d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf40ddcb99421216(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF40DDCB99421216,
        GROUP_NAME,
        "count_dotnet_v_major_d_minor_cf40ddcb99421216"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf40ddcb99421216)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf40ddcb99421216)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf40ddcb99421216)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf40ddcb99421216)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf40ddcb99421216)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf40ddcb99421216)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf40ddcb99421216)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf40ddcb99421216)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf40ddcb99421216)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf40ddcb99421216)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf40ddcb99421216)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf40ddcb99421216)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf40ddcb99421216)]
    fn native_cf40ddcb99421216(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf40ddcb99421216"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf40ddcb99421216(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF40DDCB99421216,
        GROUP_NAME,
        "count_rust_v_major_d_minor_cf40ddcb99421216"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf40ddcb99421216)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf40ddcb99421216)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf40ddcb99421216)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf40ddcb99421216)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf40ddcb99421216)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf40ddcb99421216)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf40ddcb99421216)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf40ddcb99421216)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf40ddcb99421216)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf40ddcb99421216)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf40ddcb99421216)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf40ddcb99421216)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf40ddcb99421216)]
    fn rust_cf40ddcb99421216(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf40ddcb99421216"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf40ddcb99421216(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF40DDCB99421216,
        GROUP_NAME,
        "count_rust_v_major_d_minor_cf40ddcb99421216"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf40ddcb99421216)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf40ddcb99421216)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf40ddcb99421216)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf40ddcb99421216)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf40ddcb99421216)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf40ddcb99421216)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf40ddcb99421216)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf40ddcb99421216)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf40ddcb99421216)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf40ddcb99421216)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf40ddcb99421216)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf40ddcb99421216)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf40ddcb99421216)]
    fn reference_cf40ddcb99421216(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf40ddcb99421216"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95bc187f76c4753a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95BC187F76C4753A,
        GROUP_NAME,
        "count_rust_cast_arg_95bc187f76c4753a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95bc187f76c4753a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95bc187f76c4753a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95bc187f76c4753a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95bc187f76c4753a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95bc187f76c4753a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95bc187f76c4753a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95bc187f76c4753a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95bc187f76c4753a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95bc187f76c4753a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95bc187f76c4753a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95bc187f76c4753a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95bc187f76c4753a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95bc187f76c4753a)]
    fn rust_95bc187f76c4753a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95bc187f76c4753a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95bc187f76c4753a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95BC187F76C4753A,
        GROUP_NAME,
        "count_rust_cast_arg_95bc187f76c4753a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95bc187f76c4753a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95bc187f76c4753a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95bc187f76c4753a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95bc187f76c4753a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95bc187f76c4753a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95bc187f76c4753a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95bc187f76c4753a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95bc187f76c4753a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95bc187f76c4753a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95bc187f76c4753a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95bc187f76c4753a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95bc187f76c4753a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95bc187f76c4753a)]
    fn reference_95bc187f76c4753a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95bc187f76c4753a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e4ebaa0d8cb8243(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E4EBAA0D8CB8243,
        GROUP_NAME,
        "count_rust_name_name_0e4ebaa0d8cb8243"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e4ebaa0d8cb8243)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e4ebaa0d8cb8243)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e4ebaa0d8cb8243)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e4ebaa0d8cb8243)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e4ebaa0d8cb8243)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e4ebaa0d8cb8243)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e4ebaa0d8cb8243)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e4ebaa0d8cb8243)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e4ebaa0d8cb8243)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e4ebaa0d8cb8243)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e4ebaa0d8cb8243)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e4ebaa0d8cb8243)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e4ebaa0d8cb8243)]
    fn rust_0e4ebaa0d8cb8243(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e4ebaa0d8cb8243"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e4ebaa0d8cb8243(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E4EBAA0D8CB8243,
        GROUP_NAME,
        "count_rust_name_name_0e4ebaa0d8cb8243"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e4ebaa0d8cb8243)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e4ebaa0d8cb8243)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e4ebaa0d8cb8243)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e4ebaa0d8cb8243)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e4ebaa0d8cb8243)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e4ebaa0d8cb8243)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e4ebaa0d8cb8243)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e4ebaa0d8cb8243)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e4ebaa0d8cb8243)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e4ebaa0d8cb8243)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e4ebaa0d8cb8243)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e4ebaa0d8cb8243)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e4ebaa0d8cb8243)]
    fn reference_0e4ebaa0d8cb8243(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e4ebaa0d8cb8243"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_152c83ec51328037(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_152C83EC51328037,
        GROUP_NAME,
        "count_rust_format_152c83ec51328037"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_152c83ec51328037)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_152c83ec51328037)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_152c83ec51328037)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_152c83ec51328037)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_152c83ec51328037)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_152c83ec51328037)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_152c83ec51328037)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_152c83ec51328037)]
    #[bench::space_run(args = (8usize), setup = setup_rust_152c83ec51328037)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_152c83ec51328037)]
    #[bench::alternating(args = (10usize), setup = setup_rust_152c83ec51328037)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_152c83ec51328037)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_152c83ec51328037)]
    fn rust_152c83ec51328037(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_152c83ec51328037"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_152c83ec51328037(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_152C83EC51328037,
        GROUP_NAME,
        "count_rust_format_152c83ec51328037"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_152c83ec51328037)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_152c83ec51328037)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_152c83ec51328037)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_152c83ec51328037)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_152c83ec51328037)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_152c83ec51328037)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_152c83ec51328037)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_152c83ec51328037)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_152c83ec51328037)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_152c83ec51328037)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_152c83ec51328037)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_152c83ec51328037)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_152c83ec51328037)]
    fn reference_152c83ec51328037(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_152c83ec51328037"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_294e4c441c326211(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_294E4C441C326211,
        GROUP_NAME,
        "count_rust_device_device_294e4c441c326211"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_294e4c441c326211)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_294e4c441c326211)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_294e4c441c326211)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_294e4c441c326211)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_294e4c441c326211)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_294e4c441c326211)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_294e4c441c326211)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_294e4c441c326211)]
    #[bench::space_run(args = (8usize), setup = setup_rust_294e4c441c326211)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_294e4c441c326211)]
    #[bench::alternating(args = (10usize), setup = setup_rust_294e4c441c326211)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_294e4c441c326211)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_294e4c441c326211)]
    fn rust_294e4c441c326211(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_294e4c441c326211"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_294e4c441c326211(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_294E4C441C326211,
        GROUP_NAME,
        "count_rust_device_device_294e4c441c326211"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_294e4c441c326211)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_294e4c441c326211)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_294e4c441c326211)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_294e4c441c326211)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_294e4c441c326211)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_294e4c441c326211)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_294e4c441c326211)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_294e4c441c326211)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_294e4c441c326211)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_294e4c441c326211)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_294e4c441c326211)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_294e4c441c326211)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_294e4c441c326211)]
    fn reference_294e4c441c326211(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_294e4c441c326211"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73c210b607b4579e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_73C210B607B4579E,
        GROUP_NAME,
        "count_rust_name_a_value_73c210b607b4579e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_73c210b607b4579e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73c210b607b4579e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73c210b607b4579e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73c210b607b4579e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73c210b607b4579e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73c210b607b4579e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73c210b607b4579e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73c210b607b4579e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73c210b607b4579e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73c210b607b4579e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73c210b607b4579e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73c210b607b4579e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73c210b607b4579e)]
    fn rust_73c210b607b4579e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73c210b607b4579e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73c210b607b4579e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73C210B607B4579E,
        GROUP_NAME,
        "count_rust_name_a_value_73c210b607b4579e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73c210b607b4579e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73c210b607b4579e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73c210b607b4579e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73c210b607b4579e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73c210b607b4579e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73c210b607b4579e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73c210b607b4579e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73c210b607b4579e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73c210b607b4579e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73c210b607b4579e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73c210b607b4579e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73c210b607b4579e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73c210b607b4579e)]
    fn reference_73c210b607b4579e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73c210b607b4579e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e9a1b3d42c74361(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E9A1B3D42C74361,
        GROUP_NAME,
        "count_rust_tmpdir_tmpdir_9e9a1b3d42c74361"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e9a1b3d42c74361)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e9a1b3d42c74361)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e9a1b3d42c74361)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e9a1b3d42c74361)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e9a1b3d42c74361)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e9a1b3d42c74361)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e9a1b3d42c74361)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e9a1b3d42c74361)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e9a1b3d42c74361)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e9a1b3d42c74361)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e9a1b3d42c74361)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e9a1b3d42c74361)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e9a1b3d42c74361)]
    fn rust_9e9a1b3d42c74361(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e9a1b3d42c74361"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e9a1b3d42c74361(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E9A1B3D42C74361,
        GROUP_NAME,
        "count_rust_tmpdir_tmpdir_9e9a1b3d42c74361"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e9a1b3d42c74361)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e9a1b3d42c74361)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e9a1b3d42c74361)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e9a1b3d42c74361)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e9a1b3d42c74361)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e9a1b3d42c74361)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e9a1b3d42c74361)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e9a1b3d42c74361)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e9a1b3d42c74361)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e9a1b3d42c74361)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e9a1b3d42c74361)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e9a1b3d42c74361)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e9a1b3d42c74361)]
    fn reference_9e9a1b3d42c74361(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e9a1b3d42c74361"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7ececbeeebc428c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A7ECECBEEEBC428C,
        GROUP_NAME,
        "count_dotnet_var_w_a7ececbeeebc428c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a7ececbeeebc428c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7ececbeeebc428c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7ececbeeebc428c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7ececbeeebc428c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7ececbeeebc428c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7ececbeeebc428c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7ececbeeebc428c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7ececbeeebc428c)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7ececbeeebc428c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7ececbeeebc428c)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7ececbeeebc428c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7ececbeeebc428c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7ececbeeebc428c)]
    fn native_a7ececbeeebc428c(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7ececbeeebc428c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7ececbeeebc428c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A7ECECBEEEBC428C, GROUP_NAME, "count_rust_var_w_a7ececbeeebc428c")]
    #[bench::empty(args = (0usize), setup = setup_rust_a7ececbeeebc428c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7ececbeeebc428c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7ececbeeebc428c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7ececbeeebc428c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7ececbeeebc428c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7ececbeeebc428c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7ececbeeebc428c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7ececbeeebc428c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7ececbeeebc428c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7ececbeeebc428c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7ececbeeebc428c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7ececbeeebc428c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7ececbeeebc428c)]
    fn rust_a7ececbeeebc428c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7ececbeeebc428c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7ececbeeebc428c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7ECECBEEEBC428C,
        GROUP_NAME,
        "count_rust_var_w_a7ececbeeebc428c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7ececbeeebc428c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7ececbeeebc428c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7ececbeeebc428c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7ececbeeebc428c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7ececbeeebc428c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7ececbeeebc428c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7ececbeeebc428c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7ececbeeebc428c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7ececbeeebc428c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7ececbeeebc428c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7ececbeeebc428c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7ececbeeebc428c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7ececbeeebc428c)]
    fn reference_a7ececbeeebc428c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7ececbeeebc428c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ace8415a054855b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ACE8415A054855B8,
        GROUP_NAME,
        "count_dotnet_matched_d_files_ace8415a054855b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ace8415a054855b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ace8415a054855b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ace8415a054855b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ace8415a054855b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ace8415a054855b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ace8415a054855b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ace8415a054855b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ace8415a054855b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_ace8415a054855b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ace8415a054855b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_ace8415a054855b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ace8415a054855b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ace8415a054855b8)]
    fn native_ace8415a054855b8(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ace8415a054855b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ace8415a054855b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACE8415A054855B8,
        GROUP_NAME,
        "count_rust_matched_d_files_ace8415a054855b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ace8415a054855b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ace8415a054855b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ace8415a054855b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ace8415a054855b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ace8415a054855b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ace8415a054855b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ace8415a054855b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ace8415a054855b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ace8415a054855b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ace8415a054855b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ace8415a054855b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ace8415a054855b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ace8415a054855b8)]
    fn rust_ace8415a054855b8(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ace8415a054855b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ace8415a054855b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACE8415A054855B8,
        GROUP_NAME,
        "count_rust_matched_d_files_ace8415a054855b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ace8415a054855b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ace8415a054855b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ace8415a054855b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ace8415a054855b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ace8415a054855b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ace8415a054855b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ace8415a054855b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ace8415a054855b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ace8415a054855b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ace8415a054855b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ace8415a054855b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ace8415a054855b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ace8415a054855b8)]
    fn reference_ace8415a054855b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ace8415a054855b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbd6a1a34414de53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBD6A1A34414DE53,
        GROUP_NAME,
        "count_rust_mountpoint_mountpoint_bbd6a1a34414de53"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bbd6a1a34414de53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbd6a1a34414de53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbd6a1a34414de53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbd6a1a34414de53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbd6a1a34414de53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbd6a1a34414de53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbd6a1a34414de53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbd6a1a34414de53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbd6a1a34414de53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbd6a1a34414de53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbd6a1a34414de53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbd6a1a34414de53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbd6a1a34414de53)]
    fn rust_bbd6a1a34414de53(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbd6a1a34414de53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbd6a1a34414de53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBD6A1A34414DE53,
        GROUP_NAME,
        "count_rust_mountpoint_mountpoint_bbd6a1a34414de53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbd6a1a34414de53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbd6a1a34414de53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbd6a1a34414de53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbd6a1a34414de53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbd6a1a34414de53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbd6a1a34414de53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbd6a1a34414de53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbd6a1a34414de53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbd6a1a34414de53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbd6a1a34414de53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbd6a1a34414de53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbd6a1a34414de53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbd6a1a34414de53)]
    fn reference_bbd6a1a34414de53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbd6a1a34414de53"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcfc8579e19e9028(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCFC8579E19E9028,
        GROUP_NAME,
        "count_rust_bitrate_file_bcfc8579e19e9028"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bcfc8579e19e9028)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcfc8579e19e9028)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcfc8579e19e9028)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcfc8579e19e9028)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcfc8579e19e9028)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcfc8579e19e9028)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcfc8579e19e9028)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcfc8579e19e9028)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcfc8579e19e9028)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcfc8579e19e9028)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcfc8579e19e9028)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcfc8579e19e9028)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcfc8579e19e9028)]
    fn rust_bcfc8579e19e9028(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcfc8579e19e9028"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcfc8579e19e9028(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCFC8579E19E9028,
        GROUP_NAME,
        "count_rust_bitrate_file_bcfc8579e19e9028"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcfc8579e19e9028)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcfc8579e19e9028)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcfc8579e19e9028)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcfc8579e19e9028)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcfc8579e19e9028)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcfc8579e19e9028)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcfc8579e19e9028)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcfc8579e19e9028)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcfc8579e19e9028)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcfc8579e19e9028)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcfc8579e19e9028)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcfc8579e19e9028)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcfc8579e19e9028)]
    fn reference_bcfc8579e19e9028(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcfc8579e19e9028"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d332114652fa9b0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D332114652FA9B0F,
        GROUP_NAME,
        "count_dotnet_win_w_d332114652fa9b0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d332114652fa9b0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d332114652fa9b0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d332114652fa9b0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d332114652fa9b0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d332114652fa9b0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d332114652fa9b0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d332114652fa9b0f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d332114652fa9b0f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d332114652fa9b0f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d332114652fa9b0f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d332114652fa9b0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d332114652fa9b0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d332114652fa9b0f)]
    fn native_d332114652fa9b0f(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d332114652fa9b0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d332114652fa9b0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D332114652FA9B0F, GROUP_NAME, "count_rust_win_w_d332114652fa9b0f")]
    #[bench::empty(args = (0usize), setup = setup_rust_d332114652fa9b0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d332114652fa9b0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d332114652fa9b0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d332114652fa9b0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d332114652fa9b0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d332114652fa9b0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d332114652fa9b0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d332114652fa9b0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d332114652fa9b0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d332114652fa9b0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d332114652fa9b0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d332114652fa9b0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d332114652fa9b0f)]
    fn rust_d332114652fa9b0f(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d332114652fa9b0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d332114652fa9b0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D332114652FA9B0F,
        GROUP_NAME,
        "count_rust_win_w_d332114652fa9b0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d332114652fa9b0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d332114652fa9b0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d332114652fa9b0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d332114652fa9b0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d332114652fa9b0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d332114652fa9b0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d332114652fa9b0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d332114652fa9b0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d332114652fa9b0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d332114652fa9b0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d332114652fa9b0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d332114652fa9b0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d332114652fa9b0f)]
    fn reference_d332114652fa9b0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d332114652fa9b0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4cfaba680d42a9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4CFABA680D42A9F,
        GROUP_NAME,
        "count_rust_option_name_e4cfaba680d42a9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4cfaba680d42a9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4cfaba680d42a9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4cfaba680d42a9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4cfaba680d42a9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4cfaba680d42a9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4cfaba680d42a9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4cfaba680d42a9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4cfaba680d42a9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4cfaba680d42a9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4cfaba680d42a9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4cfaba680d42a9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4cfaba680d42a9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4cfaba680d42a9f)]
    fn rust_e4cfaba680d42a9f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4cfaba680d42a9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4cfaba680d42a9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4CFABA680D42A9F,
        GROUP_NAME,
        "count_rust_option_name_e4cfaba680d42a9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4cfaba680d42a9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4cfaba680d42a9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4cfaba680d42a9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4cfaba680d42a9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4cfaba680d42a9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4cfaba680d42a9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4cfaba680d42a9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4cfaba680d42a9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4cfaba680d42a9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4cfaba680d42a9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4cfaba680d42a9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4cfaba680d42a9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4cfaba680d42a9f)]
    fn reference_e4cfaba680d42a9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4cfaba680d42a9f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5d2b61c4cd5e2c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F5D2B61C4CD5E2C4, GROUP_NAME, "count_dotnet_w_f5d2b61c4cd5e2c4")]
    #[bench::empty(args = (0usize), setup = setup_native_f5d2b61c4cd5e2c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5d2b61c4cd5e2c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5d2b61c4cd5e2c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5d2b61c4cd5e2c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5d2b61c4cd5e2c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5d2b61c4cd5e2c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5d2b61c4cd5e2c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5d2b61c4cd5e2c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5d2b61c4cd5e2c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5d2b61c4cd5e2c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5d2b61c4cd5e2c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5d2b61c4cd5e2c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5d2b61c4cd5e2c4)]
    fn native_f5d2b61c4cd5e2c4(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5d2b61c4cd5e2c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5d2b61c4cd5e2c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F5D2B61C4CD5E2C4, GROUP_NAME, "count_rust_w_f5d2b61c4cd5e2c4")]
    #[bench::empty(args = (0usize), setup = setup_rust_f5d2b61c4cd5e2c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5d2b61c4cd5e2c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5d2b61c4cd5e2c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5d2b61c4cd5e2c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5d2b61c4cd5e2c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5d2b61c4cd5e2c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5d2b61c4cd5e2c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5d2b61c4cd5e2c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5d2b61c4cd5e2c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5d2b61c4cd5e2c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5d2b61c4cd5e2c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5d2b61c4cd5e2c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5d2b61c4cd5e2c4)]
    fn rust_f5d2b61c4cd5e2c4(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5d2b61c4cd5e2c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5d2b61c4cd5e2c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5D2B61C4CD5E2C4,
        GROUP_NAME,
        "count_rust_w_f5d2b61c4cd5e2c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5d2b61c4cd5e2c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5d2b61c4cd5e2c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5d2b61c4cd5e2c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5d2b61c4cd5e2c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5d2b61c4cd5e2c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5d2b61c4cd5e2c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5d2b61c4cd5e2c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5d2b61c4cd5e2c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5d2b61c4cd5e2c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5d2b61c4cd5e2c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5d2b61c4cd5e2c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5d2b61c4cd5e2c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5d2b61c4cd5e2c4)]
    fn reference_f5d2b61c4cd5e2c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5d2b61c4cd5e2c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b3c4e7fb3f73c4cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3C4E7FB3F73C4CB,
        GROUP_NAME,
        "count_dotnet_s_d_e_d_b3c4e7fb3f73c4cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3c4e7fb3f73c4cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3c4e7fb3f73c4cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3c4e7fb3f73c4cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3c4e7fb3f73c4cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3c4e7fb3f73c4cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3c4e7fb3f73c4cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3c4e7fb3f73c4cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3c4e7fb3f73c4cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3c4e7fb3f73c4cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3c4e7fb3f73c4cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3c4e7fb3f73c4cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3c4e7fb3f73c4cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3c4e7fb3f73c4cb)]
    fn native_b3c4e7fb3f73c4cb(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3c4e7fb3f73c4cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3c4e7fb3f73c4cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3C4E7FB3F73C4CB,
        GROUP_NAME,
        "count_rust_s_d_e_d_b3c4e7fb3f73c4cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3c4e7fb3f73c4cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3c4e7fb3f73c4cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3c4e7fb3f73c4cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3c4e7fb3f73c4cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3c4e7fb3f73c4cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3c4e7fb3f73c4cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3c4e7fb3f73c4cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3c4e7fb3f73c4cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3c4e7fb3f73c4cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3c4e7fb3f73c4cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3c4e7fb3f73c4cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3c4e7fb3f73c4cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3c4e7fb3f73c4cb)]
    fn rust_b3c4e7fb3f73c4cb(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3c4e7fb3f73c4cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3c4e7fb3f73c4cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3C4E7FB3F73C4CB,
        GROUP_NAME,
        "count_rust_s_d_e_d_b3c4e7fb3f73c4cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3c4e7fb3f73c4cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3c4e7fb3f73c4cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3c4e7fb3f73c4cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3c4e7fb3f73c4cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3c4e7fb3f73c4cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3c4e7fb3f73c4cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3c4e7fb3f73c4cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3c4e7fb3f73c4cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3c4e7fb3f73c4cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3c4e7fb3f73c4cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3c4e7fb3f73c4cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3c4e7fb3f73c4cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3c4e7fb3f73c4cb)]
    fn reference_b3c4e7fb3f73c4cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3c4e7fb3f73c4cb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55486fc7f64abfc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55486FC7F64ABFC1,
        GROUP_NAME,
        "count_dotnet_settings_d_1_19_55486fc7f64abfc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55486fc7f64abfc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55486fc7f64abfc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55486fc7f64abfc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55486fc7f64abfc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55486fc7f64abfc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55486fc7f64abfc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55486fc7f64abfc1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55486fc7f64abfc1)]
    #[bench::space_run(args = (8usize), setup = setup_native_55486fc7f64abfc1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55486fc7f64abfc1)]
    #[bench::alternating(args = (10usize), setup = setup_native_55486fc7f64abfc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55486fc7f64abfc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55486fc7f64abfc1)]
    fn native_55486fc7f64abfc1(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55486fc7f64abfc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55486fc7f64abfc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55486FC7F64ABFC1,
        GROUP_NAME,
        "count_rust_settings_d_1_19_55486fc7f64abfc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55486fc7f64abfc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55486fc7f64abfc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55486fc7f64abfc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55486fc7f64abfc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55486fc7f64abfc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55486fc7f64abfc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55486fc7f64abfc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55486fc7f64abfc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55486fc7f64abfc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55486fc7f64abfc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55486fc7f64abfc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55486fc7f64abfc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55486fc7f64abfc1)]
    fn rust_55486fc7f64abfc1(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55486fc7f64abfc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55486fc7f64abfc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55486FC7F64ABFC1,
        GROUP_NAME,
        "count_rust_settings_d_1_19_55486fc7f64abfc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55486fc7f64abfc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55486fc7f64abfc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55486fc7f64abfc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55486fc7f64abfc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55486fc7f64abfc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55486fc7f64abfc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55486fc7f64abfc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55486fc7f64abfc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55486fc7f64abfc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55486fc7f64abfc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55486fc7f64abfc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55486fc7f64abfc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55486fc7f64abfc1)]
    fn reference_55486fc7f64abfc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55486fc7f64abfc1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_99ae9a4d2c6bc981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_99AE9A4D2C6BC981,
        GROUP_NAME,
        "count_dotnet_https_github_com_mudblazor_99ae9a4d2c6bc981"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_99ae9a4d2c6bc981)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_99ae9a4d2c6bc981)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_99ae9a4d2c6bc981)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_99ae9a4d2c6bc981)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_99ae9a4d2c6bc981)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_99ae9a4d2c6bc981)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_99ae9a4d2c6bc981)]
    #[bench::zero_run(args = (7usize), setup = setup_native_99ae9a4d2c6bc981)]
    #[bench::space_run(args = (8usize), setup = setup_native_99ae9a4d2c6bc981)]
    #[bench::newline_run(args = (9usize), setup = setup_native_99ae9a4d2c6bc981)]
    #[bench::alternating(args = (10usize), setup = setup_native_99ae9a4d2c6bc981)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_99ae9a4d2c6bc981)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_99ae9a4d2c6bc981)]
    fn native_99ae9a4d2c6bc981(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_99ae9a4d2c6bc981"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99ae9a4d2c6bc981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99AE9A4D2C6BC981,
        GROUP_NAME,
        "count_rust_https_github_com_mudblazor_99ae9a4d2c6bc981"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99ae9a4d2c6bc981)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99ae9a4d2c6bc981)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99ae9a4d2c6bc981)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99ae9a4d2c6bc981)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99ae9a4d2c6bc981)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99ae9a4d2c6bc981)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99ae9a4d2c6bc981)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99ae9a4d2c6bc981)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99ae9a4d2c6bc981)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99ae9a4d2c6bc981)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99ae9a4d2c6bc981)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99ae9a4d2c6bc981)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99ae9a4d2c6bc981)]
    fn rust_99ae9a4d2c6bc981(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99ae9a4d2c6bc981"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99ae9a4d2c6bc981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99AE9A4D2C6BC981,
        GROUP_NAME,
        "count_rust_https_github_com_mudblazor_99ae9a4d2c6bc981"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99ae9a4d2c6bc981)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99ae9a4d2c6bc981)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99ae9a4d2c6bc981)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99ae9a4d2c6bc981)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99ae9a4d2c6bc981)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99ae9a4d2c6bc981)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99ae9a4d2c6bc981)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99ae9a4d2c6bc981)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99ae9a4d2c6bc981)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99ae9a4d2c6bc981)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99ae9a4d2c6bc981)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99ae9a4d2c6bc981)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99ae9a4d2c6bc981)]
    fn reference_99ae9a4d2c6bc981(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99ae9a4d2c6bc981"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd53d2d1bced67d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD53D2D1BCED67D6,
        GROUP_NAME,
        "count_dotnet_powertoys_settings_d_1_cd53d2d1bced67d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd53d2d1bced67d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd53d2d1bced67d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd53d2d1bced67d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd53d2d1bced67d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd53d2d1bced67d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd53d2d1bced67d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd53d2d1bced67d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd53d2d1bced67d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd53d2d1bced67d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd53d2d1bced67d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd53d2d1bced67d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd53d2d1bced67d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd53d2d1bced67d6)]
    fn native_cd53d2d1bced67d6(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd53d2d1bced67d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd53d2d1bced67d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD53D2D1BCED67D6,
        GROUP_NAME,
        "count_rust_powertoys_settings_d_1_cd53d2d1bced67d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd53d2d1bced67d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd53d2d1bced67d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd53d2d1bced67d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd53d2d1bced67d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd53d2d1bced67d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd53d2d1bced67d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd53d2d1bced67d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd53d2d1bced67d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd53d2d1bced67d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd53d2d1bced67d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd53d2d1bced67d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd53d2d1bced67d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd53d2d1bced67d6)]
    fn rust_cd53d2d1bced67d6(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd53d2d1bced67d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd53d2d1bced67d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD53D2D1BCED67D6,
        GROUP_NAME,
        "count_rust_powertoys_settings_d_1_cd53d2d1bced67d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd53d2d1bced67d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd53d2d1bced67d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd53d2d1bced67d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd53d2d1bced67d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd53d2d1bced67d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd53d2d1bced67d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd53d2d1bced67d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd53d2d1bced67d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd53d2d1bced67d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd53d2d1bced67d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd53d2d1bced67d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd53d2d1bced67d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd53d2d1bced67d6)]
    fn reference_cd53d2d1bced67d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd53d2d1bced67d6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5210f08ef46742c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5210F08EF46742C1,
        GROUP_NAME,
        "count_dotnet_settings_d_1_19_5210f08ef46742c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5210f08ef46742c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5210f08ef46742c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5210f08ef46742c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5210f08ef46742c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5210f08ef46742c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5210f08ef46742c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5210f08ef46742c1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5210f08ef46742c1)]
    #[bench::space_run(args = (8usize), setup = setup_native_5210f08ef46742c1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5210f08ef46742c1)]
    #[bench::alternating(args = (10usize), setup = setup_native_5210f08ef46742c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5210f08ef46742c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5210f08ef46742c1)]
    fn native_5210f08ef46742c1(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5210f08ef46742c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5210f08ef46742c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5210F08EF46742C1,
        GROUP_NAME,
        "count_rust_settings_d_1_19_5210f08ef46742c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5210f08ef46742c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5210f08ef46742c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5210f08ef46742c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5210f08ef46742c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5210f08ef46742c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5210f08ef46742c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5210f08ef46742c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5210f08ef46742c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5210f08ef46742c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5210f08ef46742c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5210f08ef46742c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5210f08ef46742c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5210f08ef46742c1)]
    fn rust_5210f08ef46742c1(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5210f08ef46742c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5210f08ef46742c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5210F08EF46742C1,
        GROUP_NAME,
        "count_rust_settings_d_1_19_5210f08ef46742c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5210f08ef46742c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5210f08ef46742c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5210f08ef46742c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5210f08ef46742c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5210f08ef46742c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5210f08ef46742c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5210f08ef46742c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5210f08ef46742c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5210f08ef46742c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5210f08ef46742c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5210f08ef46742c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5210f08ef46742c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5210f08ef46742c1)]
    fn reference_5210f08ef46742c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5210f08ef46742c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b4ec8456c323f2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B4EC8456C323F2A,
        GROUP_NAME,
        "count_rust_copyright_copyright_1b4ec8456c323f2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b4ec8456c323f2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b4ec8456c323f2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b4ec8456c323f2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b4ec8456c323f2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b4ec8456c323f2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b4ec8456c323f2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b4ec8456c323f2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b4ec8456c323f2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b4ec8456c323f2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b4ec8456c323f2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b4ec8456c323f2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b4ec8456c323f2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b4ec8456c323f2a)]
    fn rust_1b4ec8456c323f2a(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b4ec8456c323f2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b4ec8456c323f2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B4EC8456C323F2A,
        GROUP_NAME,
        "count_rust_copyright_copyright_1b4ec8456c323f2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b4ec8456c323f2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b4ec8456c323f2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b4ec8456c323f2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b4ec8456c323f2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b4ec8456c323f2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b4ec8456c323f2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b4ec8456c323f2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b4ec8456c323f2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b4ec8456c323f2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b4ec8456c323f2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b4ec8456c323f2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b4ec8456c323f2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b4ec8456c323f2a)]
    fn reference_1b4ec8456c323f2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b4ec8456c323f2a"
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
                criterion::BenchmarkId::new(NATIVE_8464DA886F9D1E19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8464da886f9d1e19(regime);
                    bencher.iter(|| native_8464da886f9d1e19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8464DA886F9D1E19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8464da886f9d1e19(regime);
                    bencher.iter(|| rust_8464da886f9d1e19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8464DA886F9D1E19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8464da886f9d1e19(regime);
                    bencher.iter(|| reference_8464da886f9d1e19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_935A1943ED3E889D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_935a1943ed3e889d(regime);
                    bencher.iter(|| native_935a1943ed3e889d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_935A1943ED3E889D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_935a1943ed3e889d(regime);
                    bencher.iter(|| rust_935a1943ed3e889d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_935A1943ED3E889D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_935a1943ed3e889d(regime);
                    bencher.iter(|| reference_935a1943ed3e889d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFAD898F68202788.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afad898f68202788(regime);
                    bencher.iter(|| rust_afad898f68202788(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFAD898F68202788.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afad898f68202788(regime);
                    bencher.iter(|| reference_afad898f68202788(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA40A0675615148F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba40a0675615148f(regime);
                    bencher.iter(|| native_ba40a0675615148f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BA40A0675615148F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ba40a0675615148f(regime);
                    bencher.iter(|| rust_ba40a0675615148f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA40A0675615148F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba40a0675615148f(regime);
                    bencher.iter(|| reference_ba40a0675615148f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C69E8E812D8B177B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c69e8e812d8b177b(regime);
                    bencher.iter(|| rust_c69e8e812d8b177b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C69E8E812D8B177B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c69e8e812d8b177b(regime);
                    bencher.iter(|| reference_c69e8e812d8b177b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA19B02AFD5F4A95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca19b02afd5f4a95(regime);
                    bencher.iter(|| rust_ca19b02afd5f4a95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA19B02AFD5F4A95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca19b02afd5f4a95(regime);
                    bencher.iter(|| reference_ca19b02afd5f4a95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB433CA82422228B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb433ca82422228b(regime);
                    bencher.iter(|| rust_cb433ca82422228b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB433CA82422228B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb433ca82422228b(regime);
                    bencher.iter(|| reference_cb433ca82422228b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D59E01085322B5BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d59e01085322b5be(regime);
                    bencher.iter(|| rust_d59e01085322b5be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D59E01085322B5BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d59e01085322b5be(regime);
                    bencher.iter(|| reference_d59e01085322b5be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC5EEAA41F310A54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc5eeaa41f310a54(regime);
                    bencher.iter(|| native_dc5eeaa41f310a54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC5EEAA41F310A54.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc5eeaa41f310a54(regime);
                    bencher.iter(|| rust_dc5eeaa41f310a54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC5EEAA41F310A54.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc5eeaa41f310a54(regime);
                    bencher.iter(|| reference_dc5eeaa41f310a54(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4453F986DEDADC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4453f986dedadc5(regime);
                    bencher.iter(|| native_e4453f986dedadc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4453F986DEDADC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4453f986dedadc5(regime);
                    bencher.iter(|| rust_e4453f986dedadc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4453F986DEDADC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4453f986dedadc5(regime);
                    bencher.iter(|| reference_e4453f986dedadc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED4827D0F9E2D0DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed4827d0f9e2d0da(regime);
                    bencher.iter(|| native_ed4827d0f9e2d0da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED4827D0F9E2D0DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed4827d0f9e2d0da(regime);
                    bencher.iter(|| rust_ed4827d0f9e2d0da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED4827D0F9E2D0DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed4827d0f9e2d0da(regime);
                    bencher.iter(|| reference_ed4827d0f9e2d0da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F08967FBB5EA241D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f08967fbb5ea241d(regime);
                    bencher.iter(|| rust_f08967fbb5ea241d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F08967FBB5EA241D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f08967fbb5ea241d(regime);
                    bencher.iter(|| reference_f08967fbb5ea241d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF40DDCB99421216.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf40ddcb99421216(regime);
                    bencher.iter(|| native_cf40ddcb99421216(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF40DDCB99421216.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf40ddcb99421216(regime);
                    bencher.iter(|| rust_cf40ddcb99421216(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF40DDCB99421216.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf40ddcb99421216(regime);
                    bencher.iter(|| reference_cf40ddcb99421216(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95BC187F76C4753A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95bc187f76c4753a(regime);
                    bencher.iter(|| rust_95bc187f76c4753a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95BC187F76C4753A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95bc187f76c4753a(regime);
                    bencher.iter(|| reference_95bc187f76c4753a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E4EBAA0D8CB8243.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e4ebaa0d8cb8243(regime);
                    bencher.iter(|| rust_0e4ebaa0d8cb8243(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E4EBAA0D8CB8243.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e4ebaa0d8cb8243(regime);
                    bencher.iter(|| reference_0e4ebaa0d8cb8243(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_152C83EC51328037.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_152c83ec51328037(regime);
                    bencher.iter(|| rust_152c83ec51328037(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_152C83EC51328037.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_152c83ec51328037(regime);
                    bencher.iter(|| reference_152c83ec51328037(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_294E4C441C326211.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_294e4c441c326211(regime);
                    bencher.iter(|| rust_294e4c441c326211(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_294E4C441C326211.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_294e4c441c326211(regime);
                    bencher.iter(|| reference_294e4c441c326211(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73C210B607B4579E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73c210b607b4579e(regime);
                    bencher.iter(|| rust_73c210b607b4579e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73C210B607B4579E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73c210b607b4579e(regime);
                    bencher.iter(|| reference_73c210b607b4579e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E9A1B3D42C74361.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e9a1b3d42c74361(regime);
                    bencher.iter(|| rust_9e9a1b3d42c74361(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E9A1B3D42C74361.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e9a1b3d42c74361(regime);
                    bencher.iter(|| reference_9e9a1b3d42c74361(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7ECECBEEEBC428C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7ececbeeebc428c(regime);
                    bencher.iter(|| native_a7ececbeeebc428c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7ECECBEEEBC428C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7ececbeeebc428c(regime);
                    bencher.iter(|| rust_a7ececbeeebc428c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7ECECBEEEBC428C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7ececbeeebc428c(regime);
                    bencher.iter(|| reference_a7ececbeeebc428c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ACE8415A054855B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ace8415a054855b8(regime);
                    bencher.iter(|| native_ace8415a054855b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACE8415A054855B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ace8415a054855b8(regime);
                    bencher.iter(|| rust_ace8415a054855b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACE8415A054855B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ace8415a054855b8(regime);
                    bencher.iter(|| reference_ace8415a054855b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBD6A1A34414DE53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbd6a1a34414de53(regime);
                    bencher.iter(|| rust_bbd6a1a34414de53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBD6A1A34414DE53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbd6a1a34414de53(regime);
                    bencher.iter(|| reference_bbd6a1a34414de53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCFC8579E19E9028.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcfc8579e19e9028(regime);
                    bencher.iter(|| rust_bcfc8579e19e9028(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCFC8579E19E9028.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcfc8579e19e9028(regime);
                    bencher.iter(|| reference_bcfc8579e19e9028(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D332114652FA9B0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d332114652fa9b0f(regime);
                    bencher.iter(|| native_d332114652fa9b0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D332114652FA9B0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d332114652fa9b0f(regime);
                    bencher.iter(|| rust_d332114652fa9b0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D332114652FA9B0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d332114652fa9b0f(regime);
                    bencher.iter(|| reference_d332114652fa9b0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4CFABA680D42A9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4cfaba680d42a9f(regime);
                    bencher.iter(|| rust_e4cfaba680d42a9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4CFABA680D42A9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4cfaba680d42a9f(regime);
                    bencher.iter(|| reference_e4cfaba680d42a9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5D2B61C4CD5E2C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5d2b61c4cd5e2c4(regime);
                    bencher.iter(|| native_f5d2b61c4cd5e2c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5D2B61C4CD5E2C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5d2b61c4cd5e2c4(regime);
                    bencher.iter(|| rust_f5d2b61c4cd5e2c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5D2B61C4CD5E2C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5d2b61c4cd5e2c4(regime);
                    bencher.iter(|| reference_f5d2b61c4cd5e2c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B3C4E7FB3F73C4CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3c4e7fb3f73c4cb(regime);
                    bencher.iter(|| native_b3c4e7fb3f73c4cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3C4E7FB3F73C4CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3c4e7fb3f73c4cb(regime);
                    bencher.iter(|| rust_b3c4e7fb3f73c4cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3C4E7FB3F73C4CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3c4e7fb3f73c4cb(regime);
                    bencher.iter(|| reference_b3c4e7fb3f73c4cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55486FC7F64ABFC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55486fc7f64abfc1(regime);
                    bencher.iter(|| native_55486fc7f64abfc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55486FC7F64ABFC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55486fc7f64abfc1(regime);
                    bencher.iter(|| rust_55486fc7f64abfc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55486FC7F64ABFC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55486fc7f64abfc1(regime);
                    bencher.iter(|| reference_55486fc7f64abfc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_99AE9A4D2C6BC981.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_99ae9a4d2c6bc981(regime);
                    bencher.iter(|| native_99ae9a4d2c6bc981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99AE9A4D2C6BC981.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99ae9a4d2c6bc981(regime);
                    bencher.iter(|| rust_99ae9a4d2c6bc981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99AE9A4D2C6BC981.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99ae9a4d2c6bc981(regime);
                    bencher.iter(|| reference_99ae9a4d2c6bc981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD53D2D1BCED67D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd53d2d1bced67d6(regime);
                    bencher.iter(|| native_cd53d2d1bced67d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD53D2D1BCED67D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd53d2d1bced67d6(regime);
                    bencher.iter(|| rust_cd53d2d1bced67d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD53D2D1BCED67D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd53d2d1bced67d6(regime);
                    bencher.iter(|| reference_cd53d2d1bced67d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5210F08EF46742C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5210f08ef46742c1(regime);
                    bencher.iter(|| native_5210f08ef46742c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5210F08EF46742C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5210f08ef46742c1(regime);
                    bencher.iter(|| rust_5210f08ef46742c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5210F08EF46742C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5210f08ef46742c1(regime);
                    bencher.iter(|| reference_5210f08ef46742c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B4EC8456C323F2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b4ec8456c323f2a(regime);
                    bencher.iter(|| rust_1b4ec8456c323f2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B4EC8456C323F2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b4ec8456c323f2a(regime);
                    bencher.iter(|| reference_1b4ec8456c323f2a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_8464DA886F9D1E19 , RUST_8464DA886F9D1E19 , REFERENCE_8464DA886F9D1E19 , NATIVE_935A1943ED3E889D , RUST_935A1943ED3E889D , REFERENCE_935A1943ED3E889D , RUST_AFAD898F68202788 , REFERENCE_AFAD898F68202788 , NATIVE_BA40A0675615148F , RUST_BA40A0675615148F , REFERENCE_BA40A0675615148F , RUST_C69E8E812D8B177B , REFERENCE_C69E8E812D8B177B , RUST_CA19B02AFD5F4A95 , REFERENCE_CA19B02AFD5F4A95 , RUST_CB433CA82422228B , REFERENCE_CB433CA82422228B , RUST_D59E01085322B5BE , REFERENCE_D59E01085322B5BE , NATIVE_DC5EEAA41F310A54 , RUST_DC5EEAA41F310A54 , REFERENCE_DC5EEAA41F310A54 , NATIVE_E4453F986DEDADC5 , RUST_E4453F986DEDADC5 , REFERENCE_E4453F986DEDADC5 , NATIVE_ED4827D0F9E2D0DA , RUST_ED4827D0F9E2D0DA , REFERENCE_ED4827D0F9E2D0DA , RUST_F08967FBB5EA241D , REFERENCE_F08967FBB5EA241D , NATIVE_CF40DDCB99421216 , RUST_CF40DDCB99421216 , REFERENCE_CF40DDCB99421216 , RUST_95BC187F76C4753A , REFERENCE_95BC187F76C4753A , RUST_0E4EBAA0D8CB8243 , REFERENCE_0E4EBAA0D8CB8243 , RUST_152C83EC51328037 , REFERENCE_152C83EC51328037 , RUST_294E4C441C326211 , REFERENCE_294E4C441C326211 , RUST_73C210B607B4579E , REFERENCE_73C210B607B4579E , RUST_9E9A1B3D42C74361 , REFERENCE_9E9A1B3D42C74361 , NATIVE_A7ECECBEEEBC428C , RUST_A7ECECBEEEBC428C , REFERENCE_A7ECECBEEEBC428C , NATIVE_ACE8415A054855B8 , RUST_ACE8415A054855B8 , REFERENCE_ACE8415A054855B8 , RUST_BBD6A1A34414DE53 , REFERENCE_BBD6A1A34414DE53 , RUST_BCFC8579E19E9028 , REFERENCE_BCFC8579E19E9028 , NATIVE_D332114652FA9B0F , RUST_D332114652FA9B0F , REFERENCE_D332114652FA9B0F , RUST_E4CFABA680D42A9F , REFERENCE_E4CFABA680D42A9F , NATIVE_F5D2B61C4CD5E2C4 , RUST_F5D2B61C4CD5E2C4 , REFERENCE_F5D2B61C4CD5E2C4 , NATIVE_B3C4E7FB3F73C4CB , RUST_B3C4E7FB3F73C4CB , REFERENCE_B3C4E7FB3F73C4CB , NATIVE_55486FC7F64ABFC1 , RUST_55486FC7F64ABFC1 , REFERENCE_55486FC7F64ABFC1 , NATIVE_99AE9A4D2C6BC981 , RUST_99AE9A4D2C6BC981 , REFERENCE_99AE9A4D2C6BC981 , NATIVE_CD53D2D1BCED67D6 , RUST_CD53D2D1BCED67D6 , REFERENCE_CD53D2D1BCED67D6 , NATIVE_5210F08EF46742C1 , RUST_5210F08EF46742C1 , REFERENCE_5210F08EF46742C1 , RUST_1B4EC8456C323F2A , REFERENCE_1B4EC8456C323F2A] , } , } ,);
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
