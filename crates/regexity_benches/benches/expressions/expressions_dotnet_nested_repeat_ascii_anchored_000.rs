//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_nested_repeat_ascii_anchored_000";
regexity::regex!(
    Native0,
    "^([0-9a-zA-Z-]+(?:\\.[0-9a-zA-Z-]+)*)$",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^([0-9a-zA-Z-]+(?:\\.[0-9a-zA-Z-]+)*)$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(?<datetime>[0-9]{4}-[01][0-9]-[0-3][0-9]T[012][0-9]:[0-5][0-9]:[0-5][0-9])(?<subseconds>\\.[0-9]{1,9})?(?<offset>(Z|[+-][0-1][0-9]:[0-5][0-9]))$",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(?<datetime>[0-9]{4}-[01][0-9]-[0-3][0-9]T[012][0-9]:[0-5][0-9]:[0-5][0-9])(?<subseconds>\\.[0-9]{1,9})?(?<offset>(Z|[+-][0-1][0-9]:[0-5][0-9]))$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(([0-9a-fA-F]{1,4}:){7,7}[0-9a-fA-F]{1,4}|([0-9a-fA-F]{1,4}:){1,7}:|([0-9a-fA-F]{1,4}:){1,6}:[0-9a-fA-F]{1,4}|([0-9a-fA-F]{1,4}:){1,5}(:[0-9a-fA-F]{1,4}){1,2}|([0-9a-fA-F]{1,4}:){1,4}(:[0-9a-fA-F]{1,4}){1,3}|([0-9a-fA-F]{1,4}:){1,3}(:[0-9a-fA-F]{1,4}){1,4}|([0-9a-fA-F]{1,4}:){1,2}(:[0-9a-fA-F]{1,4}){1,5}|[0-9a-fA-F]{1,4}:((:[0-9a-fA-F]{1,4}){1,6})|:((:[0-9a-fA-F]{1,4}){1,7}|:)|fe80:(:[0-9a-fA-F]{0,4}){0,4}%[0-9a-zA-Z]{1,}|::(ffff(:0{1,4}){0,1}:){0,1}((25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])\\.){3,3}(25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])|([0-9a-fA-F]{1,4}:){1,4}:((25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])\\.){3,3}(25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9]))$",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(([0-9a-fA-F]{1,4}:){7,7}[0-9a-fA-F]{1,4}|([0-9a-fA-F]{1,4}:){1,7}:|([0-9a-fA-F]{1,4}:){1,6}:[0-9a-fA-F]{1,4}|([0-9a-fA-F]{1,4}:){1,5}(:[0-9a-fA-F]{1,4}){1,2}|([0-9a-fA-F]{1,4}:){1,4}(:[0-9a-fA-F]{1,4}){1,3}|([0-9a-fA-F]{1,4}:){1,3}(:[0-9a-fA-F]{1,4}){1,4}|([0-9a-fA-F]{1,4}:){1,2}(:[0-9a-fA-F]{1,4}){1,5}|[0-9a-fA-F]{1,4}:((:[0-9a-fA-F]{1,4}){1,6})|:((:[0-9a-fA-F]{1,4}){1,7}|:)|fe80:(:[0-9a-fA-F]{0,4}){0,4}%[0-9a-zA-Z]{1,}|::(ffff(:0{1,4}){0,1}:){0,1}((25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])\\.){3,3}(25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])|([0-9a-fA-F]{1,4}:){1,4}:((25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])\\.){3,3}(25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9]))$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[a-z]([a-z0-9_]*[a-z0-9])?$", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[a-z]([a-z0-9_]*[a-z0-9])?$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[a-z]{2}(?:-[A-Z]{2})?$", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[a-z]{2}(?:-[A-Z]{2})?$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(?<sign>-)?(?<int>[0-9]{1,12})(?<subseconds>\\.[0-9]{1,9})?s$",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^(?<sign>-)?(?<int>[0-9]{1,12})(?<subseconds>\\.[0-9]{1,9})?s$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^(?:[uU]\\+)?(?:([0-9a-fA-F](?:[0-9a-fA-F?]{1,5})?))$",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^(?:[uU]\\+)?(?:([0-9a-fA-F](?:[0-9a-fA-F?]{1,5})?))$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^[-+]?(\\.[0-9]+|[0-9]+(\\.[0-9]*)?)([eE][-+]?[0-9]+)?$",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^[-+]?(\\.[0-9]+|[0-9]+(\\.[0-9]*)?)([eE][-+]?[0-9]+)?$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^#?([0-9A-Fa-f]{3}){1,2}$", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^#?([0-9A-Fa-f]{3}){1,2}$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(?:#|0x)?((?:[0-9A-F]{2}){3})$", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(?:#|0x)?((?:[0-9A-F]{2}){3})$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^#tab\\/(?<id>[a-zA-Z0-9\\-]+(?:\\+[a-zA-Z0-9\\-]+)*)(?:\\/(?<condition>[a-zA-Z0-9\\-]+)?)?$",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^#tab\\/(?<id>[a-zA-Z0-9\\-]+(?:\\+[a-zA-Z0-9\\-]+)*)(?:\\/(?<condition>[a-zA-Z0-9\\-]+)?)?$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6}([0-9a-fA-F]{2})?)$",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6}([0-9a-fA-F]{2})?)$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^dtmi:[A-Za-z](?:[A-Za-z0-9_]*[A-Za-z0-9])?(?::[A-Za-z](?:[A-Za-z0-9_]*[A-Za-z0-9])?)*(?:;[1-9][0-9]{0,8}(?:\\.[1-9][0-9]{0,5})?)?$",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^dtmi:[A-Za-z](?:[A-Za-z0-9_]*[A-Za-z0-9])?(?::[A-Za-z](?:[A-Za-z0-9_]*[A-Za-z0-9])?)*(?:;[1-9][0-9]{0,8}(?:\\.[1-9][0-9]{0,5})?)?$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^\\\\((?<StoreLocation>CurrentUser|LocalMachine)(\\\\(?<StoreName>[a-zA-Z]+)(\\\\(?<Thumbprint>[0-9a-f]{40}))?)?)?$",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^\\\\((?<StoreLocation>CurrentUser|LocalMachine)(\\\\(?<StoreName>[a-zA-Z]+)(\\\\(?<Thumbprint>[0-9a-f]{40}))?)?)?$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^ffmpeg version n?((?:[0-9]+\\.?)+)",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^ffmpeg version n?((?:[0-9]+\\.?)+)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\b[a-zA-Z0-9]([a-zA-Z0-9._%-]*[a-zA-Z0-9])?@[a-zA-Z0-9]([a-zA-Z0-9.-]*[a-zA-Z0-9])?\\.[a-zA-Z]{2,}\\b",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\b[a-zA-Z0-9]([a-zA-Z0-9._%-]*[a-zA-Z0-9])?@[a-zA-Z0-9]([a-zA-Z0-9.-]*[a-zA-Z0-9])?\\.[a-zA-Z]{2,}\\b",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\b(?:[0-9A-Fa-f]{2}[:-]){5}(?:[0-9A-Fa-f]{2}|[0-9A-Fa-f]{1,2})\\b",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\b(?:[0-9A-Fa-f]{2}[:-]){5}(?:[0-9A-Fa-f]{2}|[0-9A-Fa-f]{1,2})\\b",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\b(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\\b",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\b(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\\b",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
