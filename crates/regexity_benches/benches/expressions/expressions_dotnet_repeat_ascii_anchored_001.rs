//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_repeat_ascii_anchored_001";
regexity::regex!(Native0, "^[0-9a-zA-Z]{32}", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[0-9a-zA-Z]{32}", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[A-Z]{10}$", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[A-Z]{10}$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[a-z0-9]{24}$", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[a-z0-9]{24}$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[\\\\/]*", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[\\\\/]*", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[0-9A-Za-z_]*$", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[0-9A-Za-z_]*$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[0-9A-Za-z_-]*$", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[0-9A-Za-z_-]*$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[A-Za-z0-9-_.]*$", dialect = DotNet);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[A-Za-z0-9-_.]*$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[A-Za-z]*$", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[A-Za-z]*$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[a-zA-Z0-9_.]*$", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[a-zA-Z0-9_.]*$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[a-zA-Z0-9\\-\\._,|]{0,40}$", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[a-zA-Z0-9\\-\\._,|]{0,40}$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^#?([0-9a-fA-F])([0-9a-fA-F])([0-9a-fA-F])$",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^#?([0-9a-fA-F])([0-9a-fA-F])([0-9a-fA-F])$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^/?[a-zA-Z]:[\\\\/]", dialect = DotNet);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^/?[a-zA-Z]:[\\\\/]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^\\|?-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|?",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^\\|?-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|?",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^\\|?-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|?",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^\\|?-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|?",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^magnet:\\?xt=urn:btih:([a-f0-9]+)",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^magnet:\\?xt=urn:btih:([a-f0-9]+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^%(w*)%$", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^%(w*)%$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^@[A-Za-z0-9]+$", dialect = DotNet);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^@[A-Za-z0-9]+$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^az\\.[a-z]+$", dialect = DotNet);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^az\\.[a-z]+$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^https://github\\.com/[A-Za-z0-9-]+/?$",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^https://github\\.com/[A-Za-z0-9-]+/?$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^arraydd?d$", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^arraydd?d$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\b(H\\.?265)\\b", dialect = DotNet);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\b(H\\.?265)\\b", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\b(H\\.?264)\\b", dialect = DotNet);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\b(H\\.?264)\\b", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\b([a-f0-9]+)\\b", dialect = DotNet);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\b([a-f0-9]+)\\b", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\b([A-Z0-9_]+)_\\b", dialect = DotNet);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\b([A-Z0-9_]+)_\\b", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\b[A-Za-z0-9]{32,128}\\b", dialect = DotNet);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\b[A-Za-z0-9]{32,128}\\b", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\b[GTKP]?B\\b", dialect = DotNet);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\b[GTKP]?B\\b", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\b_([A-Z0-9]+)\\b", dialect = DotNet);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\b_([A-Z0-9]+)\\b", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\beyJ[A-Za-z0-9_-]{10,}\\.[A-Za-z0-9_-]{10,}\\.[A-Za-z0-9_-]{10,}\\b",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\beyJ[A-Za-z0-9_-]{10,}\\.[A-Za-z0-9_-]{10,}\\.[A-Za-z0-9_-]{10,}\\b",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[- ._]+$", dialect = DotNet);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[- ._]+$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\[[a-z0-9 ._-]+\\]$", dialect = DotNet);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\[[a-z0-9 ._-]+\\]$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "fsc(\\.exe)?$", dialect = DotNet);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "fsc(\\.exe)?$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
static ENTRIES: [support::Entry; 31usize] = [
    support::Entry {
        local: 0usize,
        index: 11124usize,
        id: "312d944c9f470694",
        pattern: "^[0-9a-zA-Z]{32}",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 11163usize,
        id: "a6235eea199b08c6",
        pattern: "^[A-Z]{10}$",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Main/CLIDatabaseLocator.cs",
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
        index: 11469usize,
        id: "addc64c948a4f18f",
        pattern: "^[a-z0-9]{24}$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 11245usize,
        id: "9fea58d2546b9eb0",
        pattern: "^[\\\\/]*",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-sdk-for-net/blob/7e3ea53d6440b00c236e568a6398be0ecbd9b932/sdk/core/Azure.Core.TestFramework/src/RecordedTestBase.cs",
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
        index: 11037usize,
        id: "08017e8a0c4ed07a",
        pattern: "^[0-9A-Za-z_]*$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/InternalUtilities/src/Diagnostics/KernelVerify.cs",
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
        index: 11036usize,
        id: "8885b81a5ad01505",
        pattern: "^[0-9A-Za-z_-]*$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/InternalUtilities/src/Diagnostics/KernelVerify.cs",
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
        index: 11172usize,
        id: "985422f8e9be8dbf",
        pattern: "^[A-Za-z0-9-_.]*$",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/singleshell/config/MshSnapinInfo.cs",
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
        index: 11191usize,
        id: "f14af1db4d1c3d47",
        pattern: "^[A-Za-z]*$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/aspnetcore/blob/d013315aeca63d9ade8a0e70f7d28b64582b6346/src/Http/Routing/src/Constraints/AlphaRouteConstraint.cs",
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
        index: 11535usize,
        id: "fb9ea4562fe76f8e",
        pattern: "^[a-zA-Z0-9_.]*$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/SemanticKernel.Core/TemplateEngine/Blocks/FunctionIdBlock.cs",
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
        index: 11510usize,
        id: "4cfa789b1d85fc27",
        pattern: "^[a-zA-Z0-9\\-\\._,|]{0,40}$",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/MediaBrowser.Controller/MediaEncoding/EncodingHelper.cs",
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
        index: 8684usize,
        id: "0c645617c9455308",
        pattern: "^#?([0-9a-fA-F])([0-9a-fA-F])([0-9a-fA-F])$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/colorPicker/ColorPickerUI/Controls/ColorPickerControl.xaml.cs",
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
        index: 10449usize,
        id: "d3214d023ed90ca8",
        pattern: "^/?[a-zA-Z]:[\\\\/]",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Utility/RelaxedUri.cs",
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
        index: 12335usize,
        id: "a7bec1c5c993c8cf",
        pattern: "^\\|?-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|?",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/RoslynAnalyzers/Microsoft.CodeAnalysis.Analyzers/Core/MetaAnalyzers/ReleaseTrackingHelper.cs",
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
        index: 12334usize,
        id: "481384d85c562967",
        pattern: "^\\|?-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|?",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/RoslynAnalyzers/Microsoft.CodeAnalysis.Analyzers/Core/MetaAnalyzers/ReleaseTrackingHelper.cs",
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
        index: 12710usize,
        id: "f681fccecf408625",
        pattern: "^magnet:\\?xt=urn:btih:([a-f0-9]+)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Indexers/TorrentPotato/TorrentPotatoParser.cs",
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
        index: 8708usize,
        id: "4cc74bbc6840e169",
        pattern: "^%(w*)%$",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/Paket/blob/21b88e5be90334b8cce3d364ca74965147fa6aff/src/Paket.Core/Versioning/PackageSources.fs",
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
        index: 10651usize,
        id: "12937f89ca78e082",
        pattern: "^@[A-Za-z0-9]+$",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs.Compiler/ExamplesMarkup.cs",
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
        index: 12390usize,
        id: "d28a1b7355277379",
        pattern: "^az\\.[a-z]+$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Accounts/Authentication/Utilities/PSNamingUtilities.cs",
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
        index: 12607usize,
        id: "b5ab3a51aad3bdeb",
        pattern: "^https://github\\.com/[A-Za-z0-9-]+/?$",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs/Utilities/MarkdownToHtml.cs",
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
        index: 12386usize,
        id: "b4b1bdef1aa4c8af",
        pattern: "^arraydd?d$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/fsharp/blob/c251d06dc38db89fa6df30b0b17a233e0ffe403d/src/Compiler/SyntaxTree/SyntaxTreeOps.fs",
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
        index: 7635usize,
        id: "5908a220184b8dde",
        pattern: "\\b(H\\.?265)\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AnimeBytes.cs",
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
        index: 7634usize,
        id: "cc2f9817cd6f4f1f",
        pattern: "\\b(H\\.?264)\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AnimeBytes.cs",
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
        index: 7655usize,
        id: "1772fb249470fa29",
        pattern: "\\b([a-f0-9]+)\\b",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/mono/tools/jitdiff/jitdiff.cs",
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
        index: 7650usize,
        id: "898bb24d75396f7f",
        pattern: "\\b([A-Z0-9_]+)_\\b",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/coreclr/ilasm/GrammarExtractor/Program.cs",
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
        index: 7826usize,
        id: "9e3dcd0e02bbdc7f",
        pattern: "\\b[A-Za-z0-9]{32,128}\\b",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/Microsoft.CmdPal.Common/Services/Sanitizer/TokenRuleProvider.cs",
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
        index: 7828usize,
        id: "720c90407a94ee04",
        pattern: "\\b[GTKP]?B\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Abstract/PublicBrazilianIndexerBase.cs",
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
        index: 7860usize,
        id: "88427cd7cf456f38",
        pattern: "\\b_([A-Z0-9]+)\\b",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/coreclr/ilasm/GrammarExtractor/Program.cs",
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
        index: 7908usize,
        id: "c768ae6be6b81f90",
        pattern: "\\beyJ[A-Za-z0-9_-]{10,}\\.[A-Za-z0-9_-]{10,}\\.[A-Za-z0-9_-]{10,}\\b",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/Microsoft.CmdPal.Common/Services/Sanitizer/TokenRuleProvider.cs",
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
        index: 5421usize,
        id: "1a8633b13b7092bc",
        pattern: "[- ._]+$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
        index: 7413usize,
        id: "5ff970f8fd114582",
        pattern: "\\[[a-z0-9 ._-]+\\]$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 13305usize,
        id: "2528772c7c4b7117",
        pattern: "fsc(\\.exe)?$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/fsharp/blob/c251d06dc38db89fa6df30b0b17a233e0ffe403d/src/Compiler/Legacy/LegacyHostedCompilerForTesting.fs",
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
];
mod measurements {
    use super::*;
    fn setup_rust_312d944c9f470694(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_312D944C9F470694,
        GROUP_NAME,
        "count_rust_0_9a_za_z_312d944c9f470694"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_312d944c9f470694)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_312d944c9f470694)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_312d944c9f470694)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_312d944c9f470694)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_312d944c9f470694)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_312d944c9f470694)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_312d944c9f470694)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_312d944c9f470694)]
    #[bench::space_run(args = (8usize), setup = setup_rust_312d944c9f470694)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_312d944c9f470694)]
    #[bench::alternating(args = (10usize), setup = setup_rust_312d944c9f470694)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_312d944c9f470694)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_312d944c9f470694)]
    fn rust_312d944c9f470694(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_312d944c9f470694"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_312d944c9f470694(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_312D944C9F470694,
        GROUP_NAME,
        "count_rust_0_9a_za_z_312d944c9f470694"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_312d944c9f470694)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_312d944c9f470694)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_312d944c9f470694)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_312d944c9f470694)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_312d944c9f470694)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_312d944c9f470694)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_312d944c9f470694)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_312d944c9f470694)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_312d944c9f470694)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_312d944c9f470694)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_312d944c9f470694)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_312d944c9f470694)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_312d944c9f470694)]
    fn reference_312d944c9f470694(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_312d944c9f470694"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a6235eea199b08c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A6235EEA199B08C6,
        GROUP_NAME,
        "count_dotnet_a_z_10_a6235eea199b08c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a6235eea199b08c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a6235eea199b08c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a6235eea199b08c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a6235eea199b08c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a6235eea199b08c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a6235eea199b08c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a6235eea199b08c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a6235eea199b08c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_a6235eea199b08c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a6235eea199b08c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_a6235eea199b08c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a6235eea199b08c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a6235eea199b08c6)]
    fn native_a6235eea199b08c6(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a6235eea199b08c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6235eea199b08c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6235EEA199B08C6,
        GROUP_NAME,
        "count_rust_a_z_10_a6235eea199b08c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6235eea199b08c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6235eea199b08c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6235eea199b08c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6235eea199b08c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6235eea199b08c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6235eea199b08c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6235eea199b08c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6235eea199b08c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6235eea199b08c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6235eea199b08c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6235eea199b08c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6235eea199b08c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6235eea199b08c6)]
    fn rust_a6235eea199b08c6(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6235eea199b08c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6235eea199b08c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6235EEA199B08C6,
        GROUP_NAME,
        "count_rust_a_z_10_a6235eea199b08c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6235eea199b08c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6235eea199b08c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6235eea199b08c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6235eea199b08c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6235eea199b08c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6235eea199b08c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6235eea199b08c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6235eea199b08c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6235eea199b08c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6235eea199b08c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6235eea199b08c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6235eea199b08c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6235eea199b08c6)]
    fn reference_a6235eea199b08c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6235eea199b08c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_addc64c948a4f18f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ADDC64C948A4F18F,
        GROUP_NAME,
        "count_dotnet_a_z0_9_24_addc64c948a4f18f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_addc64c948a4f18f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_addc64c948a4f18f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_addc64c948a4f18f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_addc64c948a4f18f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_addc64c948a4f18f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_addc64c948a4f18f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_addc64c948a4f18f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_addc64c948a4f18f)]
    #[bench::space_run(args = (8usize), setup = setup_native_addc64c948a4f18f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_addc64c948a4f18f)]
    #[bench::alternating(args = (10usize), setup = setup_native_addc64c948a4f18f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_addc64c948a4f18f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_addc64c948a4f18f)]
    fn native_addc64c948a4f18f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_addc64c948a4f18f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_addc64c948a4f18f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ADDC64C948A4F18F,
        GROUP_NAME,
        "count_rust_a_z0_9_24_addc64c948a4f18f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_addc64c948a4f18f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_addc64c948a4f18f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_addc64c948a4f18f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_addc64c948a4f18f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_addc64c948a4f18f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_addc64c948a4f18f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_addc64c948a4f18f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_addc64c948a4f18f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_addc64c948a4f18f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_addc64c948a4f18f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_addc64c948a4f18f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_addc64c948a4f18f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_addc64c948a4f18f)]
    fn rust_addc64c948a4f18f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_addc64c948a4f18f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_addc64c948a4f18f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADDC64C948A4F18F,
        GROUP_NAME,
        "count_rust_a_z0_9_24_addc64c948a4f18f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_addc64c948a4f18f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_addc64c948a4f18f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_addc64c948a4f18f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_addc64c948a4f18f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_addc64c948a4f18f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_addc64c948a4f18f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_addc64c948a4f18f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_addc64c948a4f18f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_addc64c948a4f18f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_addc64c948a4f18f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_addc64c948a4f18f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_addc64c948a4f18f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_addc64c948a4f18f)]
    fn reference_addc64c948a4f18f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_addc64c948a4f18f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9fea58d2546b9eb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FEA58D2546B9EB0,
        GROUP_NAME,
        "count_rust_pattern_9fea58d2546b9eb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9fea58d2546b9eb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9fea58d2546b9eb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9fea58d2546b9eb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9fea58d2546b9eb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9fea58d2546b9eb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9fea58d2546b9eb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9fea58d2546b9eb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9fea58d2546b9eb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9fea58d2546b9eb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9fea58d2546b9eb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9fea58d2546b9eb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9fea58d2546b9eb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9fea58d2546b9eb0)]
    fn rust_9fea58d2546b9eb0(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9fea58d2546b9eb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9fea58d2546b9eb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FEA58D2546B9EB0,
        GROUP_NAME,
        "count_rust_pattern_9fea58d2546b9eb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9fea58d2546b9eb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9fea58d2546b9eb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9fea58d2546b9eb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9fea58d2546b9eb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9fea58d2546b9eb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9fea58d2546b9eb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9fea58d2546b9eb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9fea58d2546b9eb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9fea58d2546b9eb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9fea58d2546b9eb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9fea58d2546b9eb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9fea58d2546b9eb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9fea58d2546b9eb0)]
    fn reference_9fea58d2546b9eb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9fea58d2546b9eb0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08017e8a0c4ed07a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08017E8A0C4ED07A,
        GROUP_NAME,
        "count_dotnet_0_9a_za_z_08017e8a0c4ed07a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08017e8a0c4ed07a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08017e8a0c4ed07a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08017e8a0c4ed07a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08017e8a0c4ed07a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08017e8a0c4ed07a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08017e8a0c4ed07a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08017e8a0c4ed07a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08017e8a0c4ed07a)]
    #[bench::space_run(args = (8usize), setup = setup_native_08017e8a0c4ed07a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08017e8a0c4ed07a)]
    #[bench::alternating(args = (10usize), setup = setup_native_08017e8a0c4ed07a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08017e8a0c4ed07a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08017e8a0c4ed07a)]
    fn native_08017e8a0c4ed07a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08017e8a0c4ed07a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08017e8a0c4ed07a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08017E8A0C4ED07A,
        GROUP_NAME,
        "count_rust_0_9a_za_z_08017e8a0c4ed07a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08017e8a0c4ed07a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08017e8a0c4ed07a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08017e8a0c4ed07a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08017e8a0c4ed07a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08017e8a0c4ed07a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08017e8a0c4ed07a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08017e8a0c4ed07a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08017e8a0c4ed07a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08017e8a0c4ed07a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08017e8a0c4ed07a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08017e8a0c4ed07a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08017e8a0c4ed07a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08017e8a0c4ed07a)]
    fn rust_08017e8a0c4ed07a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08017e8a0c4ed07a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08017e8a0c4ed07a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08017E8A0C4ED07A,
        GROUP_NAME,
        "count_rust_0_9a_za_z_08017e8a0c4ed07a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08017e8a0c4ed07a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08017e8a0c4ed07a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08017e8a0c4ed07a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08017e8a0c4ed07a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08017e8a0c4ed07a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08017e8a0c4ed07a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08017e8a0c4ed07a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08017e8a0c4ed07a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08017e8a0c4ed07a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08017e8a0c4ed07a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08017e8a0c4ed07a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08017e8a0c4ed07a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08017e8a0c4ed07a)]
    fn reference_08017e8a0c4ed07a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08017e8a0c4ed07a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8885b81a5ad01505(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8885B81A5AD01505,
        GROUP_NAME,
        "count_dotnet_0_9a_za_z_8885b81a5ad01505"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8885b81a5ad01505)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8885b81a5ad01505)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8885b81a5ad01505)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8885b81a5ad01505)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8885b81a5ad01505)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8885b81a5ad01505)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8885b81a5ad01505)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8885b81a5ad01505)]
    #[bench::space_run(args = (8usize), setup = setup_native_8885b81a5ad01505)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8885b81a5ad01505)]
    #[bench::alternating(args = (10usize), setup = setup_native_8885b81a5ad01505)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8885b81a5ad01505)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8885b81a5ad01505)]
    fn native_8885b81a5ad01505(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8885b81a5ad01505"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8885b81a5ad01505(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8885B81A5AD01505,
        GROUP_NAME,
        "count_rust_0_9a_za_z_8885b81a5ad01505"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8885b81a5ad01505)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8885b81a5ad01505)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8885b81a5ad01505)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8885b81a5ad01505)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8885b81a5ad01505)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8885b81a5ad01505)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8885b81a5ad01505)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8885b81a5ad01505)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8885b81a5ad01505)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8885b81a5ad01505)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8885b81a5ad01505)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8885b81a5ad01505)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8885b81a5ad01505)]
    fn rust_8885b81a5ad01505(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8885b81a5ad01505"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8885b81a5ad01505(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8885B81A5AD01505,
        GROUP_NAME,
        "count_rust_0_9a_za_z_8885b81a5ad01505"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8885b81a5ad01505)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8885b81a5ad01505)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8885b81a5ad01505)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8885b81a5ad01505)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8885b81a5ad01505)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8885b81a5ad01505)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8885b81a5ad01505)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8885b81a5ad01505)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8885b81a5ad01505)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8885b81a5ad01505)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8885b81a5ad01505)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8885b81a5ad01505)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8885b81a5ad01505)]
    fn reference_8885b81a5ad01505(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8885b81a5ad01505"
        );
        std::hint::black_box(result)
    }
    fn setup_native_985422f8e9be8dbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_985422F8E9BE8DBF,
        GROUP_NAME,
        "count_dotnet_a_za_z0_9_985422f8e9be8dbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_985422f8e9be8dbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_985422f8e9be8dbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_985422f8e9be8dbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_985422f8e9be8dbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_985422f8e9be8dbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_985422f8e9be8dbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_985422f8e9be8dbf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_985422f8e9be8dbf)]
    #[bench::space_run(args = (8usize), setup = setup_native_985422f8e9be8dbf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_985422f8e9be8dbf)]
    #[bench::alternating(args = (10usize), setup = setup_native_985422f8e9be8dbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_985422f8e9be8dbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_985422f8e9be8dbf)]
    fn native_985422f8e9be8dbf(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_985422f8e9be8dbf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_985422f8e9be8dbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_985422F8E9BE8DBF,
        GROUP_NAME,
        "count_rust_a_za_z0_9_985422f8e9be8dbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_985422f8e9be8dbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_985422f8e9be8dbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_985422f8e9be8dbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_985422f8e9be8dbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_985422f8e9be8dbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_985422f8e9be8dbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_985422f8e9be8dbf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_985422f8e9be8dbf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_985422f8e9be8dbf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_985422f8e9be8dbf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_985422f8e9be8dbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_985422f8e9be8dbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_985422f8e9be8dbf)]
    fn rust_985422f8e9be8dbf(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_985422f8e9be8dbf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_985422f8e9be8dbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_985422F8E9BE8DBF,
        GROUP_NAME,
        "count_rust_a_za_z0_9_985422f8e9be8dbf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_985422f8e9be8dbf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_985422f8e9be8dbf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_985422f8e9be8dbf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_985422f8e9be8dbf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_985422f8e9be8dbf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_985422f8e9be8dbf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_985422f8e9be8dbf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_985422f8e9be8dbf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_985422f8e9be8dbf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_985422f8e9be8dbf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_985422f8e9be8dbf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_985422f8e9be8dbf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_985422f8e9be8dbf)]
    fn reference_985422f8e9be8dbf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_985422f8e9be8dbf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f14af1db4d1c3d47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F14AF1DB4D1C3D47,
        GROUP_NAME,
        "count_dotnet_a_za_z_f14af1db4d1c3d47"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f14af1db4d1c3d47)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f14af1db4d1c3d47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f14af1db4d1c3d47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f14af1db4d1c3d47)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f14af1db4d1c3d47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f14af1db4d1c3d47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f14af1db4d1c3d47)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f14af1db4d1c3d47)]
    #[bench::space_run(args = (8usize), setup = setup_native_f14af1db4d1c3d47)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f14af1db4d1c3d47)]
    #[bench::alternating(args = (10usize), setup = setup_native_f14af1db4d1c3d47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f14af1db4d1c3d47)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f14af1db4d1c3d47)]
    fn native_f14af1db4d1c3d47(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f14af1db4d1c3d47"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f14af1db4d1c3d47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F14AF1DB4D1C3D47,
        GROUP_NAME,
        "count_rust_a_za_z_f14af1db4d1c3d47"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f14af1db4d1c3d47)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f14af1db4d1c3d47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f14af1db4d1c3d47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f14af1db4d1c3d47)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f14af1db4d1c3d47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f14af1db4d1c3d47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f14af1db4d1c3d47)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f14af1db4d1c3d47)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f14af1db4d1c3d47)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f14af1db4d1c3d47)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f14af1db4d1c3d47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f14af1db4d1c3d47)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f14af1db4d1c3d47)]
    fn rust_f14af1db4d1c3d47(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f14af1db4d1c3d47"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f14af1db4d1c3d47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F14AF1DB4D1C3D47,
        GROUP_NAME,
        "count_rust_a_za_z_f14af1db4d1c3d47"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f14af1db4d1c3d47)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f14af1db4d1c3d47)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f14af1db4d1c3d47)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f14af1db4d1c3d47)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f14af1db4d1c3d47)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f14af1db4d1c3d47)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f14af1db4d1c3d47)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f14af1db4d1c3d47)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f14af1db4d1c3d47)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f14af1db4d1c3d47)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f14af1db4d1c3d47)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f14af1db4d1c3d47)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f14af1db4d1c3d47)]
    fn reference_f14af1db4d1c3d47(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f14af1db4d1c3d47"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb9ea4562fe76f8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB9EA4562FE76F8E,
        GROUP_NAME,
        "count_dotnet_a_za_z0_9_fb9ea4562fe76f8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb9ea4562fe76f8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb9ea4562fe76f8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb9ea4562fe76f8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb9ea4562fe76f8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb9ea4562fe76f8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb9ea4562fe76f8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb9ea4562fe76f8e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb9ea4562fe76f8e)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb9ea4562fe76f8e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb9ea4562fe76f8e)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb9ea4562fe76f8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb9ea4562fe76f8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb9ea4562fe76f8e)]
    fn native_fb9ea4562fe76f8e(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb9ea4562fe76f8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb9ea4562fe76f8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB9EA4562FE76F8E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_fb9ea4562fe76f8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb9ea4562fe76f8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb9ea4562fe76f8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb9ea4562fe76f8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb9ea4562fe76f8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb9ea4562fe76f8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb9ea4562fe76f8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb9ea4562fe76f8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb9ea4562fe76f8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb9ea4562fe76f8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb9ea4562fe76f8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb9ea4562fe76f8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb9ea4562fe76f8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb9ea4562fe76f8e)]
    fn rust_fb9ea4562fe76f8e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb9ea4562fe76f8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb9ea4562fe76f8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB9EA4562FE76F8E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_fb9ea4562fe76f8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb9ea4562fe76f8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb9ea4562fe76f8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb9ea4562fe76f8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb9ea4562fe76f8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb9ea4562fe76f8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb9ea4562fe76f8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb9ea4562fe76f8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb9ea4562fe76f8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb9ea4562fe76f8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb9ea4562fe76f8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb9ea4562fe76f8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb9ea4562fe76f8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb9ea4562fe76f8e)]
    fn reference_fb9ea4562fe76f8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb9ea4562fe76f8e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4cfa789b1d85fc27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4CFA789B1D85FC27,
        GROUP_NAME,
        "count_dotnet_a_za_z0_9_4cfa789b1d85fc27"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4cfa789b1d85fc27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4cfa789b1d85fc27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4cfa789b1d85fc27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4cfa789b1d85fc27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4cfa789b1d85fc27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4cfa789b1d85fc27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4cfa789b1d85fc27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4cfa789b1d85fc27)]
    #[bench::space_run(args = (8usize), setup = setup_native_4cfa789b1d85fc27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4cfa789b1d85fc27)]
    #[bench::alternating(args = (10usize), setup = setup_native_4cfa789b1d85fc27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4cfa789b1d85fc27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4cfa789b1d85fc27)]
    fn native_4cfa789b1d85fc27(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4cfa789b1d85fc27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4cfa789b1d85fc27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4CFA789B1D85FC27,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4cfa789b1d85fc27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4cfa789b1d85fc27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4cfa789b1d85fc27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4cfa789b1d85fc27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4cfa789b1d85fc27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4cfa789b1d85fc27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4cfa789b1d85fc27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4cfa789b1d85fc27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4cfa789b1d85fc27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4cfa789b1d85fc27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4cfa789b1d85fc27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4cfa789b1d85fc27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4cfa789b1d85fc27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4cfa789b1d85fc27)]
    fn rust_4cfa789b1d85fc27(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4cfa789b1d85fc27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4cfa789b1d85fc27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CFA789B1D85FC27,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4cfa789b1d85fc27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4cfa789b1d85fc27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4cfa789b1d85fc27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4cfa789b1d85fc27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4cfa789b1d85fc27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4cfa789b1d85fc27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4cfa789b1d85fc27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4cfa789b1d85fc27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4cfa789b1d85fc27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4cfa789b1d85fc27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4cfa789b1d85fc27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4cfa789b1d85fc27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4cfa789b1d85fc27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4cfa789b1d85fc27)]
    fn reference_4cfa789b1d85fc27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4cfa789b1d85fc27"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c645617c9455308(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C645617C9455308,
        GROUP_NAME,
        "count_dotnet_0_9a_fa_f_0c645617c9455308"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c645617c9455308)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c645617c9455308)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c645617c9455308)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c645617c9455308)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c645617c9455308)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c645617c9455308)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c645617c9455308)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c645617c9455308)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c645617c9455308)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c645617c9455308)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c645617c9455308)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c645617c9455308)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c645617c9455308)]
    fn native_0c645617c9455308(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c645617c9455308"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c645617c9455308(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C645617C9455308,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_0c645617c9455308"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c645617c9455308)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c645617c9455308)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c645617c9455308)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c645617c9455308)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c645617c9455308)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c645617c9455308)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c645617c9455308)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c645617c9455308)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c645617c9455308)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c645617c9455308)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c645617c9455308)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c645617c9455308)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c645617c9455308)]
    fn rust_0c645617c9455308(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c645617c9455308"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c645617c9455308(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C645617C9455308,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_0c645617c9455308"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c645617c9455308)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c645617c9455308)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c645617c9455308)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c645617c9455308)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c645617c9455308)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c645617c9455308)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c645617c9455308)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c645617c9455308)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c645617c9455308)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c645617c9455308)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c645617c9455308)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c645617c9455308)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c645617c9455308)]
    fn reference_0c645617c9455308(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c645617c9455308"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3214d023ed90ca8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3214D023ED90CA8,
        GROUP_NAME,
        "count_rust_a_za_z_d3214d023ed90ca8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3214d023ed90ca8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3214d023ed90ca8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3214d023ed90ca8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3214d023ed90ca8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3214d023ed90ca8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3214d023ed90ca8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3214d023ed90ca8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3214d023ed90ca8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3214d023ed90ca8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3214d023ed90ca8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3214d023ed90ca8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3214d023ed90ca8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3214d023ed90ca8)]
    fn rust_d3214d023ed90ca8(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3214d023ed90ca8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3214d023ed90ca8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3214D023ED90CA8,
        GROUP_NAME,
        "count_rust_a_za_z_d3214d023ed90ca8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3214d023ed90ca8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3214d023ed90ca8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3214d023ed90ca8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3214d023ed90ca8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3214d023ed90ca8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3214d023ed90ca8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3214d023ed90ca8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3214d023ed90ca8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3214d023ed90ca8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3214d023ed90ca8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3214d023ed90ca8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3214d023ed90ca8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3214d023ed90ca8)]
    fn reference_d3214d023ed90ca8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3214d023ed90ca8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7bec1c5c993c8cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7BEC1C5C993C8CF,
        GROUP_NAME,
        "count_rust_3_3_3_3_a7bec1c5c993c8cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7bec1c5c993c8cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7bec1c5c993c8cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7bec1c5c993c8cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7bec1c5c993c8cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7bec1c5c993c8cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7bec1c5c993c8cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7bec1c5c993c8cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7bec1c5c993c8cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7bec1c5c993c8cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7bec1c5c993c8cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7bec1c5c993c8cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7bec1c5c993c8cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7bec1c5c993c8cf)]
    fn rust_a7bec1c5c993c8cf(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7bec1c5c993c8cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7bec1c5c993c8cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7BEC1C5C993C8CF,
        GROUP_NAME,
        "count_rust_3_3_3_3_a7bec1c5c993c8cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7bec1c5c993c8cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7bec1c5c993c8cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7bec1c5c993c8cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7bec1c5c993c8cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7bec1c5c993c8cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7bec1c5c993c8cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7bec1c5c993c8cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7bec1c5c993c8cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7bec1c5c993c8cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7bec1c5c993c8cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7bec1c5c993c8cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7bec1c5c993c8cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7bec1c5c993c8cf)]
    fn reference_a7bec1c5c993c8cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7bec1c5c993c8cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_481384d85c562967(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_481384D85C562967,
        GROUP_NAME,
        "count_rust_3_3_3_3_481384d85c562967"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_481384d85c562967)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_481384d85c562967)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_481384d85c562967)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_481384d85c562967)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_481384d85c562967)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_481384d85c562967)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_481384d85c562967)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_481384d85c562967)]
    #[bench::space_run(args = (8usize), setup = setup_rust_481384d85c562967)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_481384d85c562967)]
    #[bench::alternating(args = (10usize), setup = setup_rust_481384d85c562967)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_481384d85c562967)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_481384d85c562967)]
    fn rust_481384d85c562967(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_481384d85c562967"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_481384d85c562967(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_481384D85C562967,
        GROUP_NAME,
        "count_rust_3_3_3_3_481384d85c562967"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_481384d85c562967)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_481384d85c562967)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_481384d85c562967)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_481384d85c562967)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_481384d85c562967)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_481384d85c562967)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_481384d85c562967)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_481384d85c562967)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_481384d85c562967)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_481384d85c562967)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_481384d85c562967)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_481384d85c562967)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_481384d85c562967)]
    fn reference_481384d85c562967(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_481384d85c562967"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f681fccecf408625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F681FCCECF408625,
        GROUP_NAME,
        "count_dotnet_magnet_xt_urn_btih_f681fccecf408625"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f681fccecf408625)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f681fccecf408625)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f681fccecf408625)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f681fccecf408625)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f681fccecf408625)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f681fccecf408625)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f681fccecf408625)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f681fccecf408625)]
    #[bench::space_run(args = (8usize), setup = setup_native_f681fccecf408625)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f681fccecf408625)]
    #[bench::alternating(args = (10usize), setup = setup_native_f681fccecf408625)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f681fccecf408625)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f681fccecf408625)]
    fn native_f681fccecf408625(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f681fccecf408625"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f681fccecf408625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F681FCCECF408625,
        GROUP_NAME,
        "count_rust_magnet_xt_urn_btih_f681fccecf408625"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f681fccecf408625)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f681fccecf408625)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f681fccecf408625)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f681fccecf408625)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f681fccecf408625)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f681fccecf408625)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f681fccecf408625)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f681fccecf408625)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f681fccecf408625)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f681fccecf408625)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f681fccecf408625)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f681fccecf408625)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f681fccecf408625)]
    fn rust_f681fccecf408625(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f681fccecf408625"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f681fccecf408625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F681FCCECF408625,
        GROUP_NAME,
        "count_rust_magnet_xt_urn_btih_f681fccecf408625"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f681fccecf408625)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f681fccecf408625)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f681fccecf408625)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f681fccecf408625)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f681fccecf408625)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f681fccecf408625)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f681fccecf408625)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f681fccecf408625)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f681fccecf408625)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f681fccecf408625)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f681fccecf408625)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f681fccecf408625)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f681fccecf408625)]
    fn reference_f681fccecf408625(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f681fccecf408625"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4cc74bbc6840e169(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_4CC74BBC6840E169, GROUP_NAME, "count_dotnet_w_4cc74bbc6840e169")]
    #[bench::empty(args = (0usize), setup = setup_native_4cc74bbc6840e169)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4cc74bbc6840e169)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4cc74bbc6840e169)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4cc74bbc6840e169)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4cc74bbc6840e169)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4cc74bbc6840e169)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4cc74bbc6840e169)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4cc74bbc6840e169)]
    #[bench::space_run(args = (8usize), setup = setup_native_4cc74bbc6840e169)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4cc74bbc6840e169)]
    #[bench::alternating(args = (10usize), setup = setup_native_4cc74bbc6840e169)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4cc74bbc6840e169)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4cc74bbc6840e169)]
    fn native_4cc74bbc6840e169(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4cc74bbc6840e169"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4cc74bbc6840e169(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4CC74BBC6840E169, GROUP_NAME, "count_rust_w_4cc74bbc6840e169")]
    #[bench::empty(args = (0usize), setup = setup_rust_4cc74bbc6840e169)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4cc74bbc6840e169)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4cc74bbc6840e169)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4cc74bbc6840e169)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4cc74bbc6840e169)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4cc74bbc6840e169)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4cc74bbc6840e169)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4cc74bbc6840e169)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4cc74bbc6840e169)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4cc74bbc6840e169)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4cc74bbc6840e169)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4cc74bbc6840e169)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4cc74bbc6840e169)]
    fn rust_4cc74bbc6840e169(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4cc74bbc6840e169"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4cc74bbc6840e169(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CC74BBC6840E169,
        GROUP_NAME,
        "count_rust_w_4cc74bbc6840e169"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4cc74bbc6840e169)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4cc74bbc6840e169)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4cc74bbc6840e169)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4cc74bbc6840e169)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4cc74bbc6840e169)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4cc74bbc6840e169)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4cc74bbc6840e169)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4cc74bbc6840e169)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4cc74bbc6840e169)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4cc74bbc6840e169)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4cc74bbc6840e169)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4cc74bbc6840e169)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4cc74bbc6840e169)]
    fn reference_4cc74bbc6840e169(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4cc74bbc6840e169"
        );
        std::hint::black_box(result)
    }
    fn setup_native_12937f89ca78e082(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_12937F89CA78E082,
        GROUP_NAME,
        "count_dotnet_a_za_z0_9_12937f89ca78e082"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_12937f89ca78e082)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_12937f89ca78e082)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_12937f89ca78e082)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_12937f89ca78e082)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_12937f89ca78e082)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_12937f89ca78e082)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_12937f89ca78e082)]
    #[bench::zero_run(args = (7usize), setup = setup_native_12937f89ca78e082)]
    #[bench::space_run(args = (8usize), setup = setup_native_12937f89ca78e082)]
    #[bench::newline_run(args = (9usize), setup = setup_native_12937f89ca78e082)]
    #[bench::alternating(args = (10usize), setup = setup_native_12937f89ca78e082)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_12937f89ca78e082)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_12937f89ca78e082)]
    fn native_12937f89ca78e082(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_12937f89ca78e082"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12937f89ca78e082(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_12937F89CA78E082,
        GROUP_NAME,
        "count_rust_a_za_z0_9_12937f89ca78e082"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_12937f89ca78e082)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12937f89ca78e082)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12937f89ca78e082)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12937f89ca78e082)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12937f89ca78e082)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12937f89ca78e082)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12937f89ca78e082)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12937f89ca78e082)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12937f89ca78e082)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12937f89ca78e082)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12937f89ca78e082)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12937f89ca78e082)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12937f89ca78e082)]
    fn rust_12937f89ca78e082(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12937f89ca78e082"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12937f89ca78e082(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12937F89CA78E082,
        GROUP_NAME,
        "count_rust_a_za_z0_9_12937f89ca78e082"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12937f89ca78e082)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12937f89ca78e082)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12937f89ca78e082)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12937f89ca78e082)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12937f89ca78e082)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12937f89ca78e082)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12937f89ca78e082)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12937f89ca78e082)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12937f89ca78e082)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12937f89ca78e082)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12937f89ca78e082)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12937f89ca78e082)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12937f89ca78e082)]
    fn reference_12937f89ca78e082(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12937f89ca78e082"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d28a1b7355277379(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D28A1B7355277379,
        GROUP_NAME,
        "count_dotnet_az_a_z_d28a1b7355277379"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d28a1b7355277379)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d28a1b7355277379)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d28a1b7355277379)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d28a1b7355277379)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d28a1b7355277379)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d28a1b7355277379)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d28a1b7355277379)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d28a1b7355277379)]
    #[bench::space_run(args = (8usize), setup = setup_native_d28a1b7355277379)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d28a1b7355277379)]
    #[bench::alternating(args = (10usize), setup = setup_native_d28a1b7355277379)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d28a1b7355277379)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d28a1b7355277379)]
    fn native_d28a1b7355277379(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d28a1b7355277379"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d28a1b7355277379(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D28A1B7355277379,
        GROUP_NAME,
        "count_rust_az_a_z_d28a1b7355277379"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d28a1b7355277379)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d28a1b7355277379)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d28a1b7355277379)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d28a1b7355277379)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d28a1b7355277379)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d28a1b7355277379)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d28a1b7355277379)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d28a1b7355277379)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d28a1b7355277379)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d28a1b7355277379)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d28a1b7355277379)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d28a1b7355277379)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d28a1b7355277379)]
    fn rust_d28a1b7355277379(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d28a1b7355277379"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d28a1b7355277379(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D28A1B7355277379,
        GROUP_NAME,
        "count_rust_az_a_z_d28a1b7355277379"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d28a1b7355277379)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d28a1b7355277379)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d28a1b7355277379)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d28a1b7355277379)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d28a1b7355277379)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d28a1b7355277379)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d28a1b7355277379)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d28a1b7355277379)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d28a1b7355277379)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d28a1b7355277379)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d28a1b7355277379)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d28a1b7355277379)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d28a1b7355277379)]
    fn reference_d28a1b7355277379(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d28a1b7355277379"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5ab3a51aad3bdeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5AB3A51AAD3BDEB,
        GROUP_NAME,
        "count_dotnet_https_github_com_a_b5ab3a51aad3bdeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5ab3a51aad3bdeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5ab3a51aad3bdeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5ab3a51aad3bdeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5ab3a51aad3bdeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5ab3a51aad3bdeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5ab3a51aad3bdeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5ab3a51aad3bdeb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5ab3a51aad3bdeb)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5ab3a51aad3bdeb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5ab3a51aad3bdeb)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5ab3a51aad3bdeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5ab3a51aad3bdeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5ab3a51aad3bdeb)]
    fn native_b5ab3a51aad3bdeb(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5ab3a51aad3bdeb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5ab3a51aad3bdeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5AB3A51AAD3BDEB,
        GROUP_NAME,
        "count_rust_https_github_com_a_b5ab3a51aad3bdeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5ab3a51aad3bdeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5ab3a51aad3bdeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5ab3a51aad3bdeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5ab3a51aad3bdeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5ab3a51aad3bdeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5ab3a51aad3bdeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5ab3a51aad3bdeb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5ab3a51aad3bdeb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5ab3a51aad3bdeb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5ab3a51aad3bdeb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5ab3a51aad3bdeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5ab3a51aad3bdeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5ab3a51aad3bdeb)]
    fn rust_b5ab3a51aad3bdeb(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5ab3a51aad3bdeb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5ab3a51aad3bdeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5AB3A51AAD3BDEB,
        GROUP_NAME,
        "count_rust_https_github_com_a_b5ab3a51aad3bdeb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5ab3a51aad3bdeb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5ab3a51aad3bdeb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5ab3a51aad3bdeb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5ab3a51aad3bdeb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5ab3a51aad3bdeb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5ab3a51aad3bdeb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5ab3a51aad3bdeb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5ab3a51aad3bdeb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5ab3a51aad3bdeb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5ab3a51aad3bdeb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5ab3a51aad3bdeb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5ab3a51aad3bdeb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5ab3a51aad3bdeb)]
    fn reference_b5ab3a51aad3bdeb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5ab3a51aad3bdeb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b4b1bdef1aa4c8af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B4B1BDEF1AA4C8AF,
        GROUP_NAME,
        "count_dotnet_arraydd_d_b4b1bdef1aa4c8af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b4b1bdef1aa4c8af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b4b1bdef1aa4c8af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b4b1bdef1aa4c8af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b4b1bdef1aa4c8af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b4b1bdef1aa4c8af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b4b1bdef1aa4c8af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b4b1bdef1aa4c8af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b4b1bdef1aa4c8af)]
    #[bench::space_run(args = (8usize), setup = setup_native_b4b1bdef1aa4c8af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b4b1bdef1aa4c8af)]
    #[bench::alternating(args = (10usize), setup = setup_native_b4b1bdef1aa4c8af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b4b1bdef1aa4c8af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b4b1bdef1aa4c8af)]
    fn native_b4b1bdef1aa4c8af(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b4b1bdef1aa4c8af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4b1bdef1aa4c8af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4B1BDEF1AA4C8AF,
        GROUP_NAME,
        "count_rust_arraydd_d_b4b1bdef1aa4c8af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4b1bdef1aa4c8af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4b1bdef1aa4c8af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4b1bdef1aa4c8af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4b1bdef1aa4c8af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4b1bdef1aa4c8af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4b1bdef1aa4c8af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4b1bdef1aa4c8af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4b1bdef1aa4c8af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4b1bdef1aa4c8af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4b1bdef1aa4c8af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4b1bdef1aa4c8af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4b1bdef1aa4c8af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4b1bdef1aa4c8af)]
    fn rust_b4b1bdef1aa4c8af(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4b1bdef1aa4c8af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4b1bdef1aa4c8af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4B1BDEF1AA4C8AF,
        GROUP_NAME,
        "count_rust_arraydd_d_b4b1bdef1aa4c8af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4b1bdef1aa4c8af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4b1bdef1aa4c8af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4b1bdef1aa4c8af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4b1bdef1aa4c8af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4b1bdef1aa4c8af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4b1bdef1aa4c8af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4b1bdef1aa4c8af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4b1bdef1aa4c8af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4b1bdef1aa4c8af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4b1bdef1aa4c8af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4b1bdef1aa4c8af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4b1bdef1aa4c8af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4b1bdef1aa4c8af)]
    fn reference_b4b1bdef1aa4c8af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4b1bdef1aa4c8af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5908a220184b8dde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5908A220184B8DDE,
        GROUP_NAME,
        "count_dotnet_b_h_265_b_5908a220184b8dde"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5908a220184b8dde)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5908a220184b8dde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5908a220184b8dde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5908a220184b8dde)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5908a220184b8dde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5908a220184b8dde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5908a220184b8dde)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5908a220184b8dde)]
    #[bench::space_run(args = (8usize), setup = setup_native_5908a220184b8dde)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5908a220184b8dde)]
    #[bench::alternating(args = (10usize), setup = setup_native_5908a220184b8dde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5908a220184b8dde)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5908a220184b8dde)]
    fn native_5908a220184b8dde(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5908a220184b8dde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5908a220184b8dde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5908A220184B8DDE,
        GROUP_NAME,
        "count_rust_b_h_265_b_5908a220184b8dde"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5908a220184b8dde)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5908a220184b8dde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5908a220184b8dde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5908a220184b8dde)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5908a220184b8dde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5908a220184b8dde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5908a220184b8dde)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5908a220184b8dde)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5908a220184b8dde)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5908a220184b8dde)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5908a220184b8dde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5908a220184b8dde)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5908a220184b8dde)]
    fn rust_5908a220184b8dde(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5908a220184b8dde"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5908a220184b8dde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5908A220184B8DDE,
        GROUP_NAME,
        "count_rust_b_h_265_b_5908a220184b8dde"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5908a220184b8dde)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5908a220184b8dde)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5908a220184b8dde)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5908a220184b8dde)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5908a220184b8dde)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5908a220184b8dde)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5908a220184b8dde)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5908a220184b8dde)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5908a220184b8dde)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5908a220184b8dde)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5908a220184b8dde)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5908a220184b8dde)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5908a220184b8dde)]
    fn reference_5908a220184b8dde(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5908a220184b8dde"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc2f9817cd6f4f1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC2F9817CD6F4F1F,
        GROUP_NAME,
        "count_dotnet_b_h_264_b_cc2f9817cd6f4f1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc2f9817cd6f4f1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc2f9817cd6f4f1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc2f9817cd6f4f1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc2f9817cd6f4f1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc2f9817cd6f4f1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc2f9817cd6f4f1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc2f9817cd6f4f1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc2f9817cd6f4f1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc2f9817cd6f4f1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc2f9817cd6f4f1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc2f9817cd6f4f1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc2f9817cd6f4f1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc2f9817cd6f4f1f)]
    fn native_cc2f9817cd6f4f1f(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc2f9817cd6f4f1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc2f9817cd6f4f1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC2F9817CD6F4F1F,
        GROUP_NAME,
        "count_rust_b_h_264_b_cc2f9817cd6f4f1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc2f9817cd6f4f1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc2f9817cd6f4f1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc2f9817cd6f4f1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc2f9817cd6f4f1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc2f9817cd6f4f1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc2f9817cd6f4f1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc2f9817cd6f4f1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc2f9817cd6f4f1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc2f9817cd6f4f1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc2f9817cd6f4f1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc2f9817cd6f4f1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc2f9817cd6f4f1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc2f9817cd6f4f1f)]
    fn rust_cc2f9817cd6f4f1f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc2f9817cd6f4f1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc2f9817cd6f4f1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC2F9817CD6F4F1F,
        GROUP_NAME,
        "count_rust_b_h_264_b_cc2f9817cd6f4f1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc2f9817cd6f4f1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc2f9817cd6f4f1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc2f9817cd6f4f1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc2f9817cd6f4f1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc2f9817cd6f4f1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc2f9817cd6f4f1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc2f9817cd6f4f1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc2f9817cd6f4f1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc2f9817cd6f4f1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc2f9817cd6f4f1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc2f9817cd6f4f1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc2f9817cd6f4f1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc2f9817cd6f4f1f)]
    fn reference_cc2f9817cd6f4f1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc2f9817cd6f4f1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1772fb249470fa29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1772FB249470FA29,
        GROUP_NAME,
        "count_dotnet_b_a_f0_9_1772fb249470fa29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1772fb249470fa29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1772fb249470fa29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1772fb249470fa29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1772fb249470fa29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1772fb249470fa29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1772fb249470fa29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1772fb249470fa29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1772fb249470fa29)]
    #[bench::space_run(args = (8usize), setup = setup_native_1772fb249470fa29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1772fb249470fa29)]
    #[bench::alternating(args = (10usize), setup = setup_native_1772fb249470fa29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1772fb249470fa29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1772fb249470fa29)]
    fn native_1772fb249470fa29(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1772fb249470fa29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1772fb249470fa29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1772FB249470FA29,
        GROUP_NAME,
        "count_rust_b_a_f0_9_1772fb249470fa29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1772fb249470fa29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1772fb249470fa29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1772fb249470fa29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1772fb249470fa29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1772fb249470fa29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1772fb249470fa29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1772fb249470fa29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1772fb249470fa29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1772fb249470fa29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1772fb249470fa29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1772fb249470fa29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1772fb249470fa29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1772fb249470fa29)]
    fn rust_1772fb249470fa29(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1772fb249470fa29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1772fb249470fa29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1772FB249470FA29,
        GROUP_NAME,
        "count_rust_b_a_f0_9_1772fb249470fa29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1772fb249470fa29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1772fb249470fa29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1772fb249470fa29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1772fb249470fa29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1772fb249470fa29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1772fb249470fa29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1772fb249470fa29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1772fb249470fa29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1772fb249470fa29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1772fb249470fa29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1772fb249470fa29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1772fb249470fa29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1772fb249470fa29)]
    fn reference_1772fb249470fa29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1772fb249470fa29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_898bb24d75396f7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_898BB24D75396F7F,
        GROUP_NAME,
        "count_dotnet_b_a_z0_9_898bb24d75396f7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_898bb24d75396f7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_898bb24d75396f7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_898bb24d75396f7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_898bb24d75396f7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_898bb24d75396f7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_898bb24d75396f7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_898bb24d75396f7f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_898bb24d75396f7f)]
    #[bench::space_run(args = (8usize), setup = setup_native_898bb24d75396f7f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_898bb24d75396f7f)]
    #[bench::alternating(args = (10usize), setup = setup_native_898bb24d75396f7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_898bb24d75396f7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_898bb24d75396f7f)]
    fn native_898bb24d75396f7f(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_898bb24d75396f7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_898bb24d75396f7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_898BB24D75396F7F,
        GROUP_NAME,
        "count_rust_b_a_z0_9_898bb24d75396f7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_898bb24d75396f7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_898bb24d75396f7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_898bb24d75396f7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_898bb24d75396f7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_898bb24d75396f7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_898bb24d75396f7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_898bb24d75396f7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_898bb24d75396f7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_898bb24d75396f7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_898bb24d75396f7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_898bb24d75396f7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_898bb24d75396f7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_898bb24d75396f7f)]
    fn rust_898bb24d75396f7f(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_898bb24d75396f7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_898bb24d75396f7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_898BB24D75396F7F,
        GROUP_NAME,
        "count_rust_b_a_z0_9_898bb24d75396f7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_898bb24d75396f7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_898bb24d75396f7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_898bb24d75396f7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_898bb24d75396f7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_898bb24d75396f7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_898bb24d75396f7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_898bb24d75396f7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_898bb24d75396f7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_898bb24d75396f7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_898bb24d75396f7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_898bb24d75396f7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_898bb24d75396f7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_898bb24d75396f7f)]
    fn reference_898bb24d75396f7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_898bb24d75396f7f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9e3dcd0e02bbdc7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9E3DCD0E02BBDC7F,
        GROUP_NAME,
        "count_dotnet_b_a_za_z0_9e3dcd0e02bbdc7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9e3dcd0e02bbdc7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9e3dcd0e02bbdc7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9e3dcd0e02bbdc7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9e3dcd0e02bbdc7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9e3dcd0e02bbdc7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9e3dcd0e02bbdc7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9e3dcd0e02bbdc7f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9e3dcd0e02bbdc7f)]
    #[bench::space_run(args = (8usize), setup = setup_native_9e3dcd0e02bbdc7f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9e3dcd0e02bbdc7f)]
    #[bench::alternating(args = (10usize), setup = setup_native_9e3dcd0e02bbdc7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9e3dcd0e02bbdc7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9e3dcd0e02bbdc7f)]
    fn native_9e3dcd0e02bbdc7f(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9e3dcd0e02bbdc7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e3dcd0e02bbdc7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E3DCD0E02BBDC7F,
        GROUP_NAME,
        "count_rust_b_a_za_z0_9e3dcd0e02bbdc7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e3dcd0e02bbdc7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e3dcd0e02bbdc7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e3dcd0e02bbdc7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e3dcd0e02bbdc7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e3dcd0e02bbdc7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e3dcd0e02bbdc7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e3dcd0e02bbdc7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e3dcd0e02bbdc7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e3dcd0e02bbdc7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e3dcd0e02bbdc7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e3dcd0e02bbdc7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e3dcd0e02bbdc7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e3dcd0e02bbdc7f)]
    fn rust_9e3dcd0e02bbdc7f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e3dcd0e02bbdc7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e3dcd0e02bbdc7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E3DCD0E02BBDC7F,
        GROUP_NAME,
        "count_rust_b_a_za_z0_9e3dcd0e02bbdc7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e3dcd0e02bbdc7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e3dcd0e02bbdc7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e3dcd0e02bbdc7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e3dcd0e02bbdc7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e3dcd0e02bbdc7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e3dcd0e02bbdc7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e3dcd0e02bbdc7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e3dcd0e02bbdc7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e3dcd0e02bbdc7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e3dcd0e02bbdc7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e3dcd0e02bbdc7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e3dcd0e02bbdc7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e3dcd0e02bbdc7f)]
    fn reference_9e3dcd0e02bbdc7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e3dcd0e02bbdc7f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_720c90407a94ee04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_720C90407A94EE04,
        GROUP_NAME,
        "count_dotnet_b_gtkp_b_b_720c90407a94ee04"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_720c90407a94ee04)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_720c90407a94ee04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_720c90407a94ee04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_720c90407a94ee04)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_720c90407a94ee04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_720c90407a94ee04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_720c90407a94ee04)]
    #[bench::zero_run(args = (7usize), setup = setup_native_720c90407a94ee04)]
    #[bench::space_run(args = (8usize), setup = setup_native_720c90407a94ee04)]
    #[bench::newline_run(args = (9usize), setup = setup_native_720c90407a94ee04)]
    #[bench::alternating(args = (10usize), setup = setup_native_720c90407a94ee04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_720c90407a94ee04)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_720c90407a94ee04)]
    fn native_720c90407a94ee04(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_720c90407a94ee04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_720c90407a94ee04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_720C90407A94EE04,
        GROUP_NAME,
        "count_rust_b_gtkp_b_b_720c90407a94ee04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_720c90407a94ee04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_720c90407a94ee04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_720c90407a94ee04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_720c90407a94ee04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_720c90407a94ee04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_720c90407a94ee04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_720c90407a94ee04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_720c90407a94ee04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_720c90407a94ee04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_720c90407a94ee04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_720c90407a94ee04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_720c90407a94ee04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_720c90407a94ee04)]
    fn rust_720c90407a94ee04(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_720c90407a94ee04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_720c90407a94ee04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_720C90407A94EE04,
        GROUP_NAME,
        "count_rust_b_gtkp_b_b_720c90407a94ee04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_720c90407a94ee04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_720c90407a94ee04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_720c90407a94ee04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_720c90407a94ee04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_720c90407a94ee04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_720c90407a94ee04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_720c90407a94ee04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_720c90407a94ee04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_720c90407a94ee04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_720c90407a94ee04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_720c90407a94ee04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_720c90407a94ee04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_720c90407a94ee04)]
    fn reference_720c90407a94ee04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_720c90407a94ee04"
        );
        std::hint::black_box(result)
    }
    fn setup_native_88427cd7cf456f38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_88427CD7CF456F38,
        GROUP_NAME,
        "count_dotnet_b_a_z0_9_88427cd7cf456f38"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_88427cd7cf456f38)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_88427cd7cf456f38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_88427cd7cf456f38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_88427cd7cf456f38)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_88427cd7cf456f38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_88427cd7cf456f38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_88427cd7cf456f38)]
    #[bench::zero_run(args = (7usize), setup = setup_native_88427cd7cf456f38)]
    #[bench::space_run(args = (8usize), setup = setup_native_88427cd7cf456f38)]
    #[bench::newline_run(args = (9usize), setup = setup_native_88427cd7cf456f38)]
    #[bench::alternating(args = (10usize), setup = setup_native_88427cd7cf456f38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_88427cd7cf456f38)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_88427cd7cf456f38)]
    fn native_88427cd7cf456f38(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_88427cd7cf456f38"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88427cd7cf456f38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88427CD7CF456F38,
        GROUP_NAME,
        "count_rust_b_a_z0_9_88427cd7cf456f38"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88427cd7cf456f38)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88427cd7cf456f38)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88427cd7cf456f38)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88427cd7cf456f38)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88427cd7cf456f38)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88427cd7cf456f38)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88427cd7cf456f38)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88427cd7cf456f38)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88427cd7cf456f38)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88427cd7cf456f38)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88427cd7cf456f38)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88427cd7cf456f38)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88427cd7cf456f38)]
    fn rust_88427cd7cf456f38(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88427cd7cf456f38"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88427cd7cf456f38(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88427CD7CF456F38,
        GROUP_NAME,
        "count_rust_b_a_z0_9_88427cd7cf456f38"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88427cd7cf456f38)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88427cd7cf456f38)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88427cd7cf456f38)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88427cd7cf456f38)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88427cd7cf456f38)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88427cd7cf456f38)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88427cd7cf456f38)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88427cd7cf456f38)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88427cd7cf456f38)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88427cd7cf456f38)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88427cd7cf456f38)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88427cd7cf456f38)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88427cd7cf456f38)]
    fn reference_88427cd7cf456f38(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88427cd7cf456f38"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c768ae6be6b81f90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C768AE6BE6B81F90,
        GROUP_NAME,
        "count_dotnet_beyj_a_za_z0_c768ae6be6b81f90"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c768ae6be6b81f90)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c768ae6be6b81f90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c768ae6be6b81f90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c768ae6be6b81f90)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c768ae6be6b81f90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c768ae6be6b81f90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c768ae6be6b81f90)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c768ae6be6b81f90)]
    #[bench::space_run(args = (8usize), setup = setup_native_c768ae6be6b81f90)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c768ae6be6b81f90)]
    #[bench::alternating(args = (10usize), setup = setup_native_c768ae6be6b81f90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c768ae6be6b81f90)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c768ae6be6b81f90)]
    fn native_c768ae6be6b81f90(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c768ae6be6b81f90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c768ae6be6b81f90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C768AE6BE6B81F90,
        GROUP_NAME,
        "count_rust_beyj_a_za_z0_c768ae6be6b81f90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c768ae6be6b81f90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c768ae6be6b81f90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c768ae6be6b81f90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c768ae6be6b81f90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c768ae6be6b81f90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c768ae6be6b81f90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c768ae6be6b81f90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c768ae6be6b81f90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c768ae6be6b81f90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c768ae6be6b81f90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c768ae6be6b81f90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c768ae6be6b81f90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c768ae6be6b81f90)]
    fn rust_c768ae6be6b81f90(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c768ae6be6b81f90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c768ae6be6b81f90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C768AE6BE6B81F90,
        GROUP_NAME,
        "count_rust_beyj_a_za_z0_c768ae6be6b81f90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c768ae6be6b81f90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c768ae6be6b81f90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c768ae6be6b81f90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c768ae6be6b81f90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c768ae6be6b81f90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c768ae6be6b81f90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c768ae6be6b81f90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c768ae6be6b81f90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c768ae6be6b81f90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c768ae6be6b81f90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c768ae6be6b81f90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c768ae6be6b81f90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c768ae6be6b81f90)]
    fn reference_c768ae6be6b81f90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c768ae6be6b81f90"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a8633b13b7092bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A8633B13B7092BC,
        GROUP_NAME,
        "count_dotnet_pattern_1a8633b13b7092bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a8633b13b7092bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a8633b13b7092bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a8633b13b7092bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a8633b13b7092bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a8633b13b7092bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a8633b13b7092bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a8633b13b7092bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a8633b13b7092bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a8633b13b7092bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a8633b13b7092bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a8633b13b7092bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a8633b13b7092bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a8633b13b7092bc)]
    fn native_1a8633b13b7092bc(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a8633b13b7092bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a8633b13b7092bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A8633B13B7092BC,
        GROUP_NAME,
        "count_rust_pattern_1a8633b13b7092bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a8633b13b7092bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a8633b13b7092bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a8633b13b7092bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a8633b13b7092bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a8633b13b7092bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a8633b13b7092bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a8633b13b7092bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a8633b13b7092bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a8633b13b7092bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a8633b13b7092bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a8633b13b7092bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a8633b13b7092bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a8633b13b7092bc)]
    fn rust_1a8633b13b7092bc(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a8633b13b7092bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a8633b13b7092bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A8633B13B7092BC,
        GROUP_NAME,
        "count_rust_pattern_1a8633b13b7092bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a8633b13b7092bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a8633b13b7092bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a8633b13b7092bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a8633b13b7092bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a8633b13b7092bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a8633b13b7092bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a8633b13b7092bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a8633b13b7092bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a8633b13b7092bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a8633b13b7092bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a8633b13b7092bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a8633b13b7092bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a8633b13b7092bc)]
    fn reference_1a8633b13b7092bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a8633b13b7092bc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ff970f8fd114582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5FF970F8FD114582,
        GROUP_NAME,
        "count_dotnet_a_z0_9_5ff970f8fd114582"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ff970f8fd114582)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ff970f8fd114582)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ff970f8fd114582)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ff970f8fd114582)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ff970f8fd114582)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ff970f8fd114582)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ff970f8fd114582)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ff970f8fd114582)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ff970f8fd114582)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ff970f8fd114582)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ff970f8fd114582)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ff970f8fd114582)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ff970f8fd114582)]
    fn native_5ff970f8fd114582(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ff970f8fd114582"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ff970f8fd114582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5FF970F8FD114582,
        GROUP_NAME,
        "count_rust_a_z0_9_5ff970f8fd114582"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ff970f8fd114582)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ff970f8fd114582)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ff970f8fd114582)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ff970f8fd114582)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ff970f8fd114582)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ff970f8fd114582)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ff970f8fd114582)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ff970f8fd114582)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ff970f8fd114582)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ff970f8fd114582)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ff970f8fd114582)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ff970f8fd114582)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ff970f8fd114582)]
    fn rust_5ff970f8fd114582(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ff970f8fd114582"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ff970f8fd114582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FF970F8FD114582,
        GROUP_NAME,
        "count_rust_a_z0_9_5ff970f8fd114582"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ff970f8fd114582)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ff970f8fd114582)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ff970f8fd114582)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ff970f8fd114582)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ff970f8fd114582)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ff970f8fd114582)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ff970f8fd114582)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ff970f8fd114582)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ff970f8fd114582)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ff970f8fd114582)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ff970f8fd114582)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ff970f8fd114582)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ff970f8fd114582)]
    fn reference_5ff970f8fd114582(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ff970f8fd114582"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2528772c7c4b7117(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2528772C7C4B7117,
        GROUP_NAME,
        "count_dotnet_fsc_exe_2528772c7c4b7117"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2528772c7c4b7117)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2528772c7c4b7117)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2528772c7c4b7117)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2528772c7c4b7117)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2528772c7c4b7117)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2528772c7c4b7117)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2528772c7c4b7117)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2528772c7c4b7117)]
    #[bench::space_run(args = (8usize), setup = setup_native_2528772c7c4b7117)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2528772c7c4b7117)]
    #[bench::alternating(args = (10usize), setup = setup_native_2528772c7c4b7117)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2528772c7c4b7117)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2528772c7c4b7117)]
    fn native_2528772c7c4b7117(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2528772c7c4b7117"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2528772c7c4b7117(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2528772C7C4B7117,
        GROUP_NAME,
        "count_rust_fsc_exe_2528772c7c4b7117"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2528772c7c4b7117)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2528772c7c4b7117)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2528772c7c4b7117)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2528772c7c4b7117)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2528772c7c4b7117)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2528772c7c4b7117)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2528772c7c4b7117)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2528772c7c4b7117)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2528772c7c4b7117)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2528772c7c4b7117)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2528772c7c4b7117)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2528772c7c4b7117)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2528772c7c4b7117)]
    fn rust_2528772c7c4b7117(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2528772c7c4b7117"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2528772c7c4b7117(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2528772C7C4B7117,
        GROUP_NAME,
        "count_rust_fsc_exe_2528772c7c4b7117"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2528772c7c4b7117)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2528772c7c4b7117)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2528772c7c4b7117)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2528772c7c4b7117)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2528772c7c4b7117)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2528772c7c4b7117)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2528772c7c4b7117)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2528772c7c4b7117)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2528772c7c4b7117)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2528772c7c4b7117)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2528772c7c4b7117)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2528772c7c4b7117)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2528772c7c4b7117)]
    fn reference_2528772c7c4b7117(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2528772c7c4b7117"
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
                criterion::BenchmarkId::new(RUST_312D944C9F470694.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_312d944c9f470694(regime);
                    bencher.iter(|| rust_312d944c9f470694(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_312D944C9F470694.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_312d944c9f470694(regime);
                    bencher.iter(|| reference_312d944c9f470694(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A6235EEA199B08C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a6235eea199b08c6(regime);
                    bencher.iter(|| native_a6235eea199b08c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6235EEA199B08C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6235eea199b08c6(regime);
                    bencher.iter(|| rust_a6235eea199b08c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6235EEA199B08C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6235eea199b08c6(regime);
                    bencher.iter(|| reference_a6235eea199b08c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ADDC64C948A4F18F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_addc64c948a4f18f(regime);
                    bencher.iter(|| native_addc64c948a4f18f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADDC64C948A4F18F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_addc64c948a4f18f(regime);
                    bencher.iter(|| rust_addc64c948a4f18f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADDC64C948A4F18F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_addc64c948a4f18f(regime);
                    bencher.iter(|| reference_addc64c948a4f18f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FEA58D2546B9EB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9fea58d2546b9eb0(regime);
                    bencher.iter(|| rust_9fea58d2546b9eb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FEA58D2546B9EB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9fea58d2546b9eb0(regime);
                    bencher.iter(|| reference_9fea58d2546b9eb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08017E8A0C4ED07A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08017e8a0c4ed07a(regime);
                    bencher.iter(|| native_08017e8a0c4ed07a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08017E8A0C4ED07A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08017e8a0c4ed07a(regime);
                    bencher.iter(|| rust_08017e8a0c4ed07a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08017E8A0C4ED07A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08017e8a0c4ed07a(regime);
                    bencher.iter(|| reference_08017e8a0c4ed07a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8885B81A5AD01505.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8885b81a5ad01505(regime);
                    bencher.iter(|| native_8885b81a5ad01505(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8885B81A5AD01505.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8885b81a5ad01505(regime);
                    bencher.iter(|| rust_8885b81a5ad01505(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8885B81A5AD01505.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8885b81a5ad01505(regime);
                    bencher.iter(|| reference_8885b81a5ad01505(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_985422F8E9BE8DBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_985422f8e9be8dbf(regime);
                    bencher.iter(|| native_985422f8e9be8dbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_985422F8E9BE8DBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_985422f8e9be8dbf(regime);
                    bencher.iter(|| rust_985422f8e9be8dbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_985422F8E9BE8DBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_985422f8e9be8dbf(regime);
                    bencher.iter(|| reference_985422f8e9be8dbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F14AF1DB4D1C3D47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f14af1db4d1c3d47(regime);
                    bencher.iter(|| native_f14af1db4d1c3d47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F14AF1DB4D1C3D47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f14af1db4d1c3d47(regime);
                    bencher.iter(|| rust_f14af1db4d1c3d47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F14AF1DB4D1C3D47.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f14af1db4d1c3d47(regime);
                    bencher.iter(|| reference_f14af1db4d1c3d47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB9EA4562FE76F8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb9ea4562fe76f8e(regime);
                    bencher.iter(|| native_fb9ea4562fe76f8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB9EA4562FE76F8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb9ea4562fe76f8e(regime);
                    bencher.iter(|| rust_fb9ea4562fe76f8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB9EA4562FE76F8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb9ea4562fe76f8e(regime);
                    bencher.iter(|| reference_fb9ea4562fe76f8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4CFA789B1D85FC27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4cfa789b1d85fc27(regime);
                    bencher.iter(|| native_4cfa789b1d85fc27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CFA789B1D85FC27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4cfa789b1d85fc27(regime);
                    bencher.iter(|| rust_4cfa789b1d85fc27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CFA789B1D85FC27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4cfa789b1d85fc27(regime);
                    bencher.iter(|| reference_4cfa789b1d85fc27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C645617C9455308.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c645617c9455308(regime);
                    bencher.iter(|| native_0c645617c9455308(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C645617C9455308.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c645617c9455308(regime);
                    bencher.iter(|| rust_0c645617c9455308(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C645617C9455308.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c645617c9455308(regime);
                    bencher.iter(|| reference_0c645617c9455308(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3214D023ED90CA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3214d023ed90ca8(regime);
                    bencher.iter(|| rust_d3214d023ed90ca8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3214D023ED90CA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3214d023ed90ca8(regime);
                    bencher.iter(|| reference_d3214d023ed90ca8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7BEC1C5C993C8CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7bec1c5c993c8cf(regime);
                    bencher.iter(|| rust_a7bec1c5c993c8cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7BEC1C5C993C8CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7bec1c5c993c8cf(regime);
                    bencher.iter(|| reference_a7bec1c5c993c8cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_481384D85C562967.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_481384d85c562967(regime);
                    bencher.iter(|| rust_481384d85c562967(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_481384D85C562967.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_481384d85c562967(regime);
                    bencher.iter(|| reference_481384d85c562967(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F681FCCECF408625.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f681fccecf408625(regime);
                    bencher.iter(|| native_f681fccecf408625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F681FCCECF408625.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f681fccecf408625(regime);
                    bencher.iter(|| rust_f681fccecf408625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F681FCCECF408625.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f681fccecf408625(regime);
                    bencher.iter(|| reference_f681fccecf408625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4CC74BBC6840E169.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4cc74bbc6840e169(regime);
                    bencher.iter(|| native_4cc74bbc6840e169(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CC74BBC6840E169.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4cc74bbc6840e169(regime);
                    bencher.iter(|| rust_4cc74bbc6840e169(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CC74BBC6840E169.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4cc74bbc6840e169(regime);
                    bencher.iter(|| reference_4cc74bbc6840e169(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_12937F89CA78E082.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_12937f89ca78e082(regime);
                    bencher.iter(|| native_12937f89ca78e082(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12937F89CA78E082.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12937f89ca78e082(regime);
                    bencher.iter(|| rust_12937f89ca78e082(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12937F89CA78E082.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12937f89ca78e082(regime);
                    bencher.iter(|| reference_12937f89ca78e082(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D28A1B7355277379.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d28a1b7355277379(regime);
                    bencher.iter(|| native_d28a1b7355277379(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D28A1B7355277379.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d28a1b7355277379(regime);
                    bencher.iter(|| rust_d28a1b7355277379(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D28A1B7355277379.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d28a1b7355277379(regime);
                    bencher.iter(|| reference_d28a1b7355277379(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5AB3A51AAD3BDEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5ab3a51aad3bdeb(regime);
                    bencher.iter(|| native_b5ab3a51aad3bdeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5AB3A51AAD3BDEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5ab3a51aad3bdeb(regime);
                    bencher.iter(|| rust_b5ab3a51aad3bdeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5AB3A51AAD3BDEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5ab3a51aad3bdeb(regime);
                    bencher.iter(|| reference_b5ab3a51aad3bdeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B4B1BDEF1AA4C8AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b4b1bdef1aa4c8af(regime);
                    bencher.iter(|| native_b4b1bdef1aa4c8af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4B1BDEF1AA4C8AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4b1bdef1aa4c8af(regime);
                    bencher.iter(|| rust_b4b1bdef1aa4c8af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4B1BDEF1AA4C8AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4b1bdef1aa4c8af(regime);
                    bencher.iter(|| reference_b4b1bdef1aa4c8af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5908A220184B8DDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5908a220184b8dde(regime);
                    bencher.iter(|| native_5908a220184b8dde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5908A220184B8DDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5908a220184b8dde(regime);
                    bencher.iter(|| rust_5908a220184b8dde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5908A220184B8DDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5908a220184b8dde(regime);
                    bencher.iter(|| reference_5908a220184b8dde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC2F9817CD6F4F1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc2f9817cd6f4f1f(regime);
                    bencher.iter(|| native_cc2f9817cd6f4f1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC2F9817CD6F4F1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc2f9817cd6f4f1f(regime);
                    bencher.iter(|| rust_cc2f9817cd6f4f1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC2F9817CD6F4F1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc2f9817cd6f4f1f(regime);
                    bencher.iter(|| reference_cc2f9817cd6f4f1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1772FB249470FA29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1772fb249470fa29(regime);
                    bencher.iter(|| native_1772fb249470fa29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1772FB249470FA29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1772fb249470fa29(regime);
                    bencher.iter(|| rust_1772fb249470fa29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1772FB249470FA29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1772fb249470fa29(regime);
                    bencher.iter(|| reference_1772fb249470fa29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_898BB24D75396F7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_898bb24d75396f7f(regime);
                    bencher.iter(|| native_898bb24d75396f7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_898BB24D75396F7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_898bb24d75396f7f(regime);
                    bencher.iter(|| rust_898bb24d75396f7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_898BB24D75396F7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_898bb24d75396f7f(regime);
                    bencher.iter(|| reference_898bb24d75396f7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9E3DCD0E02BBDC7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9e3dcd0e02bbdc7f(regime);
                    bencher.iter(|| native_9e3dcd0e02bbdc7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E3DCD0E02BBDC7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e3dcd0e02bbdc7f(regime);
                    bencher.iter(|| rust_9e3dcd0e02bbdc7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E3DCD0E02BBDC7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e3dcd0e02bbdc7f(regime);
                    bencher.iter(|| reference_9e3dcd0e02bbdc7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_720C90407A94EE04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_720c90407a94ee04(regime);
                    bencher.iter(|| native_720c90407a94ee04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_720C90407A94EE04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_720c90407a94ee04(regime);
                    bencher.iter(|| rust_720c90407a94ee04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_720C90407A94EE04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_720c90407a94ee04(regime);
                    bencher.iter(|| reference_720c90407a94ee04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_88427CD7CF456F38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_88427cd7cf456f38(regime);
                    bencher.iter(|| native_88427cd7cf456f38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88427CD7CF456F38.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88427cd7cf456f38(regime);
                    bencher.iter(|| rust_88427cd7cf456f38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88427CD7CF456F38.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88427cd7cf456f38(regime);
                    bencher.iter(|| reference_88427cd7cf456f38(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C768AE6BE6B81F90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c768ae6be6b81f90(regime);
                    bencher.iter(|| native_c768ae6be6b81f90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C768AE6BE6B81F90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c768ae6be6b81f90(regime);
                    bencher.iter(|| rust_c768ae6be6b81f90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C768AE6BE6B81F90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c768ae6be6b81f90(regime);
                    bencher.iter(|| reference_c768ae6be6b81f90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A8633B13B7092BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a8633b13b7092bc(regime);
                    bencher.iter(|| native_1a8633b13b7092bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A8633B13B7092BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a8633b13b7092bc(regime);
                    bencher.iter(|| rust_1a8633b13b7092bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A8633B13B7092BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a8633b13b7092bc(regime);
                    bencher.iter(|| reference_1a8633b13b7092bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5FF970F8FD114582.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ff970f8fd114582(regime);
                    bencher.iter(|| native_5ff970f8fd114582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5FF970F8FD114582.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ff970f8fd114582(regime);
                    bencher.iter(|| rust_5ff970f8fd114582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FF970F8FD114582.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ff970f8fd114582(regime);
                    bencher.iter(|| reference_5ff970f8fd114582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2528772C7C4B7117.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2528772c7c4b7117(regime);
                    bencher.iter(|| native_2528772c7c4b7117(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2528772C7C4B7117.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2528772c7c4b7117(regime);
                    bencher.iter(|| rust_2528772c7c4b7117(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2528772C7C4B7117.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2528772c7c4b7117(regime);
                    bencher.iter(|| reference_2528772c7c4b7117(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_312D944C9F470694 , REFERENCE_312D944C9F470694 , NATIVE_A6235EEA199B08C6 , RUST_A6235EEA199B08C6 , REFERENCE_A6235EEA199B08C6 , NATIVE_ADDC64C948A4F18F , RUST_ADDC64C948A4F18F , REFERENCE_ADDC64C948A4F18F , RUST_9FEA58D2546B9EB0 , REFERENCE_9FEA58D2546B9EB0 , NATIVE_08017E8A0C4ED07A , RUST_08017E8A0C4ED07A , REFERENCE_08017E8A0C4ED07A , NATIVE_8885B81A5AD01505 , RUST_8885B81A5AD01505 , REFERENCE_8885B81A5AD01505 , NATIVE_985422F8E9BE8DBF , RUST_985422F8E9BE8DBF , REFERENCE_985422F8E9BE8DBF , NATIVE_F14AF1DB4D1C3D47 , RUST_F14AF1DB4D1C3D47 , REFERENCE_F14AF1DB4D1C3D47 , NATIVE_FB9EA4562FE76F8E , RUST_FB9EA4562FE76F8E , REFERENCE_FB9EA4562FE76F8E , NATIVE_4CFA789B1D85FC27 , RUST_4CFA789B1D85FC27 , REFERENCE_4CFA789B1D85FC27 , NATIVE_0C645617C9455308 , RUST_0C645617C9455308 , REFERENCE_0C645617C9455308 , RUST_D3214D023ED90CA8 , REFERENCE_D3214D023ED90CA8 , RUST_A7BEC1C5C993C8CF , REFERENCE_A7BEC1C5C993C8CF , RUST_481384D85C562967 , REFERENCE_481384D85C562967 , NATIVE_F681FCCECF408625 , RUST_F681FCCECF408625 , REFERENCE_F681FCCECF408625 , NATIVE_4CC74BBC6840E169 , RUST_4CC74BBC6840E169 , REFERENCE_4CC74BBC6840E169 , NATIVE_12937F89CA78E082 , RUST_12937F89CA78E082 , REFERENCE_12937F89CA78E082 , NATIVE_D28A1B7355277379 , RUST_D28A1B7355277379 , REFERENCE_D28A1B7355277379 , NATIVE_B5AB3A51AAD3BDEB , RUST_B5AB3A51AAD3BDEB , REFERENCE_B5AB3A51AAD3BDEB , NATIVE_B4B1BDEF1AA4C8AF , RUST_B4B1BDEF1AA4C8AF , REFERENCE_B4B1BDEF1AA4C8AF , NATIVE_5908A220184B8DDE , RUST_5908A220184B8DDE , REFERENCE_5908A220184B8DDE , NATIVE_CC2F9817CD6F4F1F , RUST_CC2F9817CD6F4F1F , REFERENCE_CC2F9817CD6F4F1F , NATIVE_1772FB249470FA29 , RUST_1772FB249470FA29 , REFERENCE_1772FB249470FA29 , NATIVE_898BB24D75396F7F , RUST_898BB24D75396F7F , REFERENCE_898BB24D75396F7F , NATIVE_9E3DCD0E02BBDC7F , RUST_9E3DCD0E02BBDC7F , REFERENCE_9E3DCD0E02BBDC7F , NATIVE_720C90407A94EE04 , RUST_720C90407A94EE04 , REFERENCE_720C90407A94EE04 , NATIVE_88427CD7CF456F38 , RUST_88427CD7CF456F38 , REFERENCE_88427CD7CF456F38 , NATIVE_C768AE6BE6B81F90 , RUST_C768AE6BE6B81F90 , REFERENCE_C768AE6BE6B81F90 , NATIVE_1A8633B13B7092BC , RUST_1A8633B13B7092BC , REFERENCE_1A8633B13B7092BC , NATIVE_5FF970F8FD114582 , RUST_5FF970F8FD114582 , REFERENCE_5FF970F8FD114582 , NATIVE_2528772C7C4B7117 , RUST_2528772C7C4B7117 , REFERENCE_2528772C7C4B7117] , } , } ,);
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
