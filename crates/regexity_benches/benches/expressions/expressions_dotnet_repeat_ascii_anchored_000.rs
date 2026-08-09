//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_repeat_ascii_anchored_000";
regexity::regex!(Native0, "([a-z_][-a-z0-9._]*)$", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([a-z_][-a-z0-9._]*)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([ ]+([0-9]{4}))$", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([ ]+([0-9]{4}))$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(\\\\+)$", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(\\\\+)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(I{2,})$", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(I{2,})$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^((?<who>[augo]{0,3})(?<op>\\+|\\-)(?<mode>[rwx]{1,3}))$",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^((?<who>[augo]{0,3})(?<op>\\+|\\-)(?<mode>[rwx]{1,3}))$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^([a-z][a-z0-9+\\-.]*):", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^([a-z][a-z0-9+\\-.]*):", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^(?<name>[a-zA-Z]+)(?<number>d*)$",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(?<name>[a-zA-Z]+)(?<number>d*)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^(?<name>[a-zA-Z]+)", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(?<name>[a-zA-Z]+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^([A-Za-z0-9-_]+)$", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^([A-Za-z0-9-_]+)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(?<LINE>[0-9]*)$", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(?<LINE>[0-9]*)$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(?<LINE>[0-9]*)-(?<ENDLINE>[0-9]*)$",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(?<LINE>[0-9]*)-(?<ENDLINE>[0-9]*)$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(?<LINE>[0-9]*),(?<COLUMN>[0-9]*)$",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(?<LINE>[0-9]*),(?<COLUMN>[0-9]*)$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(?<LINE>[0-9]*),(?<COLUMN>[0-9]*)-(?<ENDCOLUMN>[0-9]*)$",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(?<LINE>[0-9]*),(?<COLUMN>[0-9]*)-(?<ENDCOLUMN>[0-9]*)$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(?<LINE>[0-9]*),(?<COLUMN>[0-9]*),(?<ENDLINE>[0-9]*),(?<ENDCOLUMN>[0-9]*)$",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(?<LINE>[0-9]*),(?<COLUMN>[0-9]*),(?<ENDLINE>[0-9]*),(?<ENDCOLUMN>[0-9]*)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^[A-Z][A-Za-z0-9]+[.][A-Za-z][A-Za-z0-9]+$",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^[A-Z][A-Za-z0-9]+[.][A-Za-z][A-Za-z0-9]+$",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[A-Za-z][A-Za-z0-9]{2,62}$", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[A-Za-z][A-Za-z0-9]{2,62}$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^[A-Za-z][-A-Za-z0-9]{4,48}[A-Za-z0-9]$",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^[A-Za-z][-A-Za-z0-9]{4,48}[A-Za-z0-9]$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[A-Za-z][A-Za-z0-9_./-]*$", dialect = DotNet);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[A-Za-z][A-Za-z0-9_./-]*$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^[a-zA-Z0-9][a-zA-Z0-9\\-_]*[a-zA-Z0-9]$",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^[a-zA-Z0-9][a-zA-Z0-9\\-_]*[a-zA-Z0-9]$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[a-z0-9][a-z0-9\\-]{0,62}$", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[a-z0-9][a-z0-9\\-]{0,62}$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[0-9a-zA-Z-_.:/]+$", dialect = DotNet);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[0-9a-zA-Z-_.:/]+$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[a-zA-Z0-9\\.\\-]+$", dialect = DotNet);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[a-zA-Z0-9\\.\\-]+$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[a-zA-Z0-9\\.\\-/]+$", dialect = DotNet);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[a-zA-Z0-9\\.\\-/]+$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[-_a-z0-9.]+$", dialect = DotNet);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[-_a-z0-9.]+$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[0-9a-f]+\\.[0-9]+$", dialect = DotNet);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[0-9a-f]+\\.[0-9]+$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\*{2,}/?$", dialect = DotNet);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\*{2,}/?$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^-{3,}\\|-{3,}\\|-{3,}\\|-{3,}", dialect = DotNet);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^-{3,}\\|-{3,}\\|-{3,}\\|-{3,}", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|-{3,}",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|-{3,}",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[0-9a-zA-Z]{26}", dialect = DotNet);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[0-9a-zA-Z]{26}", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^[0-9a-zA-Z]{24}", dialect = DotNet);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^[0-9a-zA-Z]{24}", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[0-9a-zA-Z]{39}", dialect = DotNet);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[0-9a-zA-Z]{39}", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^[0-9a-zA-Z]{30}", dialect = DotNet);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^[0-9a-zA-Z]{30}", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2574usize,
        id: "d683bc802145ab4f",
        pattern: "([a-z_][-a-z0-9._]*)$",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/Microsoft.WSMan.Management/WsManHelper.cs",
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
        index: 2278usize,
        id: "8bcb3a89576c58fc",
        pattern: "([ ]+([0-9]{4}))$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/DivxTotal.cs",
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
        index: 2699usize,
        id: "5567439de4cca9d9",
        pattern: "(\\\\+)$",
        engine: ".NET Regex",
        url: "https://github.com/NuGet/NuGet.Client/blob/baf40afdc54efdcf4a0541dc6bbedc91ad52d5eb/src/NuGet.Clients/NuGet.CommandLine/MsBuildUtility.cs",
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
        index: 1989usize,
        id: "63a48c2556c78ded",
        pattern: "(I{2,})$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AnimeBytes.cs",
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
        index: 8788usize,
        id: "2c697f85ed3095ce",
        pattern: "^((?<who>[augo]{0,3})(?<op>\\+|\\-)(?<mode>[rwx]{1,3}))$",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/ReleaseBuilder/EnvHelper.cs",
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
        index: 9868usize,
        id: "c2f883d3d0a27d06",
        pattern: "^([a-z][a-z0-9+\\-.]*):",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/launcher/Plugins/Microsoft.Plugin.Uri/UriHelper/ExtendedUriParser.cs",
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
        index: 9363usize,
        id: "810be41769d356b0",
        pattern: "^(?<name>[a-zA-Z]+)(?<number>d*)$",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/legacy/FakeLib/SemVerHelper.fs",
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
        index: 9361usize,
        id: "5e00b6216c60682b",
        pattern: "^(?<name>[a-zA-Z]+)",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/app/Fake.Core.SemVer/SemVer.fs",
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
        index: 9705usize,
        id: "faa50d11f0f0d1db",
        pattern: "^([A-Za-z0-9-_]+)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/aspnetcore/blob/d013315aeca63d9ade8a0e70f7d28b64582b6346/src/Tools/GetDocumentInsider/src/Commands/GetDocumentCommandWorker.cs",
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
        index: 9329usize,
        id: "05ed3eb7d8f43283",
        pattern: "^(?<LINE>[0-9]*)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Shared/CanonicalError.cs",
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
        index: 9333usize,
        id: "87539919f0bfe0d3",
        pattern: "^(?<LINE>[0-9]*)-(?<ENDLINE>[0-9]*)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Shared/CanonicalError.cs",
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
        index: 9330usize,
        id: "b29ccb6a47891671",
        pattern: "^(?<LINE>[0-9]*),(?<COLUMN>[0-9]*)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Shared/CanonicalError.cs",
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
        index: 9332usize,
        id: "b1345cce32e49155",
        pattern: "^(?<LINE>[0-9]*),(?<COLUMN>[0-9]*)-(?<ENDCOLUMN>[0-9]*)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Shared/CanonicalError.cs",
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
        index: 9331usize,
        id: "ff8d1c0147f85063",
        pattern: "^(?<LINE>[0-9]*),(?<COLUMN>[0-9]*),(?<ENDLINE>[0-9]*),(?<ENDCOLUMN>[0-9]*)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Shared/CanonicalError.cs",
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
        index: 11159usize,
        id: "eee2d4ff1d4048bf",
        pattern: "^[A-Z][A-Za-z0-9]+[.][A-Za-z][A-Za-z0-9]+$",
        engine: ".NET Regex",
        url: "https://github.com/MudBlazor/MudBlazor/blob/e311c3edf9110b2c5391c1b68f25af1952b5b119/src/MudBlazor.Docs.Compiler/ExamplesMarkup.cs",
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
        index: 11206usize,
        id: "8a72e2ceff045d2f",
        pattern: "^[A-Za-z][A-Za-z0-9]{2,62}$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Storage/Storage/Common/NameUtil.cs",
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
        index: 11200usize,
        id: "60bed8c1b71a9a4c",
        pattern: "^[A-Za-z][-A-Za-z0-9]{4,48}[A-Za-z0-9]$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Automation/Automation/Common/RequiresExtensions.cs",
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
        index: 11207usize,
        id: "8f2fc49254fde5c2",
        pattern: "^[A-Za-z][A-Za-z0-9_./-]*$",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/engine/parser/Parser.cs",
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
        index: 11522usize,
        id: "9c624788c37e56ed",
        pattern: "^[a-zA-Z0-9][a-zA-Z0-9\\-_]*[a-zA-Z0-9]$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/InternalUtilities/src/Diagnostics/Verify.cs",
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
        index: 11466usize,
        id: "36977a6c606ea5d8",
        pattern: "^[a-z0-9][a-z0-9\\-]{0,62}$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Storage/Storage/File/NamingUtil.cs",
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
        index: 11112usize,
        id: "102a7ffc19ad6e5b",
        pattern: "^[0-9a-zA-Z-_.:/]+$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-sdk-for-net/blob/7e3ea53d6440b00c236e568a6398be0ecbd9b932/sdk/core/Azure.Core/src/Identity/ScopeUtilities.cs",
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
        index: 11514usize,
        id: "818d3332ce132867",
        pattern: "^[a-zA-Z0-9\\.\\-]+$",
        engine: ".NET Regex",
        url: "https://github.com/NuGet/NuGet.Client/blob/baf40afdc54efdcf4a0541dc6bbedc91ad52d5eb/src/NuGet.Core/NuGet.Packaging/Licenses/NuGetLicense.cs",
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
        index: 11512usize,
        id: "a3a1c2be15ae8b36",
        pattern: "^[a-zA-Z0-9\\.\\-/]+$",
        engine: ".NET Regex",
        url: "https://github.com/NuGet/NuGet.Client/blob/baf40afdc54efdcf4a0541dc6bbedc91ad52d5eb/src/NuGet.Core/NuGet.Packaging/Signing/Content/KeyPairFileReader.cs",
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
        index: 11003usize,
        id: "a806b8543031d212",
        pattern: "^[-_a-z0-9.]+$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Validation/RuleBuilderExtensions.cs",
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
        index: 11093usize,
        id: "2a2547b330f6ab11",
        pattern: "^[0-9a-f]+\\.[0-9]+$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/aspnetcore/blob/d013315aeca63d9ade8a0e70f7d28b64582b6346/src/Shared/CertificateGeneration/UnixCertificateManager.cs",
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
        index: 11761usize,
        id: "f38213695958d565",
        pattern: "^\\*{2,}/?$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Glob/GlobMatcher.cs",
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
        index: 10369usize,
        id: "394ae6245c5f3a11",
        pattern: "^-{3,}\\|-{3,}\\|-{3,}\\|-{3,}",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Microsoft.CodeAnalysis.NetAnalyzers/tools/GenerateDocumentationAndConfigFiles/ReleaseTrackingHelper.cs",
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
        index: 10370usize,
        id: "23fbfa09152b60d9",
        pattern: "^-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|-{3,}\\|-{3,}",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Microsoft.CodeAnalysis.NetAnalyzers/tools/GenerateDocumentationAndConfigFiles/ReleaseTrackingHelper.cs",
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
        index: 11122usize,
        id: "27fc6b4c99ebf9a7",
        pattern: "^[0-9a-zA-Z]{26}",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 11121usize,
        id: "28036f4c99f21f21",
        pattern: "^[0-9a-zA-Z]{24}",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 11125usize,
        id: "3108944c9f27ea57",
        pattern: "^[0-9a-zA-Z]{39}",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 11123usize,
        id: "3126984c9f40eeb2",
        pattern: "^[0-9a-zA-Z]{30}",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
    fn setup_native_d683bc802145ab4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D683BC802145AB4F,
        GROUP_NAME,
        "count_dotnet_a_z_a_z0_d683bc802145ab4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d683bc802145ab4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d683bc802145ab4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d683bc802145ab4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d683bc802145ab4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d683bc802145ab4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d683bc802145ab4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d683bc802145ab4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d683bc802145ab4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d683bc802145ab4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d683bc802145ab4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d683bc802145ab4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d683bc802145ab4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d683bc802145ab4f)]
    fn native_d683bc802145ab4f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d683bc802145ab4f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d683bc802145ab4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D683BC802145AB4F,
        GROUP_NAME,
        "count_rust_a_z_a_z0_d683bc802145ab4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d683bc802145ab4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d683bc802145ab4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d683bc802145ab4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d683bc802145ab4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d683bc802145ab4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d683bc802145ab4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d683bc802145ab4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d683bc802145ab4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d683bc802145ab4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d683bc802145ab4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d683bc802145ab4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d683bc802145ab4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d683bc802145ab4f)]
    fn rust_d683bc802145ab4f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d683bc802145ab4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d683bc802145ab4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D683BC802145AB4F,
        GROUP_NAME,
        "count_rust_a_z_a_z0_d683bc802145ab4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d683bc802145ab4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d683bc802145ab4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d683bc802145ab4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d683bc802145ab4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d683bc802145ab4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d683bc802145ab4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d683bc802145ab4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d683bc802145ab4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d683bc802145ab4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d683bc802145ab4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d683bc802145ab4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d683bc802145ab4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d683bc802145ab4f)]
    fn reference_d683bc802145ab4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d683bc802145ab4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8bcb3a89576c58fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8BCB3A89576C58FC,
        GROUP_NAME,
        "count_dotnet_0_9_4_8bcb3a89576c58fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8bcb3a89576c58fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8bcb3a89576c58fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8bcb3a89576c58fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8bcb3a89576c58fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8bcb3a89576c58fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8bcb3a89576c58fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8bcb3a89576c58fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8bcb3a89576c58fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_8bcb3a89576c58fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8bcb3a89576c58fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_8bcb3a89576c58fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8bcb3a89576c58fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8bcb3a89576c58fc)]
    fn native_8bcb3a89576c58fc(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8bcb3a89576c58fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8bcb3a89576c58fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8BCB3A89576C58FC, GROUP_NAME, "count_rust_0_9_4_8bcb3a89576c58fc")]
    #[bench::empty(args = (0usize), setup = setup_rust_8bcb3a89576c58fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8bcb3a89576c58fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8bcb3a89576c58fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8bcb3a89576c58fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8bcb3a89576c58fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8bcb3a89576c58fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8bcb3a89576c58fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8bcb3a89576c58fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8bcb3a89576c58fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8bcb3a89576c58fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8bcb3a89576c58fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8bcb3a89576c58fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8bcb3a89576c58fc)]
    fn rust_8bcb3a89576c58fc(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8bcb3a89576c58fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8bcb3a89576c58fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BCB3A89576C58FC,
        GROUP_NAME,
        "count_rust_0_9_4_8bcb3a89576c58fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8bcb3a89576c58fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8bcb3a89576c58fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8bcb3a89576c58fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8bcb3a89576c58fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8bcb3a89576c58fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8bcb3a89576c58fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8bcb3a89576c58fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8bcb3a89576c58fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8bcb3a89576c58fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8bcb3a89576c58fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8bcb3a89576c58fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8bcb3a89576c58fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8bcb3a89576c58fc)]
    fn reference_8bcb3a89576c58fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8bcb3a89576c58fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5567439de4cca9d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5567439DE4CCA9D9,
        GROUP_NAME,
        "count_dotnet_pattern_5567439de4cca9d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5567439de4cca9d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5567439de4cca9d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5567439de4cca9d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5567439de4cca9d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5567439de4cca9d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5567439de4cca9d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5567439de4cca9d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5567439de4cca9d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_5567439de4cca9d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5567439de4cca9d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_5567439de4cca9d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5567439de4cca9d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5567439de4cca9d9)]
    fn native_5567439de4cca9d9(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5567439de4cca9d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5567439de4cca9d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5567439DE4CCA9D9,
        GROUP_NAME,
        "count_rust_pattern_5567439de4cca9d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5567439de4cca9d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5567439de4cca9d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5567439de4cca9d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5567439de4cca9d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5567439de4cca9d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5567439de4cca9d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5567439de4cca9d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5567439de4cca9d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5567439de4cca9d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5567439de4cca9d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5567439de4cca9d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5567439de4cca9d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5567439de4cca9d9)]
    fn rust_5567439de4cca9d9(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5567439de4cca9d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5567439de4cca9d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5567439DE4CCA9D9,
        GROUP_NAME,
        "count_rust_pattern_5567439de4cca9d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5567439de4cca9d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5567439de4cca9d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5567439de4cca9d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5567439de4cca9d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5567439de4cca9d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5567439de4cca9d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5567439de4cca9d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5567439de4cca9d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5567439de4cca9d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5567439de4cca9d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5567439de4cca9d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5567439de4cca9d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5567439de4cca9d9)]
    fn reference_5567439de4cca9d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5567439de4cca9d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63a48c2556c78ded(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_63A48C2556C78DED,
        GROUP_NAME,
        "count_dotnet_i_2_63a48c2556c78ded"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_63a48c2556c78ded)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63a48c2556c78ded)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63a48c2556c78ded)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63a48c2556c78ded)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63a48c2556c78ded)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63a48c2556c78ded)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63a48c2556c78ded)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63a48c2556c78ded)]
    #[bench::space_run(args = (8usize), setup = setup_native_63a48c2556c78ded)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63a48c2556c78ded)]
    #[bench::alternating(args = (10usize), setup = setup_native_63a48c2556c78ded)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63a48c2556c78ded)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63a48c2556c78ded)]
    fn native_63a48c2556c78ded(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63a48c2556c78ded"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63a48c2556c78ded(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_63A48C2556C78DED, GROUP_NAME, "count_rust_i_2_63a48c2556c78ded")]
    #[bench::empty(args = (0usize), setup = setup_rust_63a48c2556c78ded)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63a48c2556c78ded)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63a48c2556c78ded)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63a48c2556c78ded)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63a48c2556c78ded)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63a48c2556c78ded)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63a48c2556c78ded)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63a48c2556c78ded)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63a48c2556c78ded)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63a48c2556c78ded)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63a48c2556c78ded)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63a48c2556c78ded)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63a48c2556c78ded)]
    fn rust_63a48c2556c78ded(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63a48c2556c78ded"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63a48c2556c78ded(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63A48C2556C78DED,
        GROUP_NAME,
        "count_rust_i_2_63a48c2556c78ded"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63a48c2556c78ded)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63a48c2556c78ded)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63a48c2556c78ded)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63a48c2556c78ded)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63a48c2556c78ded)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63a48c2556c78ded)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63a48c2556c78ded)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63a48c2556c78ded)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63a48c2556c78ded)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63a48c2556c78ded)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63a48c2556c78ded)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63a48c2556c78ded)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63a48c2556c78ded)]
    fn reference_63a48c2556c78ded(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63a48c2556c78ded"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c697f85ed3095ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C697F85ED3095CE,
        GROUP_NAME,
        "count_dotnet_who_augo_0_3_2c697f85ed3095ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c697f85ed3095ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c697f85ed3095ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c697f85ed3095ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c697f85ed3095ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c697f85ed3095ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c697f85ed3095ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c697f85ed3095ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c697f85ed3095ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c697f85ed3095ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c697f85ed3095ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c697f85ed3095ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c697f85ed3095ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c697f85ed3095ce)]
    fn native_2c697f85ed3095ce(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c697f85ed3095ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c697f85ed3095ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C697F85ED3095CE,
        GROUP_NAME,
        "count_rust_who_augo_0_3_2c697f85ed3095ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c697f85ed3095ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c697f85ed3095ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c697f85ed3095ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c697f85ed3095ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c697f85ed3095ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c697f85ed3095ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c697f85ed3095ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c697f85ed3095ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c697f85ed3095ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c697f85ed3095ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c697f85ed3095ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c697f85ed3095ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c697f85ed3095ce)]
    fn rust_2c697f85ed3095ce(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c697f85ed3095ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c697f85ed3095ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C697F85ED3095CE,
        GROUP_NAME,
        "count_rust_who_augo_0_3_2c697f85ed3095ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c697f85ed3095ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c697f85ed3095ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c697f85ed3095ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c697f85ed3095ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c697f85ed3095ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c697f85ed3095ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c697f85ed3095ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c697f85ed3095ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c697f85ed3095ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c697f85ed3095ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c697f85ed3095ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c697f85ed3095ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c697f85ed3095ce)]
    fn reference_2c697f85ed3095ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c697f85ed3095ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2f883d3d0a27d06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2F883D3D0A27D06,
        GROUP_NAME,
        "count_rust_a_z_a_z0_c2f883d3d0a27d06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2f883d3d0a27d06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2f883d3d0a27d06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2f883d3d0a27d06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2f883d3d0a27d06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2f883d3d0a27d06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2f883d3d0a27d06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2f883d3d0a27d06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2f883d3d0a27d06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2f883d3d0a27d06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2f883d3d0a27d06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2f883d3d0a27d06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2f883d3d0a27d06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2f883d3d0a27d06)]
    fn rust_c2f883d3d0a27d06(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2f883d3d0a27d06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2f883d3d0a27d06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2F883D3D0A27D06,
        GROUP_NAME,
        "count_rust_a_z_a_z0_c2f883d3d0a27d06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2f883d3d0a27d06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2f883d3d0a27d06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2f883d3d0a27d06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2f883d3d0a27d06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2f883d3d0a27d06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2f883d3d0a27d06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2f883d3d0a27d06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2f883d3d0a27d06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2f883d3d0a27d06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2f883d3d0a27d06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2f883d3d0a27d06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2f883d3d0a27d06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2f883d3d0a27d06)]
    fn reference_c2f883d3d0a27d06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2f883d3d0a27d06"
        );
        std::hint::black_box(result)
    }
    fn setup_native_810be41769d356b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_810BE41769D356B0,
        GROUP_NAME,
        "count_dotnet_name_a_za_z_810be41769d356b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_810be41769d356b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_810be41769d356b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_810be41769d356b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_810be41769d356b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_810be41769d356b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_810be41769d356b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_810be41769d356b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_810be41769d356b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_810be41769d356b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_810be41769d356b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_810be41769d356b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_810be41769d356b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_810be41769d356b0)]
    fn native_810be41769d356b0(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_810be41769d356b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_810be41769d356b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_810BE41769D356B0,
        GROUP_NAME,
        "count_rust_name_a_za_z_810be41769d356b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_810be41769d356b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_810be41769d356b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_810be41769d356b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_810be41769d356b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_810be41769d356b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_810be41769d356b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_810be41769d356b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_810be41769d356b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_810be41769d356b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_810be41769d356b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_810be41769d356b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_810be41769d356b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_810be41769d356b0)]
    fn rust_810be41769d356b0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_810be41769d356b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_810be41769d356b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_810BE41769D356B0,
        GROUP_NAME,
        "count_rust_name_a_za_z_810be41769d356b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_810be41769d356b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_810be41769d356b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_810be41769d356b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_810be41769d356b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_810be41769d356b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_810be41769d356b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_810be41769d356b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_810be41769d356b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_810be41769d356b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_810be41769d356b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_810be41769d356b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_810be41769d356b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_810be41769d356b0)]
    fn reference_810be41769d356b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_810be41769d356b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e00b6216c60682b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E00B6216C60682B,
        GROUP_NAME,
        "count_dotnet_name_a_za_z_5e00b6216c60682b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e00b6216c60682b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e00b6216c60682b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e00b6216c60682b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e00b6216c60682b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e00b6216c60682b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e00b6216c60682b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e00b6216c60682b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e00b6216c60682b)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e00b6216c60682b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e00b6216c60682b)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e00b6216c60682b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e00b6216c60682b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e00b6216c60682b)]
    fn native_5e00b6216c60682b(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e00b6216c60682b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e00b6216c60682b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E00B6216C60682B,
        GROUP_NAME,
        "count_rust_name_a_za_z_5e00b6216c60682b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e00b6216c60682b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e00b6216c60682b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e00b6216c60682b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e00b6216c60682b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e00b6216c60682b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e00b6216c60682b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e00b6216c60682b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e00b6216c60682b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e00b6216c60682b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e00b6216c60682b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e00b6216c60682b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e00b6216c60682b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e00b6216c60682b)]
    fn rust_5e00b6216c60682b(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e00b6216c60682b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e00b6216c60682b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E00B6216C60682B,
        GROUP_NAME,
        "count_rust_name_a_za_z_5e00b6216c60682b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e00b6216c60682b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e00b6216c60682b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e00b6216c60682b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e00b6216c60682b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e00b6216c60682b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e00b6216c60682b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e00b6216c60682b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e00b6216c60682b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e00b6216c60682b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e00b6216c60682b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e00b6216c60682b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e00b6216c60682b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e00b6216c60682b)]
    fn reference_5e00b6216c60682b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e00b6216c60682b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_faa50d11f0f0d1db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FAA50D11F0F0D1DB,
        GROUP_NAME,
        "count_dotnet_a_za_z0_9_faa50d11f0f0d1db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_faa50d11f0f0d1db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_faa50d11f0f0d1db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_faa50d11f0f0d1db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_faa50d11f0f0d1db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_faa50d11f0f0d1db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_faa50d11f0f0d1db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_faa50d11f0f0d1db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_faa50d11f0f0d1db)]
    #[bench::space_run(args = (8usize), setup = setup_native_faa50d11f0f0d1db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_faa50d11f0f0d1db)]
    #[bench::alternating(args = (10usize), setup = setup_native_faa50d11f0f0d1db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_faa50d11f0f0d1db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_faa50d11f0f0d1db)]
    fn native_faa50d11f0f0d1db(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_faa50d11f0f0d1db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_faa50d11f0f0d1db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FAA50D11F0F0D1DB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_faa50d11f0f0d1db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_faa50d11f0f0d1db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_faa50d11f0f0d1db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_faa50d11f0f0d1db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_faa50d11f0f0d1db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_faa50d11f0f0d1db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_faa50d11f0f0d1db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_faa50d11f0f0d1db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_faa50d11f0f0d1db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_faa50d11f0f0d1db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_faa50d11f0f0d1db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_faa50d11f0f0d1db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_faa50d11f0f0d1db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_faa50d11f0f0d1db)]
    fn rust_faa50d11f0f0d1db(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_faa50d11f0f0d1db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_faa50d11f0f0d1db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAA50D11F0F0D1DB,
        GROUP_NAME,
        "count_rust_a_za_z0_9_faa50d11f0f0d1db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_faa50d11f0f0d1db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_faa50d11f0f0d1db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_faa50d11f0f0d1db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_faa50d11f0f0d1db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_faa50d11f0f0d1db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_faa50d11f0f0d1db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_faa50d11f0f0d1db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_faa50d11f0f0d1db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_faa50d11f0f0d1db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_faa50d11f0f0d1db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_faa50d11f0f0d1db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_faa50d11f0f0d1db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_faa50d11f0f0d1db)]
    fn reference_faa50d11f0f0d1db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_faa50d11f0f0d1db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05ed3eb7d8f43283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05ED3EB7D8F43283,
        GROUP_NAME,
        "count_dotnet_line_0_9_05ed3eb7d8f43283"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05ed3eb7d8f43283)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05ed3eb7d8f43283)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05ed3eb7d8f43283)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05ed3eb7d8f43283)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05ed3eb7d8f43283)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05ed3eb7d8f43283)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05ed3eb7d8f43283)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05ed3eb7d8f43283)]
    #[bench::space_run(args = (8usize), setup = setup_native_05ed3eb7d8f43283)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05ed3eb7d8f43283)]
    #[bench::alternating(args = (10usize), setup = setup_native_05ed3eb7d8f43283)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05ed3eb7d8f43283)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05ed3eb7d8f43283)]
    fn native_05ed3eb7d8f43283(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05ed3eb7d8f43283"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_05ed3eb7d8f43283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_05ED3EB7D8F43283,
        GROUP_NAME,
        "count_rust_line_0_9_05ed3eb7d8f43283"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_05ed3eb7d8f43283)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_05ed3eb7d8f43283)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_05ed3eb7d8f43283)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_05ed3eb7d8f43283)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_05ed3eb7d8f43283)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_05ed3eb7d8f43283)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_05ed3eb7d8f43283)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_05ed3eb7d8f43283)]
    #[bench::space_run(args = (8usize), setup = setup_rust_05ed3eb7d8f43283)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_05ed3eb7d8f43283)]
    #[bench::alternating(args = (10usize), setup = setup_rust_05ed3eb7d8f43283)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_05ed3eb7d8f43283)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_05ed3eb7d8f43283)]
    fn rust_05ed3eb7d8f43283(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_05ed3eb7d8f43283"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05ed3eb7d8f43283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05ED3EB7D8F43283,
        GROUP_NAME,
        "count_rust_line_0_9_05ed3eb7d8f43283"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05ed3eb7d8f43283)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05ed3eb7d8f43283)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05ed3eb7d8f43283)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05ed3eb7d8f43283)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05ed3eb7d8f43283)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05ed3eb7d8f43283)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05ed3eb7d8f43283)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05ed3eb7d8f43283)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05ed3eb7d8f43283)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05ed3eb7d8f43283)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05ed3eb7d8f43283)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05ed3eb7d8f43283)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05ed3eb7d8f43283)]
    fn reference_05ed3eb7d8f43283(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05ed3eb7d8f43283"
        );
        std::hint::black_box(result)
    }
    fn setup_native_87539919f0bfe0d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_87539919F0BFE0D3,
        GROUP_NAME,
        "count_dotnet_line_0_9_endline_87539919f0bfe0d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_87539919f0bfe0d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_87539919f0bfe0d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_87539919f0bfe0d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_87539919f0bfe0d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_87539919f0bfe0d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_87539919f0bfe0d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_87539919f0bfe0d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_87539919f0bfe0d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_87539919f0bfe0d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_87539919f0bfe0d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_87539919f0bfe0d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_87539919f0bfe0d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_87539919f0bfe0d3)]
    fn native_87539919f0bfe0d3(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_87539919f0bfe0d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87539919f0bfe0d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87539919F0BFE0D3,
        GROUP_NAME,
        "count_rust_line_0_9_endline_87539919f0bfe0d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87539919f0bfe0d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87539919f0bfe0d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87539919f0bfe0d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87539919f0bfe0d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87539919f0bfe0d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87539919f0bfe0d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87539919f0bfe0d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87539919f0bfe0d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87539919f0bfe0d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87539919f0bfe0d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87539919f0bfe0d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87539919f0bfe0d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87539919f0bfe0d3)]
    fn rust_87539919f0bfe0d3(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87539919f0bfe0d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87539919f0bfe0d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87539919F0BFE0D3,
        GROUP_NAME,
        "count_rust_line_0_9_endline_87539919f0bfe0d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87539919f0bfe0d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87539919f0bfe0d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87539919f0bfe0d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87539919f0bfe0d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87539919f0bfe0d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87539919f0bfe0d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87539919f0bfe0d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87539919f0bfe0d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87539919f0bfe0d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87539919f0bfe0d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87539919f0bfe0d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87539919f0bfe0d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87539919f0bfe0d3)]
    fn reference_87539919f0bfe0d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87539919f0bfe0d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b29ccb6a47891671(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B29CCB6A47891671,
        GROUP_NAME,
        "count_dotnet_line_0_9_column_b29ccb6a47891671"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b29ccb6a47891671)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b29ccb6a47891671)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b29ccb6a47891671)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b29ccb6a47891671)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b29ccb6a47891671)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b29ccb6a47891671)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b29ccb6a47891671)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b29ccb6a47891671)]
    #[bench::space_run(args = (8usize), setup = setup_native_b29ccb6a47891671)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b29ccb6a47891671)]
    #[bench::alternating(args = (10usize), setup = setup_native_b29ccb6a47891671)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b29ccb6a47891671)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b29ccb6a47891671)]
    fn native_b29ccb6a47891671(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b29ccb6a47891671"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b29ccb6a47891671(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B29CCB6A47891671,
        GROUP_NAME,
        "count_rust_line_0_9_column_b29ccb6a47891671"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b29ccb6a47891671)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b29ccb6a47891671)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b29ccb6a47891671)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b29ccb6a47891671)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b29ccb6a47891671)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b29ccb6a47891671)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b29ccb6a47891671)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b29ccb6a47891671)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b29ccb6a47891671)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b29ccb6a47891671)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b29ccb6a47891671)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b29ccb6a47891671)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b29ccb6a47891671)]
    fn rust_b29ccb6a47891671(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b29ccb6a47891671"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b29ccb6a47891671(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B29CCB6A47891671,
        GROUP_NAME,
        "count_rust_line_0_9_column_b29ccb6a47891671"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b29ccb6a47891671)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b29ccb6a47891671)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b29ccb6a47891671)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b29ccb6a47891671)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b29ccb6a47891671)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b29ccb6a47891671)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b29ccb6a47891671)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b29ccb6a47891671)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b29ccb6a47891671)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b29ccb6a47891671)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b29ccb6a47891671)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b29ccb6a47891671)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b29ccb6a47891671)]
    fn reference_b29ccb6a47891671(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b29ccb6a47891671"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1345cce32e49155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1345CCE32E49155,
        GROUP_NAME,
        "count_dotnet_line_0_9_column_b1345cce32e49155"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1345cce32e49155)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1345cce32e49155)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1345cce32e49155)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1345cce32e49155)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1345cce32e49155)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1345cce32e49155)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1345cce32e49155)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1345cce32e49155)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1345cce32e49155)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1345cce32e49155)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1345cce32e49155)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1345cce32e49155)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1345cce32e49155)]
    fn native_b1345cce32e49155(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1345cce32e49155"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1345cce32e49155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1345CCE32E49155,
        GROUP_NAME,
        "count_rust_line_0_9_column_b1345cce32e49155"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1345cce32e49155)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1345cce32e49155)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1345cce32e49155)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1345cce32e49155)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1345cce32e49155)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1345cce32e49155)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1345cce32e49155)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1345cce32e49155)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1345cce32e49155)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1345cce32e49155)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1345cce32e49155)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1345cce32e49155)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1345cce32e49155)]
    fn rust_b1345cce32e49155(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1345cce32e49155"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1345cce32e49155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1345CCE32E49155,
        GROUP_NAME,
        "count_rust_line_0_9_column_b1345cce32e49155"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1345cce32e49155)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1345cce32e49155)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1345cce32e49155)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1345cce32e49155)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1345cce32e49155)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1345cce32e49155)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1345cce32e49155)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1345cce32e49155)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1345cce32e49155)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1345cce32e49155)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1345cce32e49155)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1345cce32e49155)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1345cce32e49155)]
    fn reference_b1345cce32e49155(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1345cce32e49155"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff8d1c0147f85063(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF8D1C0147F85063,
        GROUP_NAME,
        "count_dotnet_line_0_9_column_ff8d1c0147f85063"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff8d1c0147f85063)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff8d1c0147f85063)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff8d1c0147f85063)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff8d1c0147f85063)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff8d1c0147f85063)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff8d1c0147f85063)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff8d1c0147f85063)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff8d1c0147f85063)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff8d1c0147f85063)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff8d1c0147f85063)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff8d1c0147f85063)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff8d1c0147f85063)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff8d1c0147f85063)]
    fn native_ff8d1c0147f85063(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff8d1c0147f85063"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff8d1c0147f85063(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF8D1C0147F85063,
        GROUP_NAME,
        "count_rust_line_0_9_column_ff8d1c0147f85063"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff8d1c0147f85063)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff8d1c0147f85063)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff8d1c0147f85063)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff8d1c0147f85063)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff8d1c0147f85063)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff8d1c0147f85063)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff8d1c0147f85063)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff8d1c0147f85063)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff8d1c0147f85063)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff8d1c0147f85063)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff8d1c0147f85063)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff8d1c0147f85063)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff8d1c0147f85063)]
    fn rust_ff8d1c0147f85063(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff8d1c0147f85063"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff8d1c0147f85063(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF8D1C0147F85063,
        GROUP_NAME,
        "count_rust_line_0_9_column_ff8d1c0147f85063"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff8d1c0147f85063)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff8d1c0147f85063)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff8d1c0147f85063)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff8d1c0147f85063)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff8d1c0147f85063)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff8d1c0147f85063)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff8d1c0147f85063)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff8d1c0147f85063)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff8d1c0147f85063)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff8d1c0147f85063)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff8d1c0147f85063)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff8d1c0147f85063)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff8d1c0147f85063)]
    fn reference_ff8d1c0147f85063(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff8d1c0147f85063"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eee2d4ff1d4048bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EEE2D4FF1D4048BF,
        GROUP_NAME,
        "count_dotnet_a_z_a_za_eee2d4ff1d4048bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eee2d4ff1d4048bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eee2d4ff1d4048bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eee2d4ff1d4048bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eee2d4ff1d4048bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eee2d4ff1d4048bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eee2d4ff1d4048bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eee2d4ff1d4048bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eee2d4ff1d4048bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_eee2d4ff1d4048bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eee2d4ff1d4048bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_eee2d4ff1d4048bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eee2d4ff1d4048bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eee2d4ff1d4048bf)]
    fn native_eee2d4ff1d4048bf(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eee2d4ff1d4048bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eee2d4ff1d4048bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EEE2D4FF1D4048BF,
        GROUP_NAME,
        "count_rust_a_z_a_za_eee2d4ff1d4048bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eee2d4ff1d4048bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eee2d4ff1d4048bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eee2d4ff1d4048bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eee2d4ff1d4048bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eee2d4ff1d4048bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eee2d4ff1d4048bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eee2d4ff1d4048bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eee2d4ff1d4048bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eee2d4ff1d4048bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eee2d4ff1d4048bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eee2d4ff1d4048bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eee2d4ff1d4048bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eee2d4ff1d4048bf)]
    fn rust_eee2d4ff1d4048bf(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eee2d4ff1d4048bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eee2d4ff1d4048bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEE2D4FF1D4048BF,
        GROUP_NAME,
        "count_rust_a_z_a_za_eee2d4ff1d4048bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eee2d4ff1d4048bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eee2d4ff1d4048bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eee2d4ff1d4048bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eee2d4ff1d4048bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eee2d4ff1d4048bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eee2d4ff1d4048bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eee2d4ff1d4048bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eee2d4ff1d4048bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eee2d4ff1d4048bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eee2d4ff1d4048bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eee2d4ff1d4048bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eee2d4ff1d4048bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eee2d4ff1d4048bf)]
    fn reference_eee2d4ff1d4048bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eee2d4ff1d4048bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a72e2ceff045d2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A72E2CEFF045D2F,
        GROUP_NAME,
        "count_dotnet_a_za_z_a_8a72e2ceff045d2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a72e2ceff045d2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a72e2ceff045d2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a72e2ceff045d2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a72e2ceff045d2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a72e2ceff045d2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a72e2ceff045d2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a72e2ceff045d2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a72e2ceff045d2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a72e2ceff045d2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a72e2ceff045d2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a72e2ceff045d2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a72e2ceff045d2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a72e2ceff045d2f)]
    fn native_8a72e2ceff045d2f(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a72e2ceff045d2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a72e2ceff045d2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A72E2CEFF045D2F,
        GROUP_NAME,
        "count_rust_a_za_z_a_8a72e2ceff045d2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a72e2ceff045d2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a72e2ceff045d2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a72e2ceff045d2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a72e2ceff045d2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a72e2ceff045d2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a72e2ceff045d2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a72e2ceff045d2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a72e2ceff045d2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a72e2ceff045d2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a72e2ceff045d2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a72e2ceff045d2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a72e2ceff045d2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a72e2ceff045d2f)]
    fn rust_8a72e2ceff045d2f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a72e2ceff045d2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a72e2ceff045d2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A72E2CEFF045D2F,
        GROUP_NAME,
        "count_rust_a_za_z_a_8a72e2ceff045d2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a72e2ceff045d2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a72e2ceff045d2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a72e2ceff045d2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a72e2ceff045d2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a72e2ceff045d2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a72e2ceff045d2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a72e2ceff045d2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a72e2ceff045d2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a72e2ceff045d2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a72e2ceff045d2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a72e2ceff045d2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a72e2ceff045d2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a72e2ceff045d2f)]
    fn reference_8a72e2ceff045d2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a72e2ceff045d2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_60bed8c1b71a9a4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_60BED8C1B71A9A4C,
        GROUP_NAME,
        "count_dotnet_a_za_z_a_60bed8c1b71a9a4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_60bed8c1b71a9a4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_60bed8c1b71a9a4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_60bed8c1b71a9a4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_60bed8c1b71a9a4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_60bed8c1b71a9a4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_60bed8c1b71a9a4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_60bed8c1b71a9a4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_60bed8c1b71a9a4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_60bed8c1b71a9a4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_60bed8c1b71a9a4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_60bed8c1b71a9a4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_60bed8c1b71a9a4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_60bed8c1b71a9a4c)]
    fn native_60bed8c1b71a9a4c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_60bed8c1b71a9a4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60bed8c1b71a9a4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60BED8C1B71A9A4C,
        GROUP_NAME,
        "count_rust_a_za_z_a_60bed8c1b71a9a4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60bed8c1b71a9a4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60bed8c1b71a9a4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60bed8c1b71a9a4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60bed8c1b71a9a4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60bed8c1b71a9a4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60bed8c1b71a9a4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60bed8c1b71a9a4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60bed8c1b71a9a4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60bed8c1b71a9a4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60bed8c1b71a9a4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60bed8c1b71a9a4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60bed8c1b71a9a4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60bed8c1b71a9a4c)]
    fn rust_60bed8c1b71a9a4c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60bed8c1b71a9a4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60bed8c1b71a9a4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60BED8C1B71A9A4C,
        GROUP_NAME,
        "count_rust_a_za_z_a_60bed8c1b71a9a4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60bed8c1b71a9a4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60bed8c1b71a9a4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60bed8c1b71a9a4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60bed8c1b71a9a4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60bed8c1b71a9a4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60bed8c1b71a9a4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60bed8c1b71a9a4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60bed8c1b71a9a4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60bed8c1b71a9a4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60bed8c1b71a9a4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60bed8c1b71a9a4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60bed8c1b71a9a4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60bed8c1b71a9a4c)]
    fn reference_60bed8c1b71a9a4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60bed8c1b71a9a4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8f2fc49254fde5c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8F2FC49254FDE5C2,
        GROUP_NAME,
        "count_dotnet_a_za_z_a_8f2fc49254fde5c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8f2fc49254fde5c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8f2fc49254fde5c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8f2fc49254fde5c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8f2fc49254fde5c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8f2fc49254fde5c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8f2fc49254fde5c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8f2fc49254fde5c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8f2fc49254fde5c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_8f2fc49254fde5c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8f2fc49254fde5c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_8f2fc49254fde5c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8f2fc49254fde5c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8f2fc49254fde5c2)]
    fn native_8f2fc49254fde5c2(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8f2fc49254fde5c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f2fc49254fde5c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F2FC49254FDE5C2,
        GROUP_NAME,
        "count_rust_a_za_z_a_8f2fc49254fde5c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f2fc49254fde5c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f2fc49254fde5c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f2fc49254fde5c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f2fc49254fde5c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f2fc49254fde5c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f2fc49254fde5c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f2fc49254fde5c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f2fc49254fde5c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f2fc49254fde5c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f2fc49254fde5c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f2fc49254fde5c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f2fc49254fde5c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f2fc49254fde5c2)]
    fn rust_8f2fc49254fde5c2(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f2fc49254fde5c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f2fc49254fde5c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F2FC49254FDE5C2,
        GROUP_NAME,
        "count_rust_a_za_z_a_8f2fc49254fde5c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f2fc49254fde5c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f2fc49254fde5c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f2fc49254fde5c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f2fc49254fde5c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f2fc49254fde5c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f2fc49254fde5c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f2fc49254fde5c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f2fc49254fde5c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f2fc49254fde5c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f2fc49254fde5c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f2fc49254fde5c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f2fc49254fde5c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f2fc49254fde5c2)]
    fn reference_8f2fc49254fde5c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f2fc49254fde5c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c624788c37e56ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C624788C37E56ED,
        GROUP_NAME,
        "count_dotnet_a_za_z0_9_9c624788c37e56ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c624788c37e56ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c624788c37e56ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c624788c37e56ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c624788c37e56ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c624788c37e56ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c624788c37e56ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c624788c37e56ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c624788c37e56ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c624788c37e56ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c624788c37e56ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c624788c37e56ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c624788c37e56ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c624788c37e56ed)]
    fn native_9c624788c37e56ed(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c624788c37e56ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c624788c37e56ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C624788C37E56ED,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9c624788c37e56ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c624788c37e56ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c624788c37e56ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c624788c37e56ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c624788c37e56ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c624788c37e56ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c624788c37e56ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c624788c37e56ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c624788c37e56ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c624788c37e56ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c624788c37e56ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c624788c37e56ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c624788c37e56ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c624788c37e56ed)]
    fn rust_9c624788c37e56ed(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c624788c37e56ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c624788c37e56ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C624788C37E56ED,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9c624788c37e56ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c624788c37e56ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c624788c37e56ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c624788c37e56ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c624788c37e56ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c624788c37e56ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c624788c37e56ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c624788c37e56ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c624788c37e56ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c624788c37e56ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c624788c37e56ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c624788c37e56ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c624788c37e56ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c624788c37e56ed)]
    fn reference_9c624788c37e56ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c624788c37e56ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36977a6c606ea5d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36977A6C606EA5D8,
        GROUP_NAME,
        "count_dotnet_a_z0_9_a_36977a6c606ea5d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36977a6c606ea5d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36977a6c606ea5d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36977a6c606ea5d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36977a6c606ea5d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36977a6c606ea5d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36977a6c606ea5d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36977a6c606ea5d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36977a6c606ea5d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_36977a6c606ea5d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36977a6c606ea5d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_36977a6c606ea5d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36977a6c606ea5d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36977a6c606ea5d8)]
    fn native_36977a6c606ea5d8(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36977a6c606ea5d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36977a6c606ea5d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36977A6C606EA5D8,
        GROUP_NAME,
        "count_rust_a_z0_9_a_36977a6c606ea5d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36977a6c606ea5d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36977a6c606ea5d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36977a6c606ea5d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36977a6c606ea5d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36977a6c606ea5d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36977a6c606ea5d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36977a6c606ea5d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36977a6c606ea5d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36977a6c606ea5d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36977a6c606ea5d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36977a6c606ea5d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36977a6c606ea5d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36977a6c606ea5d8)]
    fn rust_36977a6c606ea5d8(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36977a6c606ea5d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36977a6c606ea5d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36977A6C606EA5D8,
        GROUP_NAME,
        "count_rust_a_z0_9_a_36977a6c606ea5d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36977a6c606ea5d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36977a6c606ea5d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36977a6c606ea5d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36977a6c606ea5d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36977a6c606ea5d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36977a6c606ea5d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36977a6c606ea5d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36977a6c606ea5d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36977a6c606ea5d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36977a6c606ea5d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36977a6c606ea5d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36977a6c606ea5d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36977a6c606ea5d8)]
    fn reference_36977a6c606ea5d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36977a6c606ea5d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_102a7ffc19ad6e5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_102A7FFC19AD6E5B,
        GROUP_NAME,
        "count_dotnet_0_9a_za_z_102a7ffc19ad6e5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_102a7ffc19ad6e5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_102a7ffc19ad6e5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_102a7ffc19ad6e5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_102a7ffc19ad6e5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_102a7ffc19ad6e5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_102a7ffc19ad6e5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_102a7ffc19ad6e5b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_102a7ffc19ad6e5b)]
    #[bench::space_run(args = (8usize), setup = setup_native_102a7ffc19ad6e5b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_102a7ffc19ad6e5b)]
    #[bench::alternating(args = (10usize), setup = setup_native_102a7ffc19ad6e5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_102a7ffc19ad6e5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_102a7ffc19ad6e5b)]
    fn native_102a7ffc19ad6e5b(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_102a7ffc19ad6e5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_102a7ffc19ad6e5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_102A7FFC19AD6E5B,
        GROUP_NAME,
        "count_rust_0_9a_za_z_102a7ffc19ad6e5b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_102a7ffc19ad6e5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_102a7ffc19ad6e5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_102a7ffc19ad6e5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_102a7ffc19ad6e5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_102a7ffc19ad6e5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_102a7ffc19ad6e5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_102a7ffc19ad6e5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_102a7ffc19ad6e5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_102a7ffc19ad6e5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_102a7ffc19ad6e5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_102a7ffc19ad6e5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_102a7ffc19ad6e5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_102a7ffc19ad6e5b)]
    fn rust_102a7ffc19ad6e5b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_102a7ffc19ad6e5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_102a7ffc19ad6e5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_102A7FFC19AD6E5B,
        GROUP_NAME,
        "count_rust_0_9a_za_z_102a7ffc19ad6e5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_102a7ffc19ad6e5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_102a7ffc19ad6e5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_102a7ffc19ad6e5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_102a7ffc19ad6e5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_102a7ffc19ad6e5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_102a7ffc19ad6e5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_102a7ffc19ad6e5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_102a7ffc19ad6e5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_102a7ffc19ad6e5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_102a7ffc19ad6e5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_102a7ffc19ad6e5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_102a7ffc19ad6e5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_102a7ffc19ad6e5b)]
    fn reference_102a7ffc19ad6e5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_102a7ffc19ad6e5b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_818d3332ce132867(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_818D3332CE132867,
        GROUP_NAME,
        "count_dotnet_a_za_z0_9_818d3332ce132867"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_818d3332ce132867)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_818d3332ce132867)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_818d3332ce132867)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_818d3332ce132867)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_818d3332ce132867)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_818d3332ce132867)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_818d3332ce132867)]
    #[bench::zero_run(args = (7usize), setup = setup_native_818d3332ce132867)]
    #[bench::space_run(args = (8usize), setup = setup_native_818d3332ce132867)]
    #[bench::newline_run(args = (9usize), setup = setup_native_818d3332ce132867)]
    #[bench::alternating(args = (10usize), setup = setup_native_818d3332ce132867)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_818d3332ce132867)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_818d3332ce132867)]
    fn native_818d3332ce132867(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_818d3332ce132867"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_818d3332ce132867(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_818D3332CE132867,
        GROUP_NAME,
        "count_rust_a_za_z0_9_818d3332ce132867"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_818d3332ce132867)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_818d3332ce132867)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_818d3332ce132867)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_818d3332ce132867)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_818d3332ce132867)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_818d3332ce132867)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_818d3332ce132867)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_818d3332ce132867)]
    #[bench::space_run(args = (8usize), setup = setup_rust_818d3332ce132867)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_818d3332ce132867)]
    #[bench::alternating(args = (10usize), setup = setup_rust_818d3332ce132867)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_818d3332ce132867)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_818d3332ce132867)]
    fn rust_818d3332ce132867(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_818d3332ce132867"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_818d3332ce132867(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_818D3332CE132867,
        GROUP_NAME,
        "count_rust_a_za_z0_9_818d3332ce132867"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_818d3332ce132867)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_818d3332ce132867)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_818d3332ce132867)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_818d3332ce132867)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_818d3332ce132867)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_818d3332ce132867)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_818d3332ce132867)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_818d3332ce132867)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_818d3332ce132867)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_818d3332ce132867)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_818d3332ce132867)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_818d3332ce132867)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_818d3332ce132867)]
    fn reference_818d3332ce132867(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_818d3332ce132867"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a3a1c2be15ae8b36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A3A1C2BE15AE8B36,
        GROUP_NAME,
        "count_dotnet_a_za_z0_9_a3a1c2be15ae8b36"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a3a1c2be15ae8b36)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a3a1c2be15ae8b36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a3a1c2be15ae8b36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a3a1c2be15ae8b36)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a3a1c2be15ae8b36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a3a1c2be15ae8b36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a3a1c2be15ae8b36)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a3a1c2be15ae8b36)]
    #[bench::space_run(args = (8usize), setup = setup_native_a3a1c2be15ae8b36)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a3a1c2be15ae8b36)]
    #[bench::alternating(args = (10usize), setup = setup_native_a3a1c2be15ae8b36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a3a1c2be15ae8b36)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a3a1c2be15ae8b36)]
    fn native_a3a1c2be15ae8b36(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a3a1c2be15ae8b36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3a1c2be15ae8b36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3A1C2BE15AE8B36,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a3a1c2be15ae8b36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3a1c2be15ae8b36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3a1c2be15ae8b36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3a1c2be15ae8b36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3a1c2be15ae8b36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3a1c2be15ae8b36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3a1c2be15ae8b36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3a1c2be15ae8b36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3a1c2be15ae8b36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3a1c2be15ae8b36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3a1c2be15ae8b36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3a1c2be15ae8b36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3a1c2be15ae8b36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3a1c2be15ae8b36)]
    fn rust_a3a1c2be15ae8b36(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3a1c2be15ae8b36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3a1c2be15ae8b36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3A1C2BE15AE8B36,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a3a1c2be15ae8b36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3a1c2be15ae8b36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3a1c2be15ae8b36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3a1c2be15ae8b36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3a1c2be15ae8b36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3a1c2be15ae8b36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3a1c2be15ae8b36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3a1c2be15ae8b36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3a1c2be15ae8b36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3a1c2be15ae8b36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3a1c2be15ae8b36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3a1c2be15ae8b36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3a1c2be15ae8b36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3a1c2be15ae8b36)]
    fn reference_a3a1c2be15ae8b36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3a1c2be15ae8b36"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a806b8543031d212(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A806B8543031D212,
        GROUP_NAME,
        "count_dotnet_a_z0_9_a806b8543031d212"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a806b8543031d212)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a806b8543031d212)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a806b8543031d212)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a806b8543031d212)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a806b8543031d212)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a806b8543031d212)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a806b8543031d212)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a806b8543031d212)]
    #[bench::space_run(args = (8usize), setup = setup_native_a806b8543031d212)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a806b8543031d212)]
    #[bench::alternating(args = (10usize), setup = setup_native_a806b8543031d212)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a806b8543031d212)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a806b8543031d212)]
    fn native_a806b8543031d212(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a806b8543031d212"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a806b8543031d212(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A806B8543031D212,
        GROUP_NAME,
        "count_rust_a_z0_9_a806b8543031d212"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a806b8543031d212)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a806b8543031d212)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a806b8543031d212)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a806b8543031d212)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a806b8543031d212)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a806b8543031d212)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a806b8543031d212)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a806b8543031d212)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a806b8543031d212)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a806b8543031d212)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a806b8543031d212)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a806b8543031d212)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a806b8543031d212)]
    fn rust_a806b8543031d212(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a806b8543031d212"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a806b8543031d212(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A806B8543031D212,
        GROUP_NAME,
        "count_rust_a_z0_9_a806b8543031d212"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a806b8543031d212)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a806b8543031d212)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a806b8543031d212)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a806b8543031d212)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a806b8543031d212)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a806b8543031d212)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a806b8543031d212)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a806b8543031d212)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a806b8543031d212)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a806b8543031d212)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a806b8543031d212)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a806b8543031d212)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a806b8543031d212)]
    fn reference_a806b8543031d212(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a806b8543031d212"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a2547b330f6ab11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A2547B330F6AB11,
        GROUP_NAME,
        "count_dotnet_0_9a_f_0_2a2547b330f6ab11"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a2547b330f6ab11)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a2547b330f6ab11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a2547b330f6ab11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a2547b330f6ab11)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a2547b330f6ab11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a2547b330f6ab11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a2547b330f6ab11)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a2547b330f6ab11)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a2547b330f6ab11)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a2547b330f6ab11)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a2547b330f6ab11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a2547b330f6ab11)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a2547b330f6ab11)]
    fn native_2a2547b330f6ab11(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a2547b330f6ab11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a2547b330f6ab11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A2547B330F6AB11,
        GROUP_NAME,
        "count_rust_0_9a_f_0_2a2547b330f6ab11"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a2547b330f6ab11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a2547b330f6ab11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a2547b330f6ab11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a2547b330f6ab11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a2547b330f6ab11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a2547b330f6ab11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a2547b330f6ab11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a2547b330f6ab11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a2547b330f6ab11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a2547b330f6ab11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a2547b330f6ab11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a2547b330f6ab11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a2547b330f6ab11)]
    fn rust_2a2547b330f6ab11(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a2547b330f6ab11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a2547b330f6ab11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A2547B330F6AB11,
        GROUP_NAME,
        "count_rust_0_9a_f_0_2a2547b330f6ab11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a2547b330f6ab11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a2547b330f6ab11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a2547b330f6ab11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a2547b330f6ab11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a2547b330f6ab11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a2547b330f6ab11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a2547b330f6ab11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a2547b330f6ab11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a2547b330f6ab11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a2547b330f6ab11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a2547b330f6ab11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a2547b330f6ab11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a2547b330f6ab11)]
    fn reference_2a2547b330f6ab11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a2547b330f6ab11"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f38213695958d565(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F38213695958D565, GROUP_NAME, "count_dotnet_2_f38213695958d565")]
    #[bench::empty(args = (0usize), setup = setup_native_f38213695958d565)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f38213695958d565)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f38213695958d565)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f38213695958d565)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f38213695958d565)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f38213695958d565)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f38213695958d565)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f38213695958d565)]
    #[bench::space_run(args = (8usize), setup = setup_native_f38213695958d565)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f38213695958d565)]
    #[bench::alternating(args = (10usize), setup = setup_native_f38213695958d565)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f38213695958d565)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f38213695958d565)]
    fn native_f38213695958d565(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f38213695958d565"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f38213695958d565(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F38213695958D565, GROUP_NAME, "count_rust_2_f38213695958d565")]
    #[bench::empty(args = (0usize), setup = setup_rust_f38213695958d565)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f38213695958d565)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f38213695958d565)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f38213695958d565)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f38213695958d565)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f38213695958d565)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f38213695958d565)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f38213695958d565)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f38213695958d565)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f38213695958d565)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f38213695958d565)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f38213695958d565)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f38213695958d565)]
    fn rust_f38213695958d565(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f38213695958d565"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f38213695958d565(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F38213695958D565,
        GROUP_NAME,
        "count_rust_2_f38213695958d565"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f38213695958d565)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f38213695958d565)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f38213695958d565)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f38213695958d565)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f38213695958d565)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f38213695958d565)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f38213695958d565)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f38213695958d565)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f38213695958d565)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f38213695958d565)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f38213695958d565)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f38213695958d565)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f38213695958d565)]
    fn reference_f38213695958d565(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f38213695958d565"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_394ae6245c5f3a11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_394AE6245C5F3A11,
        GROUP_NAME,
        "count_rust_3_3_3_3_394ae6245c5f3a11"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_394ae6245c5f3a11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_394ae6245c5f3a11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_394ae6245c5f3a11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_394ae6245c5f3a11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_394ae6245c5f3a11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_394ae6245c5f3a11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_394ae6245c5f3a11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_394ae6245c5f3a11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_394ae6245c5f3a11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_394ae6245c5f3a11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_394ae6245c5f3a11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_394ae6245c5f3a11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_394ae6245c5f3a11)]
    fn rust_394ae6245c5f3a11(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_394ae6245c5f3a11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_394ae6245c5f3a11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_394AE6245C5F3A11,
        GROUP_NAME,
        "count_rust_3_3_3_3_394ae6245c5f3a11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_394ae6245c5f3a11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_394ae6245c5f3a11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_394ae6245c5f3a11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_394ae6245c5f3a11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_394ae6245c5f3a11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_394ae6245c5f3a11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_394ae6245c5f3a11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_394ae6245c5f3a11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_394ae6245c5f3a11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_394ae6245c5f3a11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_394ae6245c5f3a11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_394ae6245c5f3a11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_394ae6245c5f3a11)]
    fn reference_394ae6245c5f3a11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_394ae6245c5f3a11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23fbfa09152b60d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23FBFA09152B60D9,
        GROUP_NAME,
        "count_rust_3_3_3_3_23fbfa09152b60d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23fbfa09152b60d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23fbfa09152b60d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23fbfa09152b60d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23fbfa09152b60d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23fbfa09152b60d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23fbfa09152b60d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23fbfa09152b60d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23fbfa09152b60d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23fbfa09152b60d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23fbfa09152b60d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23fbfa09152b60d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23fbfa09152b60d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23fbfa09152b60d9)]
    fn rust_23fbfa09152b60d9(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23fbfa09152b60d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23fbfa09152b60d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23FBFA09152B60D9,
        GROUP_NAME,
        "count_rust_3_3_3_3_23fbfa09152b60d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23fbfa09152b60d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23fbfa09152b60d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23fbfa09152b60d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23fbfa09152b60d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23fbfa09152b60d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23fbfa09152b60d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23fbfa09152b60d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23fbfa09152b60d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23fbfa09152b60d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23fbfa09152b60d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23fbfa09152b60d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23fbfa09152b60d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23fbfa09152b60d9)]
    fn reference_23fbfa09152b60d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23fbfa09152b60d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27fc6b4c99ebf9a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27FC6B4C99EBF9A7,
        GROUP_NAME,
        "count_rust_0_9a_za_z_27fc6b4c99ebf9a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27fc6b4c99ebf9a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27fc6b4c99ebf9a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27fc6b4c99ebf9a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27fc6b4c99ebf9a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27fc6b4c99ebf9a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27fc6b4c99ebf9a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27fc6b4c99ebf9a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27fc6b4c99ebf9a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27fc6b4c99ebf9a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27fc6b4c99ebf9a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27fc6b4c99ebf9a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27fc6b4c99ebf9a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27fc6b4c99ebf9a7)]
    fn rust_27fc6b4c99ebf9a7(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27fc6b4c99ebf9a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27fc6b4c99ebf9a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27FC6B4C99EBF9A7,
        GROUP_NAME,
        "count_rust_0_9a_za_z_27fc6b4c99ebf9a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27fc6b4c99ebf9a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27fc6b4c99ebf9a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27fc6b4c99ebf9a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27fc6b4c99ebf9a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27fc6b4c99ebf9a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27fc6b4c99ebf9a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27fc6b4c99ebf9a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27fc6b4c99ebf9a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27fc6b4c99ebf9a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27fc6b4c99ebf9a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27fc6b4c99ebf9a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27fc6b4c99ebf9a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27fc6b4c99ebf9a7)]
    fn reference_27fc6b4c99ebf9a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27fc6b4c99ebf9a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28036f4c99f21f21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28036F4C99F21F21,
        GROUP_NAME,
        "count_rust_0_9a_za_z_28036f4c99f21f21"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28036f4c99f21f21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28036f4c99f21f21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28036f4c99f21f21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28036f4c99f21f21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28036f4c99f21f21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28036f4c99f21f21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28036f4c99f21f21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28036f4c99f21f21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28036f4c99f21f21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28036f4c99f21f21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28036f4c99f21f21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28036f4c99f21f21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28036f4c99f21f21)]
    fn rust_28036f4c99f21f21(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28036f4c99f21f21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28036f4c99f21f21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28036F4C99F21F21,
        GROUP_NAME,
        "count_rust_0_9a_za_z_28036f4c99f21f21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28036f4c99f21f21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28036f4c99f21f21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28036f4c99f21f21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28036f4c99f21f21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28036f4c99f21f21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28036f4c99f21f21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28036f4c99f21f21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28036f4c99f21f21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28036f4c99f21f21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28036f4c99f21f21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28036f4c99f21f21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28036f4c99f21f21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28036f4c99f21f21)]
    fn reference_28036f4c99f21f21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28036f4c99f21f21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3108944c9f27ea57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3108944C9F27EA57,
        GROUP_NAME,
        "count_rust_0_9a_za_z_3108944c9f27ea57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3108944c9f27ea57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3108944c9f27ea57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3108944c9f27ea57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3108944c9f27ea57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3108944c9f27ea57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3108944c9f27ea57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3108944c9f27ea57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3108944c9f27ea57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3108944c9f27ea57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3108944c9f27ea57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3108944c9f27ea57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3108944c9f27ea57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3108944c9f27ea57)]
    fn rust_3108944c9f27ea57(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3108944c9f27ea57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3108944c9f27ea57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3108944C9F27EA57,
        GROUP_NAME,
        "count_rust_0_9a_za_z_3108944c9f27ea57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3108944c9f27ea57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3108944c9f27ea57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3108944c9f27ea57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3108944c9f27ea57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3108944c9f27ea57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3108944c9f27ea57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3108944c9f27ea57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3108944c9f27ea57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3108944c9f27ea57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3108944c9f27ea57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3108944c9f27ea57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3108944c9f27ea57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3108944c9f27ea57)]
    fn reference_3108944c9f27ea57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3108944c9f27ea57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3126984c9f40eeb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3126984C9F40EEB2,
        GROUP_NAME,
        "count_rust_0_9a_za_z_3126984c9f40eeb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3126984c9f40eeb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3126984c9f40eeb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3126984c9f40eeb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3126984c9f40eeb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3126984c9f40eeb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3126984c9f40eeb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3126984c9f40eeb2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3126984c9f40eeb2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3126984c9f40eeb2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3126984c9f40eeb2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3126984c9f40eeb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3126984c9f40eeb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3126984c9f40eeb2)]
    fn rust_3126984c9f40eeb2(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3126984c9f40eeb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3126984c9f40eeb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3126984C9F40EEB2,
        GROUP_NAME,
        "count_rust_0_9a_za_z_3126984c9f40eeb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3126984c9f40eeb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3126984c9f40eeb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3126984c9f40eeb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3126984c9f40eeb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3126984c9f40eeb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3126984c9f40eeb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3126984c9f40eeb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3126984c9f40eeb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3126984c9f40eeb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3126984c9f40eeb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3126984c9f40eeb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3126984c9f40eeb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3126984c9f40eeb2)]
    fn reference_3126984c9f40eeb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3126984c9f40eeb2"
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
                criterion::BenchmarkId::new(NATIVE_D683BC802145AB4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d683bc802145ab4f(regime);
                    bencher.iter(|| native_d683bc802145ab4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D683BC802145AB4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d683bc802145ab4f(regime);
                    bencher.iter(|| rust_d683bc802145ab4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D683BC802145AB4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d683bc802145ab4f(regime);
                    bencher.iter(|| reference_d683bc802145ab4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8BCB3A89576C58FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8bcb3a89576c58fc(regime);
                    bencher.iter(|| native_8bcb3a89576c58fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8BCB3A89576C58FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8bcb3a89576c58fc(regime);
                    bencher.iter(|| rust_8bcb3a89576c58fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BCB3A89576C58FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8bcb3a89576c58fc(regime);
                    bencher.iter(|| reference_8bcb3a89576c58fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5567439DE4CCA9D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5567439de4cca9d9(regime);
                    bencher.iter(|| native_5567439de4cca9d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5567439DE4CCA9D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5567439de4cca9d9(regime);
                    bencher.iter(|| rust_5567439de4cca9d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5567439DE4CCA9D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5567439de4cca9d9(regime);
                    bencher.iter(|| reference_5567439de4cca9d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63A48C2556C78DED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63a48c2556c78ded(regime);
                    bencher.iter(|| native_63a48c2556c78ded(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63A48C2556C78DED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63a48c2556c78ded(regime);
                    bencher.iter(|| rust_63a48c2556c78ded(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63A48C2556C78DED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63a48c2556c78ded(regime);
                    bencher.iter(|| reference_63a48c2556c78ded(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C697F85ED3095CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c697f85ed3095ce(regime);
                    bencher.iter(|| native_2c697f85ed3095ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C697F85ED3095CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c697f85ed3095ce(regime);
                    bencher.iter(|| rust_2c697f85ed3095ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C697F85ED3095CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c697f85ed3095ce(regime);
                    bencher.iter(|| reference_2c697f85ed3095ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2F883D3D0A27D06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2f883d3d0a27d06(regime);
                    bencher.iter(|| rust_c2f883d3d0a27d06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2F883D3D0A27D06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2f883d3d0a27d06(regime);
                    bencher.iter(|| reference_c2f883d3d0a27d06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_810BE41769D356B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_810be41769d356b0(regime);
                    bencher.iter(|| native_810be41769d356b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_810BE41769D356B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_810be41769d356b0(regime);
                    bencher.iter(|| rust_810be41769d356b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_810BE41769D356B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_810be41769d356b0(regime);
                    bencher.iter(|| reference_810be41769d356b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E00B6216C60682B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e00b6216c60682b(regime);
                    bencher.iter(|| native_5e00b6216c60682b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E00B6216C60682B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e00b6216c60682b(regime);
                    bencher.iter(|| rust_5e00b6216c60682b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E00B6216C60682B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e00b6216c60682b(regime);
                    bencher.iter(|| reference_5e00b6216c60682b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FAA50D11F0F0D1DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_faa50d11f0f0d1db(regime);
                    bencher.iter(|| native_faa50d11f0f0d1db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAA50D11F0F0D1DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_faa50d11f0f0d1db(regime);
                    bencher.iter(|| rust_faa50d11f0f0d1db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAA50D11F0F0D1DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_faa50d11f0f0d1db(regime);
                    bencher.iter(|| reference_faa50d11f0f0d1db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05ED3EB7D8F43283.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05ed3eb7d8f43283(regime);
                    bencher.iter(|| native_05ed3eb7d8f43283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_05ED3EB7D8F43283.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_05ed3eb7d8f43283(regime);
                    bencher.iter(|| rust_05ed3eb7d8f43283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05ED3EB7D8F43283.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05ed3eb7d8f43283(regime);
                    bencher.iter(|| reference_05ed3eb7d8f43283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_87539919F0BFE0D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_87539919f0bfe0d3(regime);
                    bencher.iter(|| native_87539919f0bfe0d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87539919F0BFE0D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87539919f0bfe0d3(regime);
                    bencher.iter(|| rust_87539919f0bfe0d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87539919F0BFE0D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87539919f0bfe0d3(regime);
                    bencher.iter(|| reference_87539919f0bfe0d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B29CCB6A47891671.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b29ccb6a47891671(regime);
                    bencher.iter(|| native_b29ccb6a47891671(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B29CCB6A47891671.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b29ccb6a47891671(regime);
                    bencher.iter(|| rust_b29ccb6a47891671(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B29CCB6A47891671.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b29ccb6a47891671(regime);
                    bencher.iter(|| reference_b29ccb6a47891671(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1345CCE32E49155.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1345cce32e49155(regime);
                    bencher.iter(|| native_b1345cce32e49155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1345CCE32E49155.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1345cce32e49155(regime);
                    bencher.iter(|| rust_b1345cce32e49155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1345CCE32E49155.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1345cce32e49155(regime);
                    bencher.iter(|| reference_b1345cce32e49155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF8D1C0147F85063.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff8d1c0147f85063(regime);
                    bencher.iter(|| native_ff8d1c0147f85063(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF8D1C0147F85063.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff8d1c0147f85063(regime);
                    bencher.iter(|| rust_ff8d1c0147f85063(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF8D1C0147F85063.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff8d1c0147f85063(regime);
                    bencher.iter(|| reference_ff8d1c0147f85063(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EEE2D4FF1D4048BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eee2d4ff1d4048bf(regime);
                    bencher.iter(|| native_eee2d4ff1d4048bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EEE2D4FF1D4048BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eee2d4ff1d4048bf(regime);
                    bencher.iter(|| rust_eee2d4ff1d4048bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEE2D4FF1D4048BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eee2d4ff1d4048bf(regime);
                    bencher.iter(|| reference_eee2d4ff1d4048bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A72E2CEFF045D2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a72e2ceff045d2f(regime);
                    bencher.iter(|| native_8a72e2ceff045d2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A72E2CEFF045D2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a72e2ceff045d2f(regime);
                    bencher.iter(|| rust_8a72e2ceff045d2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A72E2CEFF045D2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a72e2ceff045d2f(regime);
                    bencher.iter(|| reference_8a72e2ceff045d2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_60BED8C1B71A9A4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_60bed8c1b71a9a4c(regime);
                    bencher.iter(|| native_60bed8c1b71a9a4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60BED8C1B71A9A4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60bed8c1b71a9a4c(regime);
                    bencher.iter(|| rust_60bed8c1b71a9a4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60BED8C1B71A9A4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60bed8c1b71a9a4c(regime);
                    bencher.iter(|| reference_60bed8c1b71a9a4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8F2FC49254FDE5C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8f2fc49254fde5c2(regime);
                    bencher.iter(|| native_8f2fc49254fde5c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F2FC49254FDE5C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f2fc49254fde5c2(regime);
                    bencher.iter(|| rust_8f2fc49254fde5c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F2FC49254FDE5C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f2fc49254fde5c2(regime);
                    bencher.iter(|| reference_8f2fc49254fde5c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C624788C37E56ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c624788c37e56ed(regime);
                    bencher.iter(|| native_9c624788c37e56ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C624788C37E56ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c624788c37e56ed(regime);
                    bencher.iter(|| rust_9c624788c37e56ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C624788C37E56ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c624788c37e56ed(regime);
                    bencher.iter(|| reference_9c624788c37e56ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36977A6C606EA5D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36977a6c606ea5d8(regime);
                    bencher.iter(|| native_36977a6c606ea5d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36977A6C606EA5D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36977a6c606ea5d8(regime);
                    bencher.iter(|| rust_36977a6c606ea5d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36977A6C606EA5D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36977a6c606ea5d8(regime);
                    bencher.iter(|| reference_36977a6c606ea5d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_102A7FFC19AD6E5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_102a7ffc19ad6e5b(regime);
                    bencher.iter(|| native_102a7ffc19ad6e5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_102A7FFC19AD6E5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_102a7ffc19ad6e5b(regime);
                    bencher.iter(|| rust_102a7ffc19ad6e5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_102A7FFC19AD6E5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_102a7ffc19ad6e5b(regime);
                    bencher.iter(|| reference_102a7ffc19ad6e5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_818D3332CE132867.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_818d3332ce132867(regime);
                    bencher.iter(|| native_818d3332ce132867(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_818D3332CE132867.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_818d3332ce132867(regime);
                    bencher.iter(|| rust_818d3332ce132867(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_818D3332CE132867.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_818d3332ce132867(regime);
                    bencher.iter(|| reference_818d3332ce132867(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A3A1C2BE15AE8B36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a3a1c2be15ae8b36(regime);
                    bencher.iter(|| native_a3a1c2be15ae8b36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3A1C2BE15AE8B36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3a1c2be15ae8b36(regime);
                    bencher.iter(|| rust_a3a1c2be15ae8b36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3A1C2BE15AE8B36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3a1c2be15ae8b36(regime);
                    bencher.iter(|| reference_a3a1c2be15ae8b36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A806B8543031D212.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a806b8543031d212(regime);
                    bencher.iter(|| native_a806b8543031d212(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A806B8543031D212.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a806b8543031d212(regime);
                    bencher.iter(|| rust_a806b8543031d212(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A806B8543031D212.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a806b8543031d212(regime);
                    bencher.iter(|| reference_a806b8543031d212(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A2547B330F6AB11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a2547b330f6ab11(regime);
                    bencher.iter(|| native_2a2547b330f6ab11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A2547B330F6AB11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a2547b330f6ab11(regime);
                    bencher.iter(|| rust_2a2547b330f6ab11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A2547B330F6AB11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a2547b330f6ab11(regime);
                    bencher.iter(|| reference_2a2547b330f6ab11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F38213695958D565.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f38213695958d565(regime);
                    bencher.iter(|| native_f38213695958d565(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F38213695958D565.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f38213695958d565(regime);
                    bencher.iter(|| rust_f38213695958d565(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F38213695958D565.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f38213695958d565(regime);
                    bencher.iter(|| reference_f38213695958d565(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_394AE6245C5F3A11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_394ae6245c5f3a11(regime);
                    bencher.iter(|| rust_394ae6245c5f3a11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_394AE6245C5F3A11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_394ae6245c5f3a11(regime);
                    bencher.iter(|| reference_394ae6245c5f3a11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23FBFA09152B60D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23fbfa09152b60d9(regime);
                    bencher.iter(|| rust_23fbfa09152b60d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23FBFA09152B60D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23fbfa09152b60d9(regime);
                    bencher.iter(|| reference_23fbfa09152b60d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27FC6B4C99EBF9A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27fc6b4c99ebf9a7(regime);
                    bencher.iter(|| rust_27fc6b4c99ebf9a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27FC6B4C99EBF9A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27fc6b4c99ebf9a7(regime);
                    bencher.iter(|| reference_27fc6b4c99ebf9a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28036F4C99F21F21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28036f4c99f21f21(regime);
                    bencher.iter(|| rust_28036f4c99f21f21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28036F4C99F21F21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28036f4c99f21f21(regime);
                    bencher.iter(|| reference_28036f4c99f21f21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3108944C9F27EA57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3108944c9f27ea57(regime);
                    bencher.iter(|| rust_3108944c9f27ea57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3108944C9F27EA57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3108944c9f27ea57(regime);
                    bencher.iter(|| reference_3108944c9f27ea57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3126984C9F40EEB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3126984c9f40eeb2(regime);
                    bencher.iter(|| rust_3126984c9f40eeb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3126984C9F40EEB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3126984c9f40eeb2(regime);
                    bencher.iter(|| reference_3126984c9f40eeb2(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_D683BC802145AB4F , RUST_D683BC802145AB4F , REFERENCE_D683BC802145AB4F , NATIVE_8BCB3A89576C58FC , RUST_8BCB3A89576C58FC , REFERENCE_8BCB3A89576C58FC , NATIVE_5567439DE4CCA9D9 , RUST_5567439DE4CCA9D9 , REFERENCE_5567439DE4CCA9D9 , NATIVE_63A48C2556C78DED , RUST_63A48C2556C78DED , REFERENCE_63A48C2556C78DED , NATIVE_2C697F85ED3095CE , RUST_2C697F85ED3095CE , REFERENCE_2C697F85ED3095CE , RUST_C2F883D3D0A27D06 , REFERENCE_C2F883D3D0A27D06 , NATIVE_810BE41769D356B0 , RUST_810BE41769D356B0 , REFERENCE_810BE41769D356B0 , NATIVE_5E00B6216C60682B , RUST_5E00B6216C60682B , REFERENCE_5E00B6216C60682B , NATIVE_FAA50D11F0F0D1DB , RUST_FAA50D11F0F0D1DB , REFERENCE_FAA50D11F0F0D1DB , NATIVE_05ED3EB7D8F43283 , RUST_05ED3EB7D8F43283 , REFERENCE_05ED3EB7D8F43283 , NATIVE_87539919F0BFE0D3 , RUST_87539919F0BFE0D3 , REFERENCE_87539919F0BFE0D3 , NATIVE_B29CCB6A47891671 , RUST_B29CCB6A47891671 , REFERENCE_B29CCB6A47891671 , NATIVE_B1345CCE32E49155 , RUST_B1345CCE32E49155 , REFERENCE_B1345CCE32E49155 , NATIVE_FF8D1C0147F85063 , RUST_FF8D1C0147F85063 , REFERENCE_FF8D1C0147F85063 , NATIVE_EEE2D4FF1D4048BF , RUST_EEE2D4FF1D4048BF , REFERENCE_EEE2D4FF1D4048BF , NATIVE_8A72E2CEFF045D2F , RUST_8A72E2CEFF045D2F , REFERENCE_8A72E2CEFF045D2F , NATIVE_60BED8C1B71A9A4C , RUST_60BED8C1B71A9A4C , REFERENCE_60BED8C1B71A9A4C , NATIVE_8F2FC49254FDE5C2 , RUST_8F2FC49254FDE5C2 , REFERENCE_8F2FC49254FDE5C2 , NATIVE_9C624788C37E56ED , RUST_9C624788C37E56ED , REFERENCE_9C624788C37E56ED , NATIVE_36977A6C606EA5D8 , RUST_36977A6C606EA5D8 , REFERENCE_36977A6C606EA5D8 , NATIVE_102A7FFC19AD6E5B , RUST_102A7FFC19AD6E5B , REFERENCE_102A7FFC19AD6E5B , NATIVE_818D3332CE132867 , RUST_818D3332CE132867 , REFERENCE_818D3332CE132867 , NATIVE_A3A1C2BE15AE8B36 , RUST_A3A1C2BE15AE8B36 , REFERENCE_A3A1C2BE15AE8B36 , NATIVE_A806B8543031D212 , RUST_A806B8543031D212 , REFERENCE_A806B8543031D212 , NATIVE_2A2547B330F6AB11 , RUST_2A2547B330F6AB11 , REFERENCE_2A2547B330F6AB11 , NATIVE_F38213695958D565 , RUST_F38213695958D565 , REFERENCE_F38213695958D565 , RUST_394AE6245C5F3A11 , REFERENCE_394AE6245C5F3A11 , RUST_23FBFA09152B60D9 , REFERENCE_23FBFA09152B60D9 , RUST_27FC6B4C99EBF9A7 , REFERENCE_27FC6B4C99EBF9A7 , RUST_28036F4C99F21F21 , REFERENCE_28036F4C99F21F21 , RUST_3108944C9F27EA57 , REFERENCE_3108944C9F27EA57 , RUST_3126984C9F40EEB2 , REFERENCE_3126984C9F40EEB2] , } , } ,);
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