static ENTRIES: [support::Entry; 18usize] = [
    support::Entry {
        local: 0usize,
        index: 9690usize,
        id: "c68ea6e6bd0cd7a6",
        pattern: "^([0-9a-zA-Z-]+(?:\\.[0-9a-zA-Z-]+)*)$",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/engine/PSVersionInfo.cs",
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
        index: 9340usize,
        id: "4960361c611203d4",
        pattern: "^(?<datetime>[0-9]{4}-[01][0-9]-[0-3][0-9]T[012][0-9]:[0-5][0-9]:[0-5][0-9])(?<subseconds>\\.[0-9]{1,9})?(?<offset>(Z|[+-][0-1][0-9]:[0-5][0-9]))$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/aspnetcore/blob/d013315aeca63d9ade8a0e70f7d28b64582b6346/src/Grpc/JsonTranscoding/src/Shared/Legacy.cs",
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
        index: 8798usize,
        id: "1529deeae27cacc1",
        pattern: "^(([0-9a-fA-F]{1,4}:){7,7}[0-9a-fA-F]{1,4}|([0-9a-fA-F]{1,4}:){1,7}:|([0-9a-fA-F]{1,4}:){1,6}:[0-9a-fA-F]{1,4}|([0-9a-fA-F]{1,4}:){1,5}(:[0-9a-fA-F]{1,4}){1,2}|([0-9a-fA-F]{1,4}:){1,4}(:[0-9a-fA-F]{1,4}){1,3}|([0-9a-fA-F]{1,4}:){1,3}(:[0-9a-fA-F]{1,4}){1,4}|([0-9a-fA-F]{1,4}:){1,2}(:[0-9a-fA-F]{1,4}){1,5}|[0-9a-fA-F]{1,4}:((:[0-9a-fA-F]{1,4}){1,6})|:((:[0-9a-fA-F]{1,4}){1,7}|:)|fe80:(:[0-9a-fA-F]{0,4}){0,4}%[0-9a-zA-Z]{1,}|::(ffff(:0{1,4}){0,1}:){0,1}((25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])\\.){3,3}(25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])|([0-9a-fA-F]{1,4}:){1,4}:((25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])\\.){3,3}(25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9]))$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/Hosts/HostsUILib/Helpers/ValidationHelper.cs",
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
        index: 11613usize,
        id: "9ff1772725513c8e",
        pattern: "^[a-z]([a-z0-9_]*[a-z0-9])?$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/maui/blob/90afade36f072e82f5918ebaf91427fb42310caa/src/SingleProject/Resizetizer/src/Utils.cs",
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
        index: 11655usize,
        id: "81d0a0836eff2003",
        pattern: "^[a-z]{2}(?:-[A-Z]{2})?$",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.Setup/Program.cs",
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
        index: 9383usize,
        id: "7d77f4f8f2a38a6a",
        pattern: "^(?<sign>-)?(?<int>[0-9]{1,12})(?<subseconds>\\.[0-9]{1,9})?s$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/aspnetcore/blob/d013315aeca63d9ade8a0e70f7d28b64582b6346/src/Grpc/JsonTranscoding/src/Shared/Legacy.cs",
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
        index: 9162usize,
        id: "9dc9f7e36fc186f6",
        pattern: "^(?:[uU]\\+)?(?:([0-9a-fA-F](?:[0-9a-fA-F?]{1,5})?))$",
        engine: ".NET Regex",
        url: "https://github.com/AvaloniaUI/Avalonia/blob/27667c71d0cf90b38bb185f11173788a614d9dd3/src/Avalonia.Base/Media/UnicodeRange.cs",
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
        index: 10987usize,
        id: "03cc94125a67a871",
        pattern: "^[-+]?(\\.[0-9]+|[0-9]+(\\.[0-9]*)?)([eE][-+]?[0-9]+)?$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.YamlSerialization/Helpers/Regexes.cs",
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
        index: 8683usize,
        id: "373aa12d53e94220",
        pattern: "^#?([0-9A-Fa-f]{3}){1,2}$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/colorPicker/ColorPickerUI/Controls/ColorPickerControl.xaml.cs",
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
        index: 9010usize,
        id: "d3f50491aba13c43",
        pattern: "^(?:#|0x)?((?:[0-9A-F]{2}){3})$",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.HelpersLib/Helpers/ColorHelpers.cs",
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
        index: 8697usize,
        id: "350aa2c4e4408fd2",
        pattern: "^#tab\\/(?<id>[a-zA-Z0-9\\-]+(?:\\+[a-zA-Z0-9\\-]+)*)(?:\\/(?<condition>[a-zA-Z0-9\\-]+)?)?$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.MarkdigEngine.Extensions/Aggregator/TabGroupAggregator.cs",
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
        index: 8675usize,
        id: "958c27f9df782c6e",
        pattern: "^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6}([0-9a-fA-F]{2})?)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/maui/blob/90afade36f072e82f5918ebaf91427fb42310caa/src/Controls/src/Core.Design/ColorDesignTypeConverter.cs",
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
        index: 12483usize,
        id: "1a9489ffc1691009",
        pattern: "^dtmi:[A-Za-z](?:[A-Za-z0-9_]*[A-Za-z0-9])?(?::[A-Za-z](?:[A-Za-z0-9_]*[A-Za-z0-9])?)*(?:;[1-9][0-9]{0,8}(?:\\.[1-9][0-9]{0,5})?)?$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-sdk-for-net/blob/7e3ea53d6440b00c236e568a6398be0ecbd9b932/sdk/modelsrepository/Azure.IoT.ModelsRepository/src/DtmiConventions.cs",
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
        index: 11931usize,
        id: "6a3e305ad28e6ea1",
        pattern: "^\\\\((?<StoreLocation>CurrentUser|LocalMachine)(\\\\(?<StoreName>[a-zA-Z]+)(\\\\(?<Thumbprint>[0-9a-f]{40}))?)?)?$",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/Microsoft.PowerShell.Security/security/CertificateProvider.cs",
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
        index: 12508usize,
        id: "b4cc938154b43d1d",
        pattern: "^ffmpeg version n?((?:[0-9]+\\.?)+)",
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
        index: 7835usize,
        id: "a258b08140ab6ba3",
        pattern: "\\b[a-zA-Z0-9]([a-zA-Z0-9._%-]*[a-zA-Z0-9])?@[a-zA-Z0-9]([a-zA-Z0-9.-]*[a-zA-Z0-9])?\\.[a-zA-Z]{2,}\\b",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/Microsoft.CmdPal.Common/Services/Sanitizer/PiiRuleProvider.cs",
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
        index: 7602usize,
        id: "187521e2bf67c9b0",
        pattern: "\\b(?:[0-9A-Fa-f]{2}[:-]){5}(?:[0-9A-Fa-f]{2}|[0-9A-Fa-f]{1,2})\\b",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/Microsoft.CmdPal.Common/Services/Sanitizer/NetworkRuleProvider.cs",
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
        index: 7581usize,
        id: "b0082435fbd4b2e4",
        pattern: "\\b(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\\b",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/Microsoft.CmdPal.Common/Services/Sanitizer/NetworkRuleProvider.cs",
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
];
mod measurements {
    use super::*;
    fn setup_native_c68ea6e6bd0cd7a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C68EA6E6BD0CD7A6,
        GROUP_NAME,
        "count_dotnet_0_9a_za_z_c68ea6e6bd0cd7a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c68ea6e6bd0cd7a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c68ea6e6bd0cd7a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c68ea6e6bd0cd7a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c68ea6e6bd0cd7a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c68ea6e6bd0cd7a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c68ea6e6bd0cd7a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c68ea6e6bd0cd7a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c68ea6e6bd0cd7a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_c68ea6e6bd0cd7a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c68ea6e6bd0cd7a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_c68ea6e6bd0cd7a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c68ea6e6bd0cd7a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c68ea6e6bd0cd7a6)]
    fn native_c68ea6e6bd0cd7a6(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c68ea6e6bd0cd7a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c68ea6e6bd0cd7a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C68EA6E6BD0CD7A6,
        GROUP_NAME,
        "count_rust_0_9a_za_z_c68ea6e6bd0cd7a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c68ea6e6bd0cd7a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c68ea6e6bd0cd7a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c68ea6e6bd0cd7a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c68ea6e6bd0cd7a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c68ea6e6bd0cd7a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c68ea6e6bd0cd7a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c68ea6e6bd0cd7a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c68ea6e6bd0cd7a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c68ea6e6bd0cd7a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c68ea6e6bd0cd7a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c68ea6e6bd0cd7a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c68ea6e6bd0cd7a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c68ea6e6bd0cd7a6)]
    fn rust_c68ea6e6bd0cd7a6(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c68ea6e6bd0cd7a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c68ea6e6bd0cd7a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C68EA6E6BD0CD7A6,
        GROUP_NAME,
        "count_rust_0_9a_za_z_c68ea6e6bd0cd7a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c68ea6e6bd0cd7a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c68ea6e6bd0cd7a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c68ea6e6bd0cd7a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c68ea6e6bd0cd7a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c68ea6e6bd0cd7a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c68ea6e6bd0cd7a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c68ea6e6bd0cd7a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c68ea6e6bd0cd7a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c68ea6e6bd0cd7a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c68ea6e6bd0cd7a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c68ea6e6bd0cd7a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c68ea6e6bd0cd7a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c68ea6e6bd0cd7a6)]
    fn reference_c68ea6e6bd0cd7a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c68ea6e6bd0cd7a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4960361c611203d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4960361C611203D4,
        GROUP_NAME,
        "count_dotnet_datetime_0_9_4_4960361c611203d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4960361c611203d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4960361c611203d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4960361c611203d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4960361c611203d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4960361c611203d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4960361c611203d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4960361c611203d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4960361c611203d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_4960361c611203d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4960361c611203d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_4960361c611203d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4960361c611203d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4960361c611203d4)]
    fn native_4960361c611203d4(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4960361c611203d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4960361c611203d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4960361C611203D4,
        GROUP_NAME,
        "count_rust_datetime_0_9_4_4960361c611203d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4960361c611203d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4960361c611203d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4960361c611203d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4960361c611203d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4960361c611203d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4960361c611203d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4960361c611203d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4960361c611203d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4960361c611203d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4960361c611203d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4960361c611203d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4960361c611203d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4960361c611203d4)]
    fn rust_4960361c611203d4(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4960361c611203d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4960361c611203d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4960361C611203D4,
        GROUP_NAME,
        "count_rust_datetime_0_9_4_4960361c611203d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4960361c611203d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4960361c611203d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4960361c611203d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4960361c611203d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4960361c611203d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4960361c611203d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4960361c611203d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4960361c611203d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4960361c611203d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4960361c611203d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4960361c611203d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4960361c611203d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4960361c611203d4)]
    fn reference_4960361c611203d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4960361c611203d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1529deeae27cacc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1529DEEAE27CACC1,
        GROUP_NAME,
        "count_dotnet_0_9a_fa_f_1529deeae27cacc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1529deeae27cacc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1529deeae27cacc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1529deeae27cacc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1529deeae27cacc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1529deeae27cacc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1529deeae27cacc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1529deeae27cacc1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1529deeae27cacc1)]
    #[bench::space_run(args = (8usize), setup = setup_native_1529deeae27cacc1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1529deeae27cacc1)]
    #[bench::alternating(args = (10usize), setup = setup_native_1529deeae27cacc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1529deeae27cacc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1529deeae27cacc1)]
    fn native_1529deeae27cacc1(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1529deeae27cacc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1529deeae27cacc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1529DEEAE27CACC1,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_1529deeae27cacc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1529deeae27cacc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1529deeae27cacc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1529deeae27cacc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1529deeae27cacc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1529deeae27cacc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1529deeae27cacc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1529deeae27cacc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1529deeae27cacc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1529deeae27cacc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1529deeae27cacc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1529deeae27cacc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1529deeae27cacc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1529deeae27cacc1)]
    fn rust_1529deeae27cacc1(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1529deeae27cacc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1529deeae27cacc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1529DEEAE27CACC1,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_1529deeae27cacc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1529deeae27cacc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1529deeae27cacc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1529deeae27cacc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1529deeae27cacc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1529deeae27cacc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1529deeae27cacc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1529deeae27cacc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1529deeae27cacc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1529deeae27cacc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1529deeae27cacc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1529deeae27cacc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1529deeae27cacc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1529deeae27cacc1)]
    fn reference_1529deeae27cacc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1529deeae27cacc1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9ff1772725513c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9FF1772725513C8E,
        GROUP_NAME,
        "count_dotnet_a_z_a_z0_9ff1772725513c8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9ff1772725513c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9ff1772725513c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9ff1772725513c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9ff1772725513c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9ff1772725513c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9ff1772725513c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9ff1772725513c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9ff1772725513c8e)]
    #[bench::space_run(args = (8usize), setup = setup_native_9ff1772725513c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9ff1772725513c8e)]
    #[bench::alternating(args = (10usize), setup = setup_native_9ff1772725513c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9ff1772725513c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9ff1772725513c8e)]
    fn native_9ff1772725513c8e(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9ff1772725513c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ff1772725513c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9FF1772725513C8E,
        GROUP_NAME,
        "count_rust_a_z_a_z0_9ff1772725513c8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ff1772725513c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ff1772725513c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ff1772725513c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ff1772725513c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ff1772725513c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ff1772725513c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ff1772725513c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ff1772725513c8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ff1772725513c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ff1772725513c8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ff1772725513c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ff1772725513c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ff1772725513c8e)]
    fn rust_9ff1772725513c8e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ff1772725513c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ff1772725513c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FF1772725513C8E,
        GROUP_NAME,
        "count_rust_a_z_a_z0_9ff1772725513c8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ff1772725513c8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ff1772725513c8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ff1772725513c8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ff1772725513c8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ff1772725513c8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ff1772725513c8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ff1772725513c8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ff1772725513c8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ff1772725513c8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ff1772725513c8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ff1772725513c8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ff1772725513c8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ff1772725513c8e)]
    fn reference_9ff1772725513c8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ff1772725513c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81d0a0836eff2003(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81D0A0836EFF2003,
        GROUP_NAME,
        "count_dotnet_a_z_2_a_81d0a0836eff2003"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81d0a0836eff2003)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81d0a0836eff2003)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81d0a0836eff2003)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81d0a0836eff2003)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81d0a0836eff2003)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81d0a0836eff2003)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81d0a0836eff2003)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81d0a0836eff2003)]
    #[bench::space_run(args = (8usize), setup = setup_native_81d0a0836eff2003)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81d0a0836eff2003)]
    #[bench::alternating(args = (10usize), setup = setup_native_81d0a0836eff2003)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81d0a0836eff2003)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81d0a0836eff2003)]
    fn native_81d0a0836eff2003(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81d0a0836eff2003"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81d0a0836eff2003(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81D0A0836EFF2003,
        GROUP_NAME,
        "count_rust_a_z_2_a_81d0a0836eff2003"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81d0a0836eff2003)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81d0a0836eff2003)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81d0a0836eff2003)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81d0a0836eff2003)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81d0a0836eff2003)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81d0a0836eff2003)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81d0a0836eff2003)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81d0a0836eff2003)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81d0a0836eff2003)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81d0a0836eff2003)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81d0a0836eff2003)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81d0a0836eff2003)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81d0a0836eff2003)]
    fn rust_81d0a0836eff2003(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81d0a0836eff2003"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81d0a0836eff2003(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81D0A0836EFF2003,
        GROUP_NAME,
        "count_rust_a_z_2_a_81d0a0836eff2003"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81d0a0836eff2003)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81d0a0836eff2003)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81d0a0836eff2003)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81d0a0836eff2003)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81d0a0836eff2003)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81d0a0836eff2003)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81d0a0836eff2003)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81d0a0836eff2003)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81d0a0836eff2003)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81d0a0836eff2003)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81d0a0836eff2003)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81d0a0836eff2003)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81d0a0836eff2003)]
    fn reference_81d0a0836eff2003(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81d0a0836eff2003"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7d77f4f8f2a38a6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7D77F4F8F2A38A6A,
        GROUP_NAME,
        "count_dotnet_sign_int_0_9_7d77f4f8f2a38a6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7d77f4f8f2a38a6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7d77f4f8f2a38a6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7d77f4f8f2a38a6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7d77f4f8f2a38a6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7d77f4f8f2a38a6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7d77f4f8f2a38a6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7d77f4f8f2a38a6a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7d77f4f8f2a38a6a)]
    #[bench::space_run(args = (8usize), setup = setup_native_7d77f4f8f2a38a6a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7d77f4f8f2a38a6a)]
    #[bench::alternating(args = (10usize), setup = setup_native_7d77f4f8f2a38a6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7d77f4f8f2a38a6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7d77f4f8f2a38a6a)]
    fn native_7d77f4f8f2a38a6a(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7d77f4f8f2a38a6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d77f4f8f2a38a6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D77F4F8F2A38A6A,
        GROUP_NAME,
        "count_rust_sign_int_0_9_7d77f4f8f2a38a6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d77f4f8f2a38a6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d77f4f8f2a38a6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d77f4f8f2a38a6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d77f4f8f2a38a6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d77f4f8f2a38a6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d77f4f8f2a38a6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d77f4f8f2a38a6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d77f4f8f2a38a6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d77f4f8f2a38a6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d77f4f8f2a38a6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d77f4f8f2a38a6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d77f4f8f2a38a6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d77f4f8f2a38a6a)]
    fn rust_7d77f4f8f2a38a6a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d77f4f8f2a38a6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d77f4f8f2a38a6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D77F4F8F2A38A6A,
        GROUP_NAME,
        "count_rust_sign_int_0_9_7d77f4f8f2a38a6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d77f4f8f2a38a6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d77f4f8f2a38a6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d77f4f8f2a38a6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d77f4f8f2a38a6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d77f4f8f2a38a6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d77f4f8f2a38a6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d77f4f8f2a38a6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d77f4f8f2a38a6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d77f4f8f2a38a6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d77f4f8f2a38a6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d77f4f8f2a38a6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d77f4f8f2a38a6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d77f4f8f2a38a6a)]
    fn reference_7d77f4f8f2a38a6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d77f4f8f2a38a6a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9dc9f7e36fc186f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9DC9F7E36FC186F6,
        GROUP_NAME,
        "count_dotnet_uu_0_9a_fa_9dc9f7e36fc186f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9dc9f7e36fc186f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9dc9f7e36fc186f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9dc9f7e36fc186f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9dc9f7e36fc186f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9dc9f7e36fc186f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9dc9f7e36fc186f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9dc9f7e36fc186f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9dc9f7e36fc186f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_9dc9f7e36fc186f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9dc9f7e36fc186f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_9dc9f7e36fc186f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9dc9f7e36fc186f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9dc9f7e36fc186f6)]
    fn native_9dc9f7e36fc186f6(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9dc9f7e36fc186f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9dc9f7e36fc186f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DC9F7E36FC186F6,
        GROUP_NAME,
        "count_rust_uu_0_9a_fa_9dc9f7e36fc186f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9dc9f7e36fc186f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9dc9f7e36fc186f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9dc9f7e36fc186f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9dc9f7e36fc186f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9dc9f7e36fc186f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9dc9f7e36fc186f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9dc9f7e36fc186f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9dc9f7e36fc186f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9dc9f7e36fc186f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9dc9f7e36fc186f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9dc9f7e36fc186f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9dc9f7e36fc186f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9dc9f7e36fc186f6)]
    fn rust_9dc9f7e36fc186f6(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9dc9f7e36fc186f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9dc9f7e36fc186f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DC9F7E36FC186F6,
        GROUP_NAME,
        "count_rust_uu_0_9a_fa_9dc9f7e36fc186f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9dc9f7e36fc186f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9dc9f7e36fc186f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9dc9f7e36fc186f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9dc9f7e36fc186f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9dc9f7e36fc186f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9dc9f7e36fc186f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9dc9f7e36fc186f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9dc9f7e36fc186f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9dc9f7e36fc186f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9dc9f7e36fc186f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9dc9f7e36fc186f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9dc9f7e36fc186f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9dc9f7e36fc186f6)]
    fn reference_9dc9f7e36fc186f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9dc9f7e36fc186f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03cc94125a67a871(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03CC94125A67A871,
        GROUP_NAME,
        "count_dotnet_0_9_0_9_03cc94125a67a871"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03cc94125a67a871)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03cc94125a67a871)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03cc94125a67a871)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03cc94125a67a871)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03cc94125a67a871)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03cc94125a67a871)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03cc94125a67a871)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03cc94125a67a871)]
    #[bench::space_run(args = (8usize), setup = setup_native_03cc94125a67a871)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03cc94125a67a871)]
    #[bench::alternating(args = (10usize), setup = setup_native_03cc94125a67a871)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03cc94125a67a871)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03cc94125a67a871)]
    fn native_03cc94125a67a871(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03cc94125a67a871"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03cc94125a67a871(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03CC94125A67A871,
        GROUP_NAME,
        "count_rust_0_9_0_9_03cc94125a67a871"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03cc94125a67a871)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03cc94125a67a871)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03cc94125a67a871)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03cc94125a67a871)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03cc94125a67a871)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03cc94125a67a871)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03cc94125a67a871)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03cc94125a67a871)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03cc94125a67a871)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03cc94125a67a871)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03cc94125a67a871)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03cc94125a67a871)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03cc94125a67a871)]
    fn rust_03cc94125a67a871(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03cc94125a67a871"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03cc94125a67a871(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03CC94125A67A871,
        GROUP_NAME,
        "count_rust_0_9_0_9_03cc94125a67a871"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03cc94125a67a871)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03cc94125a67a871)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03cc94125a67a871)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03cc94125a67a871)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03cc94125a67a871)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03cc94125a67a871)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03cc94125a67a871)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03cc94125a67a871)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03cc94125a67a871)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03cc94125a67a871)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03cc94125a67a871)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03cc94125a67a871)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03cc94125a67a871)]
    fn reference_03cc94125a67a871(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03cc94125a67a871"
        );
        std::hint::black_box(result)
    }
    fn setup_native_373aa12d53e94220(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_373AA12D53E94220,
        GROUP_NAME,
        "count_dotnet_0_9a_fa_f_373aa12d53e94220"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_373aa12d53e94220)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_373aa12d53e94220)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_373aa12d53e94220)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_373aa12d53e94220)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_373aa12d53e94220)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_373aa12d53e94220)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_373aa12d53e94220)]
    #[bench::zero_run(args = (7usize), setup = setup_native_373aa12d53e94220)]
    #[bench::space_run(args = (8usize), setup = setup_native_373aa12d53e94220)]
    #[bench::newline_run(args = (9usize), setup = setup_native_373aa12d53e94220)]
    #[bench::alternating(args = (10usize), setup = setup_native_373aa12d53e94220)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_373aa12d53e94220)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_373aa12d53e94220)]
    fn native_373aa12d53e94220(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_373aa12d53e94220"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_373aa12d53e94220(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_373AA12D53E94220,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_373aa12d53e94220"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_373aa12d53e94220)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_373aa12d53e94220)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_373aa12d53e94220)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_373aa12d53e94220)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_373aa12d53e94220)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_373aa12d53e94220)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_373aa12d53e94220)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_373aa12d53e94220)]
    #[bench::space_run(args = (8usize), setup = setup_rust_373aa12d53e94220)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_373aa12d53e94220)]
    #[bench::alternating(args = (10usize), setup = setup_rust_373aa12d53e94220)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_373aa12d53e94220)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_373aa12d53e94220)]
    fn rust_373aa12d53e94220(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_373aa12d53e94220"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_373aa12d53e94220(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_373AA12D53E94220,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_373aa12d53e94220"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_373aa12d53e94220)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_373aa12d53e94220)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_373aa12d53e94220)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_373aa12d53e94220)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_373aa12d53e94220)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_373aa12d53e94220)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_373aa12d53e94220)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_373aa12d53e94220)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_373aa12d53e94220)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_373aa12d53e94220)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_373aa12d53e94220)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_373aa12d53e94220)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_373aa12d53e94220)]
    fn reference_373aa12d53e94220(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_373aa12d53e94220"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3f50491aba13c43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D3F50491ABA13C43,
        GROUP_NAME,
        "count_dotnet_0x_0_9a_f_d3f50491aba13c43"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d3f50491aba13c43)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3f50491aba13c43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3f50491aba13c43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3f50491aba13c43)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3f50491aba13c43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3f50491aba13c43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3f50491aba13c43)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3f50491aba13c43)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3f50491aba13c43)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3f50491aba13c43)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3f50491aba13c43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3f50491aba13c43)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3f50491aba13c43)]
    fn native_d3f50491aba13c43(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3f50491aba13c43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3f50491aba13c43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3F50491ABA13C43,
        GROUP_NAME,
        "count_rust_0x_0_9a_f_d3f50491aba13c43"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3f50491aba13c43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3f50491aba13c43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3f50491aba13c43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3f50491aba13c43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3f50491aba13c43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3f50491aba13c43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3f50491aba13c43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3f50491aba13c43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3f50491aba13c43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3f50491aba13c43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3f50491aba13c43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3f50491aba13c43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3f50491aba13c43)]
    fn rust_d3f50491aba13c43(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3f50491aba13c43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3f50491aba13c43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3F50491ABA13C43,
        GROUP_NAME,
        "count_rust_0x_0_9a_f_d3f50491aba13c43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3f50491aba13c43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3f50491aba13c43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3f50491aba13c43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3f50491aba13c43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3f50491aba13c43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3f50491aba13c43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3f50491aba13c43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3f50491aba13c43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3f50491aba13c43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3f50491aba13c43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3f50491aba13c43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3f50491aba13c43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3f50491aba13c43)]
    fn reference_d3f50491aba13c43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3f50491aba13c43"
        );
        std::hint::black_box(result)
    }
    fn setup_native_350aa2c4e4408fd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_350AA2C4E4408FD2,
        GROUP_NAME,
        "count_dotnet_tab_id_a_za_350aa2c4e4408fd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_350aa2c4e4408fd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_350aa2c4e4408fd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_350aa2c4e4408fd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_350aa2c4e4408fd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_350aa2c4e4408fd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_350aa2c4e4408fd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_350aa2c4e4408fd2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_350aa2c4e4408fd2)]
    #[bench::space_run(args = (8usize), setup = setup_native_350aa2c4e4408fd2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_350aa2c4e4408fd2)]
    #[bench::alternating(args = (10usize), setup = setup_native_350aa2c4e4408fd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_350aa2c4e4408fd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_350aa2c4e4408fd2)]
    fn native_350aa2c4e4408fd2(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_350aa2c4e4408fd2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_350aa2c4e4408fd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_350AA2C4E4408FD2,
        GROUP_NAME,
        "count_rust_tab_id_a_za_350aa2c4e4408fd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_350aa2c4e4408fd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_350aa2c4e4408fd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_350aa2c4e4408fd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_350aa2c4e4408fd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_350aa2c4e4408fd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_350aa2c4e4408fd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_350aa2c4e4408fd2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_350aa2c4e4408fd2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_350aa2c4e4408fd2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_350aa2c4e4408fd2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_350aa2c4e4408fd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_350aa2c4e4408fd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_350aa2c4e4408fd2)]
    fn rust_350aa2c4e4408fd2(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_350aa2c4e4408fd2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_350aa2c4e4408fd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_350AA2C4E4408FD2,
        GROUP_NAME,
        "count_rust_tab_id_a_za_350aa2c4e4408fd2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_350aa2c4e4408fd2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_350aa2c4e4408fd2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_350aa2c4e4408fd2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_350aa2c4e4408fd2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_350aa2c4e4408fd2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_350aa2c4e4408fd2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_350aa2c4e4408fd2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_350aa2c4e4408fd2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_350aa2c4e4408fd2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_350aa2c4e4408fd2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_350aa2c4e4408fd2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_350aa2c4e4408fd2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_350aa2c4e4408fd2)]
    fn reference_350aa2c4e4408fd2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_350aa2c4e4408fd2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_958c27f9df782c6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_958C27F9DF782C6E,
        GROUP_NAME,
        "count_dotnet_0_9a_fa_f_958c27f9df782c6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_958c27f9df782c6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_958c27f9df782c6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_958c27f9df782c6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_958c27f9df782c6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_958c27f9df782c6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_958c27f9df782c6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_958c27f9df782c6e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_958c27f9df782c6e)]
    #[bench::space_run(args = (8usize), setup = setup_native_958c27f9df782c6e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_958c27f9df782c6e)]
    #[bench::alternating(args = (10usize), setup = setup_native_958c27f9df782c6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_958c27f9df782c6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_958c27f9df782c6e)]
    fn native_958c27f9df782c6e(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_958c27f9df782c6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_958c27f9df782c6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_958C27F9DF782C6E,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_958c27f9df782c6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_958c27f9df782c6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_958c27f9df782c6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_958c27f9df782c6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_958c27f9df782c6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_958c27f9df782c6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_958c27f9df782c6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_958c27f9df782c6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_958c27f9df782c6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_958c27f9df782c6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_958c27f9df782c6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_958c27f9df782c6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_958c27f9df782c6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_958c27f9df782c6e)]
    fn rust_958c27f9df782c6e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_958c27f9df782c6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_958c27f9df782c6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_958C27F9DF782C6E,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_958c27f9df782c6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_958c27f9df782c6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_958c27f9df782c6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_958c27f9df782c6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_958c27f9df782c6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_958c27f9df782c6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_958c27f9df782c6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_958c27f9df782c6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_958c27f9df782c6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_958c27f9df782c6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_958c27f9df782c6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_958c27f9df782c6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_958c27f9df782c6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_958c27f9df782c6e)]
    fn reference_958c27f9df782c6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_958c27f9df782c6e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a9489ffc1691009(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A9489FFC1691009,
        GROUP_NAME,
        "count_dotnet_dtmi_a_za_z_1a9489ffc1691009"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a9489ffc1691009)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a9489ffc1691009)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a9489ffc1691009)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a9489ffc1691009)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a9489ffc1691009)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a9489ffc1691009)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a9489ffc1691009)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a9489ffc1691009)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a9489ffc1691009)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a9489ffc1691009)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a9489ffc1691009)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a9489ffc1691009)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a9489ffc1691009)]
    fn native_1a9489ffc1691009(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a9489ffc1691009"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a9489ffc1691009(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A9489FFC1691009,
        GROUP_NAME,
        "count_rust_dtmi_a_za_z_1a9489ffc1691009"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a9489ffc1691009)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a9489ffc1691009)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a9489ffc1691009)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a9489ffc1691009)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a9489ffc1691009)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a9489ffc1691009)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a9489ffc1691009)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a9489ffc1691009)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a9489ffc1691009)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a9489ffc1691009)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a9489ffc1691009)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a9489ffc1691009)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a9489ffc1691009)]
    fn rust_1a9489ffc1691009(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a9489ffc1691009"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a9489ffc1691009(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A9489FFC1691009,
        GROUP_NAME,
        "count_rust_dtmi_a_za_z_1a9489ffc1691009"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a9489ffc1691009)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a9489ffc1691009)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a9489ffc1691009)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a9489ffc1691009)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a9489ffc1691009)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a9489ffc1691009)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a9489ffc1691009)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a9489ffc1691009)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a9489ffc1691009)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a9489ffc1691009)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a9489ffc1691009)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a9489ffc1691009)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a9489ffc1691009)]
    fn reference_1a9489ffc1691009(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a9489ffc1691009"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a3e305ad28e6ea1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A3E305AD28E6EA1,
        GROUP_NAME,
        "count_dotnet_storelocation_currentuser_lo_6a3e305ad28e6ea1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a3e305ad28e6ea1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a3e305ad28e6ea1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a3e305ad28e6ea1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a3e305ad28e6ea1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a3e305ad28e6ea1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a3e305ad28e6ea1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a3e305ad28e6ea1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a3e305ad28e6ea1)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a3e305ad28e6ea1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a3e305ad28e6ea1)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a3e305ad28e6ea1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a3e305ad28e6ea1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a3e305ad28e6ea1)]
    fn native_6a3e305ad28e6ea1(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a3e305ad28e6ea1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a3e305ad28e6ea1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A3E305AD28E6EA1,
        GROUP_NAME,
        "count_rust_storelocation_currentuser_lo_6a3e305ad28e6ea1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a3e305ad28e6ea1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a3e305ad28e6ea1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a3e305ad28e6ea1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a3e305ad28e6ea1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a3e305ad28e6ea1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a3e305ad28e6ea1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a3e305ad28e6ea1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a3e305ad28e6ea1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a3e305ad28e6ea1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a3e305ad28e6ea1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a3e305ad28e6ea1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a3e305ad28e6ea1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a3e305ad28e6ea1)]
    fn rust_6a3e305ad28e6ea1(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a3e305ad28e6ea1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a3e305ad28e6ea1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A3E305AD28E6EA1,
        GROUP_NAME,
        "count_rust_storelocation_currentuser_lo_6a3e305ad28e6ea1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a3e305ad28e6ea1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a3e305ad28e6ea1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a3e305ad28e6ea1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a3e305ad28e6ea1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a3e305ad28e6ea1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a3e305ad28e6ea1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a3e305ad28e6ea1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a3e305ad28e6ea1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a3e305ad28e6ea1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a3e305ad28e6ea1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a3e305ad28e6ea1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a3e305ad28e6ea1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a3e305ad28e6ea1)]
    fn reference_6a3e305ad28e6ea1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a3e305ad28e6ea1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4cc938154b43d1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4CC938154B43D1D,
        GROUP_NAME,
        "count_rust_ffmpeg_version_n_0_b4cc938154b43d1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4cc938154b43d1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4cc938154b43d1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4cc938154b43d1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4cc938154b43d1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4cc938154b43d1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4cc938154b43d1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4cc938154b43d1d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4cc938154b43d1d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4cc938154b43d1d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4cc938154b43d1d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4cc938154b43d1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4cc938154b43d1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4cc938154b43d1d)]
    fn rust_b4cc938154b43d1d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4cc938154b43d1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4cc938154b43d1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4CC938154B43D1D,
        GROUP_NAME,
        "count_rust_ffmpeg_version_n_0_b4cc938154b43d1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4cc938154b43d1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4cc938154b43d1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4cc938154b43d1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4cc938154b43d1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4cc938154b43d1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4cc938154b43d1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4cc938154b43d1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4cc938154b43d1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4cc938154b43d1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4cc938154b43d1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4cc938154b43d1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4cc938154b43d1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4cc938154b43d1d)]
    fn reference_b4cc938154b43d1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4cc938154b43d1d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a258b08140ab6ba3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A258B08140AB6BA3,
        GROUP_NAME,
        "count_dotnet_b_a_za_z0_a258b08140ab6ba3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a258b08140ab6ba3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a258b08140ab6ba3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a258b08140ab6ba3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a258b08140ab6ba3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a258b08140ab6ba3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a258b08140ab6ba3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a258b08140ab6ba3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a258b08140ab6ba3)]
    #[bench::space_run(args = (8usize), setup = setup_native_a258b08140ab6ba3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a258b08140ab6ba3)]
    #[bench::alternating(args = (10usize), setup = setup_native_a258b08140ab6ba3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a258b08140ab6ba3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a258b08140ab6ba3)]
    fn native_a258b08140ab6ba3(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a258b08140ab6ba3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a258b08140ab6ba3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A258B08140AB6BA3,
        GROUP_NAME,
        "count_rust_b_a_za_z0_a258b08140ab6ba3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a258b08140ab6ba3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a258b08140ab6ba3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a258b08140ab6ba3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a258b08140ab6ba3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a258b08140ab6ba3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a258b08140ab6ba3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a258b08140ab6ba3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a258b08140ab6ba3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a258b08140ab6ba3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a258b08140ab6ba3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a258b08140ab6ba3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a258b08140ab6ba3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a258b08140ab6ba3)]
    fn rust_a258b08140ab6ba3(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a258b08140ab6ba3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a258b08140ab6ba3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A258B08140AB6BA3,
        GROUP_NAME,
        "count_rust_b_a_za_z0_a258b08140ab6ba3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a258b08140ab6ba3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a258b08140ab6ba3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a258b08140ab6ba3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a258b08140ab6ba3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a258b08140ab6ba3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a258b08140ab6ba3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a258b08140ab6ba3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a258b08140ab6ba3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a258b08140ab6ba3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a258b08140ab6ba3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a258b08140ab6ba3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a258b08140ab6ba3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a258b08140ab6ba3)]
    fn reference_a258b08140ab6ba3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a258b08140ab6ba3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_187521e2bf67c9b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_187521E2BF67C9B0,
        GROUP_NAME,
        "count_dotnet_b_0_9a_fa_187521e2bf67c9b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_187521e2bf67c9b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_187521e2bf67c9b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_187521e2bf67c9b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_187521e2bf67c9b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_187521e2bf67c9b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_187521e2bf67c9b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_187521e2bf67c9b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_187521e2bf67c9b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_187521e2bf67c9b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_187521e2bf67c9b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_187521e2bf67c9b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_187521e2bf67c9b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_187521e2bf67c9b0)]
    fn native_187521e2bf67c9b0(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_187521e2bf67c9b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_187521e2bf67c9b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_187521E2BF67C9B0,
        GROUP_NAME,
        "count_rust_b_0_9a_fa_187521e2bf67c9b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_187521e2bf67c9b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_187521e2bf67c9b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_187521e2bf67c9b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_187521e2bf67c9b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_187521e2bf67c9b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_187521e2bf67c9b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_187521e2bf67c9b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_187521e2bf67c9b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_187521e2bf67c9b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_187521e2bf67c9b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_187521e2bf67c9b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_187521e2bf67c9b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_187521e2bf67c9b0)]
    fn rust_187521e2bf67c9b0(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_187521e2bf67c9b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_187521e2bf67c9b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_187521E2BF67C9B0,
        GROUP_NAME,
        "count_rust_b_0_9a_fa_187521e2bf67c9b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_187521e2bf67c9b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_187521e2bf67c9b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_187521e2bf67c9b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_187521e2bf67c9b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_187521e2bf67c9b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_187521e2bf67c9b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_187521e2bf67c9b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_187521e2bf67c9b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_187521e2bf67c9b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_187521e2bf67c9b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_187521e2bf67c9b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_187521e2bf67c9b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_187521e2bf67c9b0)]
    fn reference_187521e2bf67c9b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_187521e2bf67c9b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b0082435fbd4b2e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B0082435FBD4B2E4,
        GROUP_NAME,
        "count_dotnet_b_25_0_5_b0082435fbd4b2e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b0082435fbd4b2e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b0082435fbd4b2e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b0082435fbd4b2e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b0082435fbd4b2e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b0082435fbd4b2e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b0082435fbd4b2e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b0082435fbd4b2e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b0082435fbd4b2e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_b0082435fbd4b2e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b0082435fbd4b2e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_b0082435fbd4b2e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b0082435fbd4b2e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b0082435fbd4b2e4)]
    fn native_b0082435fbd4b2e4(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b0082435fbd4b2e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0082435fbd4b2e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0082435FBD4B2E4,
        GROUP_NAME,
        "count_rust_b_25_0_5_b0082435fbd4b2e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0082435fbd4b2e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0082435fbd4b2e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0082435fbd4b2e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0082435fbd4b2e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0082435fbd4b2e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0082435fbd4b2e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0082435fbd4b2e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0082435fbd4b2e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0082435fbd4b2e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0082435fbd4b2e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0082435fbd4b2e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0082435fbd4b2e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0082435fbd4b2e4)]
    fn rust_b0082435fbd4b2e4(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0082435fbd4b2e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0082435fbd4b2e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0082435FBD4B2E4,
        GROUP_NAME,
        "count_rust_b_25_0_5_b0082435fbd4b2e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0082435fbd4b2e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0082435fbd4b2e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0082435fbd4b2e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0082435fbd4b2e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0082435fbd4b2e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0082435fbd4b2e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0082435fbd4b2e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0082435fbd4b2e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0082435fbd4b2e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0082435fbd4b2e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0082435fbd4b2e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0082435fbd4b2e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0082435fbd4b2e4)]
    fn reference_b0082435fbd4b2e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0082435fbd4b2e4"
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
                criterion::BenchmarkId::new(NATIVE_C68EA6E6BD0CD7A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c68ea6e6bd0cd7a6(regime);
                    bencher.iter(|| native_c68ea6e6bd0cd7a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C68EA6E6BD0CD7A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c68ea6e6bd0cd7a6(regime);
                    bencher.iter(|| rust_c68ea6e6bd0cd7a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C68EA6E6BD0CD7A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c68ea6e6bd0cd7a6(regime);
                    bencher.iter(|| reference_c68ea6e6bd0cd7a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4960361C611203D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4960361c611203d4(regime);
                    bencher.iter(|| native_4960361c611203d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4960361C611203D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4960361c611203d4(regime);
                    bencher.iter(|| rust_4960361c611203d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4960361C611203D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4960361c611203d4(regime);
                    bencher.iter(|| reference_4960361c611203d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1529DEEAE27CACC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1529deeae27cacc1(regime);
                    bencher.iter(|| native_1529deeae27cacc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1529DEEAE27CACC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1529deeae27cacc1(regime);
                    bencher.iter(|| rust_1529deeae27cacc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1529DEEAE27CACC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1529deeae27cacc1(regime);
                    bencher.iter(|| reference_1529deeae27cacc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9FF1772725513C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9ff1772725513c8e(regime);
                    bencher.iter(|| native_9ff1772725513c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9FF1772725513C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ff1772725513c8e(regime);
                    bencher.iter(|| rust_9ff1772725513c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FF1772725513C8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ff1772725513c8e(regime);
                    bencher.iter(|| reference_9ff1772725513c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81D0A0836EFF2003.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81d0a0836eff2003(regime);
                    bencher.iter(|| native_81d0a0836eff2003(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81D0A0836EFF2003.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81d0a0836eff2003(regime);
                    bencher.iter(|| rust_81d0a0836eff2003(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81D0A0836EFF2003.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81d0a0836eff2003(regime);
                    bencher.iter(|| reference_81d0a0836eff2003(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7D77F4F8F2A38A6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7d77f4f8f2a38a6a(regime);
                    bencher.iter(|| native_7d77f4f8f2a38a6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D77F4F8F2A38A6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d77f4f8f2a38a6a(regime);
                    bencher.iter(|| rust_7d77f4f8f2a38a6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D77F4F8F2A38A6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d77f4f8f2a38a6a(regime);
                    bencher.iter(|| reference_7d77f4f8f2a38a6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9DC9F7E36FC186F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9dc9f7e36fc186f6(regime);
                    bencher.iter(|| native_9dc9f7e36fc186f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DC9F7E36FC186F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9dc9f7e36fc186f6(regime);
                    bencher.iter(|| rust_9dc9f7e36fc186f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DC9F7E36FC186F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9dc9f7e36fc186f6(regime);
                    bencher.iter(|| reference_9dc9f7e36fc186f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03CC94125A67A871.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03cc94125a67a871(regime);
                    bencher.iter(|| native_03cc94125a67a871(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03CC94125A67A871.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03cc94125a67a871(regime);
                    bencher.iter(|| rust_03cc94125a67a871(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03CC94125A67A871.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03cc94125a67a871(regime);
                    bencher.iter(|| reference_03cc94125a67a871(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_373AA12D53E94220.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_373aa12d53e94220(regime);
                    bencher.iter(|| native_373aa12d53e94220(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_373AA12D53E94220.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_373aa12d53e94220(regime);
                    bencher.iter(|| rust_373aa12d53e94220(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_373AA12D53E94220.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_373aa12d53e94220(regime);
                    bencher.iter(|| reference_373aa12d53e94220(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3F50491ABA13C43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3f50491aba13c43(regime);
                    bencher.iter(|| native_d3f50491aba13c43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3F50491ABA13C43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3f50491aba13c43(regime);
                    bencher.iter(|| rust_d3f50491aba13c43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3F50491ABA13C43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3f50491aba13c43(regime);
                    bencher.iter(|| reference_d3f50491aba13c43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_350AA2C4E4408FD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_350aa2c4e4408fd2(regime);
                    bencher.iter(|| native_350aa2c4e4408fd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_350AA2C4E4408FD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_350aa2c4e4408fd2(regime);
                    bencher.iter(|| rust_350aa2c4e4408fd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_350AA2C4E4408FD2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_350aa2c4e4408fd2(regime);
                    bencher.iter(|| reference_350aa2c4e4408fd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_958C27F9DF782C6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_958c27f9df782c6e(regime);
                    bencher.iter(|| native_958c27f9df782c6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_958C27F9DF782C6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_958c27f9df782c6e(regime);
                    bencher.iter(|| rust_958c27f9df782c6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_958C27F9DF782C6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_958c27f9df782c6e(regime);
                    bencher.iter(|| reference_958c27f9df782c6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A9489FFC1691009.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a9489ffc1691009(regime);
                    bencher.iter(|| native_1a9489ffc1691009(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A9489FFC1691009.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a9489ffc1691009(regime);
                    bencher.iter(|| rust_1a9489ffc1691009(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A9489FFC1691009.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a9489ffc1691009(regime);
                    bencher.iter(|| reference_1a9489ffc1691009(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A3E305AD28E6EA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a3e305ad28e6ea1(regime);
                    bencher.iter(|| native_6a3e305ad28e6ea1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A3E305AD28E6EA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a3e305ad28e6ea1(regime);
                    bencher.iter(|| rust_6a3e305ad28e6ea1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A3E305AD28E6EA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a3e305ad28e6ea1(regime);
                    bencher.iter(|| reference_6a3e305ad28e6ea1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4CC938154B43D1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4cc938154b43d1d(regime);
                    bencher.iter(|| rust_b4cc938154b43d1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4CC938154B43D1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4cc938154b43d1d(regime);
                    bencher.iter(|| reference_b4cc938154b43d1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A258B08140AB6BA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a258b08140ab6ba3(regime);
                    bencher.iter(|| native_a258b08140ab6ba3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A258B08140AB6BA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a258b08140ab6ba3(regime);
                    bencher.iter(|| rust_a258b08140ab6ba3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A258B08140AB6BA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a258b08140ab6ba3(regime);
                    bencher.iter(|| reference_a258b08140ab6ba3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_187521E2BF67C9B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_187521e2bf67c9b0(regime);
                    bencher.iter(|| native_187521e2bf67c9b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_187521E2BF67C9B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_187521e2bf67c9b0(regime);
                    bencher.iter(|| rust_187521e2bf67c9b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_187521E2BF67C9B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_187521e2bf67c9b0(regime);
                    bencher.iter(|| reference_187521e2bf67c9b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B0082435FBD4B2E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b0082435fbd4b2e4(regime);
                    bencher.iter(|| native_b0082435fbd4b2e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0082435FBD4B2E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0082435fbd4b2e4(regime);
                    bencher.iter(|| rust_b0082435fbd4b2e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0082435FBD4B2E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0082435fbd4b2e4(regime);
                    bencher.iter(|| reference_b0082435fbd4b2e4(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_C68EA6E6BD0CD7A6 , RUST_C68EA6E6BD0CD7A6 , REFERENCE_C68EA6E6BD0CD7A6 , NATIVE_4960361C611203D4 , RUST_4960361C611203D4 , REFERENCE_4960361C611203D4 , NATIVE_1529DEEAE27CACC1 , RUST_1529DEEAE27CACC1 , REFERENCE_1529DEEAE27CACC1 , NATIVE_9FF1772725513C8E , RUST_9FF1772725513C8E , REFERENCE_9FF1772725513C8E , NATIVE_81D0A0836EFF2003 , RUST_81D0A0836EFF2003 , REFERENCE_81D0A0836EFF2003 , NATIVE_7D77F4F8F2A38A6A , RUST_7D77F4F8F2A38A6A , REFERENCE_7D77F4F8F2A38A6A , NATIVE_9DC9F7E36FC186F6 , RUST_9DC9F7E36FC186F6 , REFERENCE_9DC9F7E36FC186F6 , NATIVE_03CC94125A67A871 , RUST_03CC94125A67A871 , REFERENCE_03CC94125A67A871 , NATIVE_373AA12D53E94220 , RUST_373AA12D53E94220 , REFERENCE_373AA12D53E94220 , NATIVE_D3F50491ABA13C43 , RUST_D3F50491ABA13C43 , REFERENCE_D3F50491ABA13C43 , NATIVE_350AA2C4E4408FD2 , RUST_350AA2C4E4408FD2 , REFERENCE_350AA2C4E4408FD2 , NATIVE_958C27F9DF782C6E , RUST_958C27F9DF782C6E , REFERENCE_958C27F9DF782C6E , NATIVE_1A9489FFC1691009 , RUST_1A9489FFC1691009 , REFERENCE_1A9489FFC1691009 , NATIVE_6A3E305AD28E6EA1 , RUST_6A3E305AD28E6EA1 , REFERENCE_6A3E305AD28E6EA1 , RUST_B4CC938154B43D1D , REFERENCE_B4CC938154B43D1D , NATIVE_A258B08140AB6BA3 , RUST_A258B08140AB6BA3 , REFERENCE_A258B08140AB6BA3 , NATIVE_187521E2BF67C9B0 , RUST_187521E2BF67C9B0 , REFERENCE_187521E2BF67C9B0 , NATIVE_B0082435FBD4B2E4 , RUST_B0082435FBD4B2E4 , REFERENCE_B0082435FBD4B2E4] , } , } ,);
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
