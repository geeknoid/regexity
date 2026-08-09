//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_alternation_unicode_anchored_001";
regexity::regex!(
    Native0,
    "^(?:(?:WARNING|ERROR): )?(?<file>.+?)\\((?<line>\\d+)\\,(?<col>\\d+)\\) : (?<kind>Warning|Error) (?<code>[^:]+?): (?<message>.+)$",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^(?:(?:WARNING|ERROR): )?(?<file>.+?)\\((?<line>\\d+)\\,(?<col>\\d+)\\) : (?<kind>Warning|Error) (?<code>[^:]+?): (?<message>.+)$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(?:rgb\\()?([1]?[0-9]?[0-9]|2[0-4][0-9]|25[0-5])(?:\\s|,)+([1]?[0-9]?[0-9]|2[0-4][0-9]|25[0-5])(?:\\s|,)+([1]?[0-9]?[0-9]|2[0-4][0-9]|25[0-5])\\)?$",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(?:rgb\\()?([1]?[0-9]?[0-9]|2[0-4][0-9]|25[0-5])(?:\\s|,)+([1]?[0-9]?[0-9]|2[0-4][0-9]|25[0-5])(?:\\s|,)+([1]?[0-9]?[0-9]|2[0-4][0-9]|25[0-5])\\)?$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^season(?<season>\\d{2,}|-all|-specials)-(?<type>poster|banner|fanart)\\.(?:png|jpg)",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^season(?<season>\\d{2,}|-all|-specials)-(?<type>poster|banner|fanart)\\.(?:png|jpg)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^\\{([^\\}\0]|\\}\\})*\\}$", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^\\{([^\\}\0]|\\}\\})*\\}$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[\\/\\\\\\$\\%]+$|^.*[<>].*$", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[\\/\\\\\\$\\%]+$|^.*[<>].*$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^az\\.[a-z]+$|^[a-z]+-[a-z\\d]+$",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^az\\.[a-z]+$|^[a-z]+-[a-z\\d]+$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^(?:\\[(?:(?<mediaFile>MediaFile)|(?<extraFile>ExtraFile))\\]\\s?(?<fileName>.+)|(?<preventExtraImport>\\[PreventExtraImport\\])|\\[MoveStatus\\]\\s?(?:(?<deferMove>DeferMove)|(?<moveComplete>MoveComplete)|(?<renameRequested>RenameRequested)))$",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^(?:\\[(?:(?<mediaFile>MediaFile)|(?<extraFile>ExtraFile))\\]\\s?(?<fileName>.+)|(?<preventExtraImport>\\[PreventExtraImport\\])|\\[MoveStatus\\]\\s?(?:(?<deferMove>DeferMove)|(?<moveComplete>MoveComplete)|(?<renameRequested>RenameRequested)))$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\b((?:19|20)\\d{2})$", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\b((?:19|20)\\d{2})$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(?i)\\b(monday|tuesday|wednesday|thursday|friday|saturday|sunday)\\s+at\\s+",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(?i)\\b(monday|tuesday|wednesday|thursday|friday|saturday|sunday)\\s+at\\s+",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\b(espa[ñn]ol|spanish|castellano|spa)\\b",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\b(espa[ñn]ol|spanish|castellano|spa)\\b",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\b(part|special|edition|christmas)\\b\\s?",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\b(part|special|edition|christmas)\\b\\s?",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(?i)\\btomorrow(?:[\\s,]+(?:at){0,1}\\s*|[\\s,]*|$)",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(?i)\\btomorrow(?:[\\s,]+(?:at){0,1}\\s*|[\\s,]*|$)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(?i)\\btoday(?:[\\s,]+(?:at){0,1}\\s*|[\\s,]*|$)",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(?i)\\btoday(?:[\\s,]+(?:at){0,1}\\s*|[\\s,]*|$)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(?i)\\byesterday(?:[\\s,]+(?:at){0,1}\\s*|[\\s,]*|$)",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(?i)\\byesterday(?:[\\s,]+(?:at){0,1}\\s*|[\\s,]*|$)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\b(?:https?|ftp|ftps|file|jdbc|ldap|mailto)://[^\\s<>\"'{}\\[\\]\\\\^`|]+",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\b(?:https?|ftp|ftps|file|jdbc|ldap|mailto)://[^\\s<>\"'{}\\[\\]\\\\^`|]+",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\b(?:19|20|21)\\d{2}\\b", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\b(?:19|20|21)\\d{2}\\b", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\b(?:Legendado|Leg|Dublado|Dub|[AÁ]udio)\\b",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\b(?:Legendado|Leg|Dublado|Dub|[AÁ]udio)\\b",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(\\s|`)*$", dialect = DotNet);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(\\s|`)*$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(?:\\d?x?M?DVD-?[R59])(?:[ ._]|$)",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(?:\\d?x?M?DVD-?[R59])(?:[ ._]|$)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(?:\\:?\\s?(?:\\(\\d+\\)|(Part|Pt\\.?)\\s?\\d+))$",
    dialect = DotNet
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(?:\\:?\\s?(?:\\(\\d+\\)|(Part|Pt\\.?)\\s?\\d+))$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\"C:\\\\Users\\\\(?<secret>[^\\\"]+?)(\\\\|$)",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\"C:\\\\Users\\\\(?<secret>[^\\\"]+?)(\\\\|$)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "/nodemode:(?<nodemode>[a-zA-Z0-9]+)(?:\\s|$)",
    dialect = DotNet
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "/nodemode:(?<nodemode>[a-zA-Z0-9]+)(?:\\s|$)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\"/(home|Users)/(?<secret>[^/\"]+?)(/|$)",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\"/(home|Users)/(?<secret>[^/\"]+?)(/|$)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\.S\\d+E00\\.(?<episodetitle>.+?)(?:\\.(?:720p|1080p|2160p|HDTV|WEB|WEBRip|WEB-DL)\\.|$)",
    dialect = DotNet
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\.S\\d+E00\\.(?<episodetitle>.+?)(?:\\.(?:720p|1080p|2160p|HDTV|WEB|WEBRip|WEB-DL)\\.|$)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\.S\\d+\\.Special\\.(?<episodetitle>.+?)(?:\\.(?:720p|1080p|2160p|HDTV|WEB|WEBRip|WEB-DL)\\.|$)",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\.S\\d+\\.Special\\.(?<episodetitle>.+?)(?:\\.(?:720p|1080p|2160p|HDTV|WEB|WEBRip|WEB-DL)\\.|$)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "-\\d+\\.jpg($|\\?)", dialect = DotNet);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "-\\d+\\.jpg($|\\?)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\{\\w+\\}\\.(?:json|yaml|yml|csv|txt)$",
    dialect = DotNet
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\{\\w+\\}\\.(?:json|yaml|yml|csv|txt)$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(?:^|[-._ ])(p027|p0801|\\d{2,3}E-?\\d{2}S)[-._ ]",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(?:^|[-._ ])(p027|p0801|\\d{2,3}E-?\\d{2}S)[-._ ]",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "(?:/|t\\.)rss\\?.+$", dialect = DotNet);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "(?:/|t\\.)rss\\?.+$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "(?:\\\\|\\/|^)(?:@eadir|\\.@__thumb|plex versions|\\.[^\\\\/]+)(?:\\\\|\\/)",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "(?:\\\\|\\/|^)(?:@eadir|\\.@__thumb|plex versions|\\.[^\\\\/]+)(?:\\\\|\\/)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "(\\([\\p{IsCyrillic}\\W]+\\))|(^[\\p{IsCyrillic}\\W\\d]+\\/ )|([\\p{IsCyrillic} \\-]+,+)|([\\p{IsCyrillic}]+)",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "(\\([\\p{IsCyrillic}\\W]+\\))|(^[\\p{IsCyrillic}\\W\\d]+\\/ )|([\\p{IsCyrillic} \\-]+,+)|([\\p{IsCyrillic}]+)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^(season (?<season>\\d+))|(?<specials>specials)",
    dialect = DotNet
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^(season (?<season>\\d+))|(?<specials>specials)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9019usize,
        id: "c112977ae811c804",
        pattern: "^(?:(?:WARNING|ERROR): )?(?<file>.+?)\\((?<line>\\d+)\\,(?<col>\\d+)\\) : (?<kind>Warning|Error) (?<code>[^:]+?): (?<message>.+)$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-sdk-for-net/blob/7e3ea53d6440b00c236e568a6398be0ecbd9b932/sdk/provisioning/Azure.Provisioning.Deployment/src/BicepErrorMessage.cs",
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
        index: 9308usize,
        id: "691b87098677024b",
        pattern: "^(?:rgb\\()?([1]?[0-9]?[0-9]|2[0-4][0-9]|25[0-5])(?:\\s|,)+([1]?[0-9]?[0-9]|2[0-4][0-9]|25[0-5])(?:\\s|,)+([1]?[0-9]?[0-9]|2[0-4][0-9]|25[0-5])\\)?$",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.HelpersLib/Helpers/ColorHelpers.cs",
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
        index: 12839usize,
        id: "6984b9072abf4776",
        pattern: "^season(?<season>\\d{2,}|-all|-specials)-(?<type>poster|banner|fanart)\\.(?:png|jpg)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Extras/Metadata/Consumers/Xbmc/XbmcMetadata.cs",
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
        index: 12321usize,
        id: "c30e3cb4c871fa31",
        pattern: "^\\{([^\\}\0]|\\}\\})*\\}$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/libraries/System.Data.OleDb/src/DbConnectionOptions.cs",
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
        index: 11238usize,
        id: "e1477baf5c40b5dc",
        pattern: "^[\\/\\\\\\$\\%]+$|^.*[<>].*$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/launcher/Plugins/Microsoft.Plugin.Indexer/Main.cs",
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
        index: 12391usize,
        id: "a29fb28969a8b8b8",
        pattern: "^az\\.[a-z]+$|^[a-z]+-[a-z\\d]+$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Accounts/Authentication/Utilities/PSNamingUtilities.cs",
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
        index: 9187usize,
        id: "719e0ead85a87a60",
        pattern: "^(?:\\[(?:(?<mediaFile>MediaFile)|(?<extraFile>ExtraFile))\\]\\s?(?<fileName>.+)|(?<preventExtraImport>\\[PreventExtraImport\\])|\\[MoveStatus\\]\\s?(?:(?<deferMove>DeferMove)|(?<moveComplete>MoveComplete)|(?<renameRequested>RenameRequested)))$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/MediaFiles/ScriptImportDecider.cs",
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
        index: 7568usize,
        id: "ef8e2ac3db8a4b8a",
        pattern: "\\b((?:19|20)\\d{2})$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AnimeBytes.cs",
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
        index: 1493usize,
        id: "e8448155634a5931",
        pattern: "(?i)\\b(monday|tuesday|wednesday|thursday|friday|saturday|sunday)\\s+at\\s+",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/DateTimeUtil.cs",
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
        index: 7693usize,
        id: "e40bff71591b2dc0",
        pattern: "\\b(espa[ñn]ol|spanish|castellano|spa)\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/DivxTotal.cs",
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
        index: 7731usize,
        id: "521af9eb8b408b10",
        pattern: "\\b(part|special|edition|christmas)\\b\\s?",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 1497usize,
        id: "d2b41366e5d5cd5d",
        pattern: "(?i)\\btomorrow(?:[\\s,]+(?:at){0,1}\\s*|[\\s,]*|$)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/DateTimeUtil.cs",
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
        index: 1496usize,
        id: "3dd347f61fb57bf7",
        pattern: "(?i)\\btoday(?:[\\s,]+(?:at){0,1}\\s*|[\\s,]*|$)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/DateTimeUtil.cs",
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
        index: 1498usize,
        id: "43cf82c3d90a1968",
        pattern: "(?i)\\byesterday(?:[\\s,]+(?:at){0,1}\\s*|[\\s,]*|$)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/DateTimeUtil.cs",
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
        index: 7606usize,
        id: "6e87a5471a16f447",
        pattern: "\\b(?:https?|ftp|ftps|file|jdbc|ldap|mailto)://[^\\s<>\"'{}\\[\\]\\\\^`|]+",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/Microsoft.CmdPal.Common/Services/Sanitizer/UrlRuleProvider.cs",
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
        index: 7589usize,
        id: "79088155b7a24482",
        pattern: "\\b(?:19|20|21)\\d{2}\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/GazelleGamesAPI.cs",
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
        index: 7597usize,
        id: "e5d41db3cafdd14a",
        pattern: "\\b(?:Legendado|Leg|Dublado|Dub|[AÁ]udio)\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Abstract/PublicBrazilianIndexerBase.cs",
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
        index: 2844usize,
        id: "444708caa23b88f7",
        pattern: "(\\s|`)*$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/semantic-kernel/blob/b39d95a34435f4c1d55dd00c86120ce118d847e1/dotnet/src/Plugins/Plugins.Core/CodeInterpreter/SessionsPythonPlugin.cs",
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
        index: 1004usize,
        id: "a495b58fe529c730",
        pattern: "(?:\\d?x?M?DVD-?[R59])(?:[ ._]|$)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/DecisionEngine/Specifications/RawDiskSpecification.cs",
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
        index: 978usize,
        id: "a5cdd1f04a020dd0",
        pattern: "(?:\\:?\\s?(?:\\(\\d+\\)|(Part|Pt\\.?)\\s?\\d+))$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
        index: 278usize,
        id: "b07eb170150b03af",
        pattern: "\"C:\\\\Users\\\\(?<secret>[^\\\"]+?)(\\\\|$)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
        index: 3641usize,
        id: "fce887a1955422ae",
        pattern: "/nodemode:(?<nodemode>[a-zA-Z0-9]+)(?:\\s|$)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/msbuild/blob/b75ae9ed59e4e35f38950070c886d20019fe7afd/src/Framework/NodeMode.cs",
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
        index: 274usize,
        id: "bdc11831a178d862",
        pattern: "\"/(home|Users)/(?<secret>[^/\"]+?)(/|$)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/Logging/CleanseLogMessage.cs",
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
        index: 6670usize,
        id: "3f2ac0fa47bcd2b8",
        pattern: "\\.S\\d+E00\\.(?<episodetitle>.+?)(?:\\.(?:720p|1080p|2160p|HDTV|WEB|WEBRip|WEB-DL)\\.|$)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 6671usize,
        id: "bc9578b73692fb12",
        pattern: "\\.S\\d+\\.Special\\.(?<episodetitle>.+?)(?:\\.(?:720p|1080p|2160p|HDTV|WEB|WEBRip|WEB-DL)\\.|$)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 3381usize,
        id: "ae73f3f1ffae2f6e",
        pattern: "-\\d+\\.jpg($|\\?)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/Sonarr.Http/Frontend/Mappers/MediaCoverMapper.cs",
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
        index: 8500usize,
        id: "8057908d7486990e",
        pattern: "\\{\\w+\\}\\.(?:json|yaml|yml|csv|txt)$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Extensions/OpenApiUrlTreeNodeExtensions.cs",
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
        index: 1046usize,
        id: "2eaf3352b5487dbf",
        pattern: "(?:^|[-._ ])(p027|p0801|\\d{2,3}E-?\\d{2}S)[-._ ]",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 886usize,
        id: "c734b44848bff3ce",
        pattern: "(?:/|t\\.)rss\\?.+$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Indexers/IPTorrents/IPTorrentsSettings.cs",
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
        index: 996usize,
        id: "80ee8cbda80fbd2e",
        pattern: "(?:\\\\|\\/|^)(?:@eadir|\\.@__thumb|plex versions|\\.[^\\\\/]+)(?:\\\\|\\/)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/MediaFiles/DiskScanService.cs",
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
        index: 2597usize,
        id: "1a2f5cbdcc293443",
        pattern: "(\\([\\p{IsCyrillic}\\W]+\\))|(^[\\p{IsCyrillic}\\W\\d]+\\/ )|([\\p{IsCyrillic} \\-]+,+)|([\\p{IsCyrillic}]+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
        index: 10253usize,
        id: "a5f43e7aa12a0e9b",
        pattern: "^(season (?<season>\\d+))|(?<specials>specials)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Extras/Metadata/Consumers/Wdtv/WdtvMetadata.cs",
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
    fn setup_native_c112977ae811c804(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C112977AE811C804,
        GROUP_NAME,
        "count_dotnet_warning_error_file_line_c112977ae811c804"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c112977ae811c804)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c112977ae811c804)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c112977ae811c804)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c112977ae811c804)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c112977ae811c804)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c112977ae811c804)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c112977ae811c804)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c112977ae811c804)]
    #[bench::space_run(args = (8usize), setup = setup_native_c112977ae811c804)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c112977ae811c804)]
    #[bench::alternating(args = (10usize), setup = setup_native_c112977ae811c804)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c112977ae811c804)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c112977ae811c804)]
    fn native_c112977ae811c804(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c112977ae811c804"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c112977ae811c804(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C112977AE811C804,
        GROUP_NAME,
        "count_rust_warning_error_file_line_c112977ae811c804"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c112977ae811c804)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c112977ae811c804)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c112977ae811c804)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c112977ae811c804)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c112977ae811c804)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c112977ae811c804)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c112977ae811c804)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c112977ae811c804)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c112977ae811c804)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c112977ae811c804)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c112977ae811c804)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c112977ae811c804)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c112977ae811c804)]
    fn rust_c112977ae811c804(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c112977ae811c804"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c112977ae811c804(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C112977AE811C804,
        GROUP_NAME,
        "count_rust_warning_error_file_line_c112977ae811c804"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c112977ae811c804)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c112977ae811c804)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c112977ae811c804)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c112977ae811c804)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c112977ae811c804)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c112977ae811c804)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c112977ae811c804)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c112977ae811c804)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c112977ae811c804)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c112977ae811c804)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c112977ae811c804)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c112977ae811c804)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c112977ae811c804)]
    fn reference_c112977ae811c804(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c112977ae811c804"
        );
        std::hint::black_box(result)
    }
    fn setup_native_691b87098677024b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_691B87098677024B,
        GROUP_NAME,
        "count_dotnet_rgb_1_0_9_691b87098677024b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_691b87098677024b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_691b87098677024b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_691b87098677024b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_691b87098677024b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_691b87098677024b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_691b87098677024b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_691b87098677024b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_691b87098677024b)]
    #[bench::space_run(args = (8usize), setup = setup_native_691b87098677024b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_691b87098677024b)]
    #[bench::alternating(args = (10usize), setup = setup_native_691b87098677024b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_691b87098677024b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_691b87098677024b)]
    fn native_691b87098677024b(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_691b87098677024b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_691b87098677024b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_691B87098677024B,
        GROUP_NAME,
        "count_rust_rgb_1_0_9_691b87098677024b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_691b87098677024b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_691b87098677024b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_691b87098677024b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_691b87098677024b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_691b87098677024b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_691b87098677024b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_691b87098677024b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_691b87098677024b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_691b87098677024b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_691b87098677024b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_691b87098677024b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_691b87098677024b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_691b87098677024b)]
    fn rust_691b87098677024b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_691b87098677024b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_691b87098677024b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_691B87098677024B,
        GROUP_NAME,
        "count_rust_rgb_1_0_9_691b87098677024b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_691b87098677024b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_691b87098677024b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_691b87098677024b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_691b87098677024b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_691b87098677024b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_691b87098677024b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_691b87098677024b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_691b87098677024b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_691b87098677024b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_691b87098677024b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_691b87098677024b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_691b87098677024b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_691b87098677024b)]
    fn reference_691b87098677024b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_691b87098677024b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6984b9072abf4776(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6984B9072ABF4776,
        GROUP_NAME,
        "count_dotnet_season_season_d_2_6984b9072abf4776"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6984b9072abf4776)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6984b9072abf4776)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6984b9072abf4776)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6984b9072abf4776)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6984b9072abf4776)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6984b9072abf4776)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6984b9072abf4776)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6984b9072abf4776)]
    #[bench::space_run(args = (8usize), setup = setup_native_6984b9072abf4776)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6984b9072abf4776)]
    #[bench::alternating(args = (10usize), setup = setup_native_6984b9072abf4776)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6984b9072abf4776)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6984b9072abf4776)]
    fn native_6984b9072abf4776(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6984b9072abf4776"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6984b9072abf4776(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6984B9072ABF4776,
        GROUP_NAME,
        "count_rust_season_season_d_2_6984b9072abf4776"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6984b9072abf4776)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6984b9072abf4776)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6984b9072abf4776)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6984b9072abf4776)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6984b9072abf4776)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6984b9072abf4776)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6984b9072abf4776)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6984b9072abf4776)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6984b9072abf4776)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6984b9072abf4776)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6984b9072abf4776)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6984b9072abf4776)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6984b9072abf4776)]
    fn rust_6984b9072abf4776(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6984b9072abf4776"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6984b9072abf4776(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6984B9072ABF4776,
        GROUP_NAME,
        "count_rust_season_season_d_2_6984b9072abf4776"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6984b9072abf4776)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6984b9072abf4776)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6984b9072abf4776)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6984b9072abf4776)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6984b9072abf4776)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6984b9072abf4776)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6984b9072abf4776)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6984b9072abf4776)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6984b9072abf4776)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6984b9072abf4776)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6984b9072abf4776)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6984b9072abf4776)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6984b9072abf4776)]
    fn reference_6984b9072abf4776(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6984b9072abf4776"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c30e3cb4c871fa31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C30E3CB4C871FA31,
        GROUP_NAME,
        "count_dotnet_pattern_c30e3cb4c871fa31"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c30e3cb4c871fa31)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c30e3cb4c871fa31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c30e3cb4c871fa31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c30e3cb4c871fa31)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c30e3cb4c871fa31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c30e3cb4c871fa31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c30e3cb4c871fa31)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c30e3cb4c871fa31)]
    #[bench::space_run(args = (8usize), setup = setup_native_c30e3cb4c871fa31)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c30e3cb4c871fa31)]
    #[bench::alternating(args = (10usize), setup = setup_native_c30e3cb4c871fa31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c30e3cb4c871fa31)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c30e3cb4c871fa31)]
    fn native_c30e3cb4c871fa31(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c30e3cb4c871fa31"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c30e3cb4c871fa31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C30E3CB4C871FA31,
        GROUP_NAME,
        "count_rust_pattern_c30e3cb4c871fa31"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c30e3cb4c871fa31)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c30e3cb4c871fa31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c30e3cb4c871fa31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c30e3cb4c871fa31)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c30e3cb4c871fa31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c30e3cb4c871fa31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c30e3cb4c871fa31)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c30e3cb4c871fa31)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c30e3cb4c871fa31)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c30e3cb4c871fa31)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c30e3cb4c871fa31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c30e3cb4c871fa31)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c30e3cb4c871fa31)]
    fn rust_c30e3cb4c871fa31(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c30e3cb4c871fa31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c30e3cb4c871fa31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C30E3CB4C871FA31,
        GROUP_NAME,
        "count_rust_pattern_c30e3cb4c871fa31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c30e3cb4c871fa31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c30e3cb4c871fa31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c30e3cb4c871fa31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c30e3cb4c871fa31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c30e3cb4c871fa31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c30e3cb4c871fa31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c30e3cb4c871fa31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c30e3cb4c871fa31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c30e3cb4c871fa31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c30e3cb4c871fa31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c30e3cb4c871fa31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c30e3cb4c871fa31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c30e3cb4c871fa31)]
    fn reference_c30e3cb4c871fa31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c30e3cb4c871fa31"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e1477baf5c40b5dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E1477BAF5C40B5DC,
        GROUP_NAME,
        "count_dotnet_pattern_e1477baf5c40b5dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e1477baf5c40b5dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1477baf5c40b5dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1477baf5c40b5dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1477baf5c40b5dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1477baf5c40b5dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1477baf5c40b5dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1477baf5c40b5dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1477baf5c40b5dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1477baf5c40b5dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1477baf5c40b5dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1477baf5c40b5dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1477baf5c40b5dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1477baf5c40b5dc)]
    fn native_e1477baf5c40b5dc(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1477baf5c40b5dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1477baf5c40b5dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1477BAF5C40B5DC,
        GROUP_NAME,
        "count_rust_pattern_e1477baf5c40b5dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1477baf5c40b5dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1477baf5c40b5dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1477baf5c40b5dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1477baf5c40b5dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1477baf5c40b5dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1477baf5c40b5dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1477baf5c40b5dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1477baf5c40b5dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1477baf5c40b5dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1477baf5c40b5dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1477baf5c40b5dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1477baf5c40b5dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1477baf5c40b5dc)]
    fn rust_e1477baf5c40b5dc(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1477baf5c40b5dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1477baf5c40b5dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1477BAF5C40B5DC,
        GROUP_NAME,
        "count_rust_pattern_e1477baf5c40b5dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1477baf5c40b5dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1477baf5c40b5dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1477baf5c40b5dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1477baf5c40b5dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1477baf5c40b5dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1477baf5c40b5dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1477baf5c40b5dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1477baf5c40b5dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1477baf5c40b5dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1477baf5c40b5dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1477baf5c40b5dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1477baf5c40b5dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1477baf5c40b5dc)]
    fn reference_e1477baf5c40b5dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1477baf5c40b5dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a29fb28969a8b8b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A29FB28969A8B8B8,
        GROUP_NAME,
        "count_dotnet_az_a_z_a_a29fb28969a8b8b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a29fb28969a8b8b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a29fb28969a8b8b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a29fb28969a8b8b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a29fb28969a8b8b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a29fb28969a8b8b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a29fb28969a8b8b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a29fb28969a8b8b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a29fb28969a8b8b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_a29fb28969a8b8b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a29fb28969a8b8b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_a29fb28969a8b8b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a29fb28969a8b8b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a29fb28969a8b8b8)]
    fn native_a29fb28969a8b8b8(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a29fb28969a8b8b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a29fb28969a8b8b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A29FB28969A8B8B8,
        GROUP_NAME,
        "count_rust_az_a_z_a_a29fb28969a8b8b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a29fb28969a8b8b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a29fb28969a8b8b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a29fb28969a8b8b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a29fb28969a8b8b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a29fb28969a8b8b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a29fb28969a8b8b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a29fb28969a8b8b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a29fb28969a8b8b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a29fb28969a8b8b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a29fb28969a8b8b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a29fb28969a8b8b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a29fb28969a8b8b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a29fb28969a8b8b8)]
    fn rust_a29fb28969a8b8b8(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a29fb28969a8b8b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a29fb28969a8b8b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A29FB28969A8B8B8,
        GROUP_NAME,
        "count_rust_az_a_z_a_a29fb28969a8b8b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a29fb28969a8b8b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a29fb28969a8b8b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a29fb28969a8b8b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a29fb28969a8b8b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a29fb28969a8b8b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a29fb28969a8b8b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a29fb28969a8b8b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a29fb28969a8b8b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a29fb28969a8b8b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a29fb28969a8b8b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a29fb28969a8b8b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a29fb28969a8b8b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a29fb28969a8b8b8)]
    fn reference_a29fb28969a8b8b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a29fb28969a8b8b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_719e0ead85a87a60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_719E0EAD85A87A60,
        GROUP_NAME,
        "count_dotnet_mediafile_mediafile_extrafil_719e0ead85a87a60"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_719e0ead85a87a60)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_719e0ead85a87a60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_719e0ead85a87a60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_719e0ead85a87a60)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_719e0ead85a87a60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_719e0ead85a87a60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_719e0ead85a87a60)]
    #[bench::zero_run(args = (7usize), setup = setup_native_719e0ead85a87a60)]
    #[bench::space_run(args = (8usize), setup = setup_native_719e0ead85a87a60)]
    #[bench::newline_run(args = (9usize), setup = setup_native_719e0ead85a87a60)]
    #[bench::alternating(args = (10usize), setup = setup_native_719e0ead85a87a60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_719e0ead85a87a60)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_719e0ead85a87a60)]
    fn native_719e0ead85a87a60(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_719e0ead85a87a60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_719e0ead85a87a60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_719E0EAD85A87A60,
        GROUP_NAME,
        "count_rust_mediafile_mediafile_extrafil_719e0ead85a87a60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_719e0ead85a87a60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_719e0ead85a87a60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_719e0ead85a87a60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_719e0ead85a87a60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_719e0ead85a87a60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_719e0ead85a87a60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_719e0ead85a87a60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_719e0ead85a87a60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_719e0ead85a87a60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_719e0ead85a87a60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_719e0ead85a87a60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_719e0ead85a87a60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_719e0ead85a87a60)]
    fn rust_719e0ead85a87a60(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_719e0ead85a87a60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_719e0ead85a87a60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_719E0EAD85A87A60,
        GROUP_NAME,
        "count_rust_mediafile_mediafile_extrafil_719e0ead85a87a60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_719e0ead85a87a60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_719e0ead85a87a60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_719e0ead85a87a60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_719e0ead85a87a60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_719e0ead85a87a60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_719e0ead85a87a60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_719e0ead85a87a60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_719e0ead85a87a60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_719e0ead85a87a60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_719e0ead85a87a60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_719e0ead85a87a60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_719e0ead85a87a60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_719e0ead85a87a60)]
    fn reference_719e0ead85a87a60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_719e0ead85a87a60"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef8e2ac3db8a4b8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF8E2AC3DB8A4B8A,
        GROUP_NAME,
        "count_dotnet_b_19_20_d_ef8e2ac3db8a4b8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef8e2ac3db8a4b8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef8e2ac3db8a4b8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef8e2ac3db8a4b8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef8e2ac3db8a4b8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef8e2ac3db8a4b8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef8e2ac3db8a4b8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef8e2ac3db8a4b8a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef8e2ac3db8a4b8a)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef8e2ac3db8a4b8a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef8e2ac3db8a4b8a)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef8e2ac3db8a4b8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef8e2ac3db8a4b8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef8e2ac3db8a4b8a)]
    fn native_ef8e2ac3db8a4b8a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef8e2ac3db8a4b8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef8e2ac3db8a4b8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF8E2AC3DB8A4B8A,
        GROUP_NAME,
        "count_rust_b_19_20_d_ef8e2ac3db8a4b8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef8e2ac3db8a4b8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef8e2ac3db8a4b8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef8e2ac3db8a4b8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef8e2ac3db8a4b8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef8e2ac3db8a4b8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef8e2ac3db8a4b8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef8e2ac3db8a4b8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef8e2ac3db8a4b8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef8e2ac3db8a4b8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef8e2ac3db8a4b8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef8e2ac3db8a4b8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef8e2ac3db8a4b8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef8e2ac3db8a4b8a)]
    fn rust_ef8e2ac3db8a4b8a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef8e2ac3db8a4b8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef8e2ac3db8a4b8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF8E2AC3DB8A4B8A,
        GROUP_NAME,
        "count_rust_b_19_20_d_ef8e2ac3db8a4b8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef8e2ac3db8a4b8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef8e2ac3db8a4b8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef8e2ac3db8a4b8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef8e2ac3db8a4b8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef8e2ac3db8a4b8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef8e2ac3db8a4b8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef8e2ac3db8a4b8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef8e2ac3db8a4b8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef8e2ac3db8a4b8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef8e2ac3db8a4b8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef8e2ac3db8a4b8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef8e2ac3db8a4b8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef8e2ac3db8a4b8a)]
    fn reference_ef8e2ac3db8a4b8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef8e2ac3db8a4b8a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e8448155634a5931(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E8448155634A5931,
        GROUP_NAME,
        "count_dotnet_i_b_monday_tuesday_e8448155634a5931"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e8448155634a5931)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e8448155634a5931)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e8448155634a5931)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e8448155634a5931)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e8448155634a5931)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e8448155634a5931)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e8448155634a5931)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e8448155634a5931)]
    #[bench::space_run(args = (8usize), setup = setup_native_e8448155634a5931)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e8448155634a5931)]
    #[bench::alternating(args = (10usize), setup = setup_native_e8448155634a5931)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e8448155634a5931)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e8448155634a5931)]
    fn native_e8448155634a5931(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e8448155634a5931"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8448155634a5931(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E8448155634A5931,
        GROUP_NAME,
        "count_rust_i_b_monday_tuesday_e8448155634a5931"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e8448155634a5931)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8448155634a5931)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8448155634a5931)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8448155634a5931)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8448155634a5931)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8448155634a5931)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8448155634a5931)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8448155634a5931)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8448155634a5931)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8448155634a5931)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8448155634a5931)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8448155634a5931)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8448155634a5931)]
    fn rust_e8448155634a5931(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8448155634a5931"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8448155634a5931(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8448155634A5931,
        GROUP_NAME,
        "count_rust_i_b_monday_tuesday_e8448155634a5931"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8448155634a5931)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8448155634a5931)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8448155634a5931)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8448155634a5931)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8448155634a5931)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8448155634a5931)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8448155634a5931)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8448155634a5931)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8448155634a5931)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8448155634a5931)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8448155634a5931)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8448155634a5931)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8448155634a5931)]
    fn reference_e8448155634a5931(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8448155634a5931"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e40bff71591b2dc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E40BFF71591B2DC0,
        GROUP_NAME,
        "count_dotnet_b_espa_n_ol_e40bff71591b2dc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e40bff71591b2dc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e40bff71591b2dc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e40bff71591b2dc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e40bff71591b2dc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e40bff71591b2dc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e40bff71591b2dc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e40bff71591b2dc0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e40bff71591b2dc0)]
    #[bench::space_run(args = (8usize), setup = setup_native_e40bff71591b2dc0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e40bff71591b2dc0)]
    #[bench::alternating(args = (10usize), setup = setup_native_e40bff71591b2dc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e40bff71591b2dc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e40bff71591b2dc0)]
    fn native_e40bff71591b2dc0(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e40bff71591b2dc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e40bff71591b2dc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E40BFF71591B2DC0,
        GROUP_NAME,
        "count_rust_b_espa_n_ol_e40bff71591b2dc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e40bff71591b2dc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e40bff71591b2dc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e40bff71591b2dc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e40bff71591b2dc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e40bff71591b2dc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e40bff71591b2dc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e40bff71591b2dc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e40bff71591b2dc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e40bff71591b2dc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e40bff71591b2dc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e40bff71591b2dc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e40bff71591b2dc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e40bff71591b2dc0)]
    fn rust_e40bff71591b2dc0(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e40bff71591b2dc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e40bff71591b2dc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E40BFF71591B2DC0,
        GROUP_NAME,
        "count_rust_b_espa_n_ol_e40bff71591b2dc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e40bff71591b2dc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e40bff71591b2dc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e40bff71591b2dc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e40bff71591b2dc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e40bff71591b2dc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e40bff71591b2dc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e40bff71591b2dc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e40bff71591b2dc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e40bff71591b2dc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e40bff71591b2dc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e40bff71591b2dc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e40bff71591b2dc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e40bff71591b2dc0)]
    fn reference_e40bff71591b2dc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e40bff71591b2dc0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_521af9eb8b408b10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_521AF9EB8B408B10,
        GROUP_NAME,
        "count_dotnet_b_part_special_edition_521af9eb8b408b10"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_521af9eb8b408b10)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_521af9eb8b408b10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_521af9eb8b408b10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_521af9eb8b408b10)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_521af9eb8b408b10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_521af9eb8b408b10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_521af9eb8b408b10)]
    #[bench::zero_run(args = (7usize), setup = setup_native_521af9eb8b408b10)]
    #[bench::space_run(args = (8usize), setup = setup_native_521af9eb8b408b10)]
    #[bench::newline_run(args = (9usize), setup = setup_native_521af9eb8b408b10)]
    #[bench::alternating(args = (10usize), setup = setup_native_521af9eb8b408b10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_521af9eb8b408b10)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_521af9eb8b408b10)]
    fn native_521af9eb8b408b10(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_521af9eb8b408b10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_521af9eb8b408b10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_521AF9EB8B408B10,
        GROUP_NAME,
        "count_rust_b_part_special_edition_521af9eb8b408b10"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_521af9eb8b408b10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_521af9eb8b408b10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_521af9eb8b408b10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_521af9eb8b408b10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_521af9eb8b408b10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_521af9eb8b408b10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_521af9eb8b408b10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_521af9eb8b408b10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_521af9eb8b408b10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_521af9eb8b408b10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_521af9eb8b408b10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_521af9eb8b408b10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_521af9eb8b408b10)]
    fn rust_521af9eb8b408b10(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_521af9eb8b408b10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_521af9eb8b408b10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_521AF9EB8B408B10,
        GROUP_NAME,
        "count_rust_b_part_special_edition_521af9eb8b408b10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_521af9eb8b408b10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_521af9eb8b408b10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_521af9eb8b408b10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_521af9eb8b408b10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_521af9eb8b408b10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_521af9eb8b408b10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_521af9eb8b408b10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_521af9eb8b408b10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_521af9eb8b408b10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_521af9eb8b408b10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_521af9eb8b408b10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_521af9eb8b408b10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_521af9eb8b408b10)]
    fn reference_521af9eb8b408b10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_521af9eb8b408b10"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d2b41366e5d5cd5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D2B41366E5D5CD5D,
        GROUP_NAME,
        "count_dotnet_i_btomorrow_s_at_d2b41366e5d5cd5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d2b41366e5d5cd5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d2b41366e5d5cd5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d2b41366e5d5cd5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d2b41366e5d5cd5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d2b41366e5d5cd5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d2b41366e5d5cd5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d2b41366e5d5cd5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d2b41366e5d5cd5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_d2b41366e5d5cd5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d2b41366e5d5cd5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_d2b41366e5d5cd5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d2b41366e5d5cd5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d2b41366e5d5cd5d)]
    fn native_d2b41366e5d5cd5d(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d2b41366e5d5cd5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2b41366e5d5cd5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2B41366E5D5CD5D,
        GROUP_NAME,
        "count_rust_i_btomorrow_s_at_d2b41366e5d5cd5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2b41366e5d5cd5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2b41366e5d5cd5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2b41366e5d5cd5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2b41366e5d5cd5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2b41366e5d5cd5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2b41366e5d5cd5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2b41366e5d5cd5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2b41366e5d5cd5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2b41366e5d5cd5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2b41366e5d5cd5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2b41366e5d5cd5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2b41366e5d5cd5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2b41366e5d5cd5d)]
    fn rust_d2b41366e5d5cd5d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2b41366e5d5cd5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2b41366e5d5cd5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2B41366E5D5CD5D,
        GROUP_NAME,
        "count_rust_i_btomorrow_s_at_d2b41366e5d5cd5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2b41366e5d5cd5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2b41366e5d5cd5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2b41366e5d5cd5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2b41366e5d5cd5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2b41366e5d5cd5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2b41366e5d5cd5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2b41366e5d5cd5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2b41366e5d5cd5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2b41366e5d5cd5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2b41366e5d5cd5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2b41366e5d5cd5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2b41366e5d5cd5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2b41366e5d5cd5d)]
    fn reference_d2b41366e5d5cd5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2b41366e5d5cd5d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3dd347f61fb57bf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3DD347F61FB57BF7,
        GROUP_NAME,
        "count_dotnet_i_btoday_s_at_3dd347f61fb57bf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3dd347f61fb57bf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3dd347f61fb57bf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3dd347f61fb57bf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3dd347f61fb57bf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3dd347f61fb57bf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3dd347f61fb57bf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3dd347f61fb57bf7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3dd347f61fb57bf7)]
    #[bench::space_run(args = (8usize), setup = setup_native_3dd347f61fb57bf7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3dd347f61fb57bf7)]
    #[bench::alternating(args = (10usize), setup = setup_native_3dd347f61fb57bf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3dd347f61fb57bf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3dd347f61fb57bf7)]
    fn native_3dd347f61fb57bf7(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3dd347f61fb57bf7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3dd347f61fb57bf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3DD347F61FB57BF7,
        GROUP_NAME,
        "count_rust_i_btoday_s_at_3dd347f61fb57bf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3dd347f61fb57bf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3dd347f61fb57bf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3dd347f61fb57bf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3dd347f61fb57bf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3dd347f61fb57bf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3dd347f61fb57bf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3dd347f61fb57bf7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3dd347f61fb57bf7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3dd347f61fb57bf7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3dd347f61fb57bf7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3dd347f61fb57bf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3dd347f61fb57bf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3dd347f61fb57bf7)]
    fn rust_3dd347f61fb57bf7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3dd347f61fb57bf7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3dd347f61fb57bf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DD347F61FB57BF7,
        GROUP_NAME,
        "count_rust_i_btoday_s_at_3dd347f61fb57bf7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3dd347f61fb57bf7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3dd347f61fb57bf7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3dd347f61fb57bf7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3dd347f61fb57bf7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3dd347f61fb57bf7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3dd347f61fb57bf7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3dd347f61fb57bf7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3dd347f61fb57bf7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3dd347f61fb57bf7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3dd347f61fb57bf7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3dd347f61fb57bf7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3dd347f61fb57bf7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3dd347f61fb57bf7)]
    fn reference_3dd347f61fb57bf7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3dd347f61fb57bf7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43cf82c3d90a1968(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43CF82C3D90A1968,
        GROUP_NAME,
        "count_dotnet_i_byesterday_s_at_43cf82c3d90a1968"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43cf82c3d90a1968)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43cf82c3d90a1968)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43cf82c3d90a1968)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43cf82c3d90a1968)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43cf82c3d90a1968)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43cf82c3d90a1968)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43cf82c3d90a1968)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43cf82c3d90a1968)]
    #[bench::space_run(args = (8usize), setup = setup_native_43cf82c3d90a1968)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43cf82c3d90a1968)]
    #[bench::alternating(args = (10usize), setup = setup_native_43cf82c3d90a1968)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43cf82c3d90a1968)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43cf82c3d90a1968)]
    fn native_43cf82c3d90a1968(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43cf82c3d90a1968"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43cf82c3d90a1968(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43CF82C3D90A1968,
        GROUP_NAME,
        "count_rust_i_byesterday_s_at_43cf82c3d90a1968"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43cf82c3d90a1968)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43cf82c3d90a1968)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43cf82c3d90a1968)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43cf82c3d90a1968)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43cf82c3d90a1968)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43cf82c3d90a1968)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43cf82c3d90a1968)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43cf82c3d90a1968)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43cf82c3d90a1968)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43cf82c3d90a1968)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43cf82c3d90a1968)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43cf82c3d90a1968)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43cf82c3d90a1968)]
    fn rust_43cf82c3d90a1968(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43cf82c3d90a1968"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43cf82c3d90a1968(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43CF82C3D90A1968,
        GROUP_NAME,
        "count_rust_i_byesterday_s_at_43cf82c3d90a1968"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43cf82c3d90a1968)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43cf82c3d90a1968)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43cf82c3d90a1968)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43cf82c3d90a1968)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43cf82c3d90a1968)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43cf82c3d90a1968)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43cf82c3d90a1968)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43cf82c3d90a1968)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43cf82c3d90a1968)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43cf82c3d90a1968)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43cf82c3d90a1968)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43cf82c3d90a1968)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43cf82c3d90a1968)]
    fn reference_43cf82c3d90a1968(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43cf82c3d90a1968"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e87a5471a16f447(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E87A5471A16F447,
        GROUP_NAME,
        "count_dotnet_b_https_ftp_ftps_6e87a5471a16f447"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e87a5471a16f447)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e87a5471a16f447)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e87a5471a16f447)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e87a5471a16f447)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e87a5471a16f447)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e87a5471a16f447)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e87a5471a16f447)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e87a5471a16f447)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e87a5471a16f447)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e87a5471a16f447)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e87a5471a16f447)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e87a5471a16f447)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e87a5471a16f447)]
    fn native_6e87a5471a16f447(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e87a5471a16f447"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e87a5471a16f447(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E87A5471A16F447,
        GROUP_NAME,
        "count_rust_b_https_ftp_ftps_6e87a5471a16f447"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e87a5471a16f447)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e87a5471a16f447)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e87a5471a16f447)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e87a5471a16f447)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e87a5471a16f447)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e87a5471a16f447)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e87a5471a16f447)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e87a5471a16f447)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e87a5471a16f447)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e87a5471a16f447)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e87a5471a16f447)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e87a5471a16f447)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e87a5471a16f447)]
    fn rust_6e87a5471a16f447(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e87a5471a16f447"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e87a5471a16f447(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E87A5471A16F447,
        GROUP_NAME,
        "count_rust_b_https_ftp_ftps_6e87a5471a16f447"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e87a5471a16f447)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e87a5471a16f447)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e87a5471a16f447)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e87a5471a16f447)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e87a5471a16f447)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e87a5471a16f447)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e87a5471a16f447)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e87a5471a16f447)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e87a5471a16f447)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e87a5471a16f447)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e87a5471a16f447)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e87a5471a16f447)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e87a5471a16f447)]
    fn reference_6e87a5471a16f447(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e87a5471a16f447"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79088155b7a24482(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_79088155B7A24482,
        GROUP_NAME,
        "count_dotnet_b_19_20_21_79088155b7a24482"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_79088155b7a24482)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79088155b7a24482)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79088155b7a24482)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79088155b7a24482)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79088155b7a24482)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79088155b7a24482)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79088155b7a24482)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79088155b7a24482)]
    #[bench::space_run(args = (8usize), setup = setup_native_79088155b7a24482)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79088155b7a24482)]
    #[bench::alternating(args = (10usize), setup = setup_native_79088155b7a24482)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79088155b7a24482)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79088155b7a24482)]
    fn native_79088155b7a24482(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79088155b7a24482"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79088155b7a24482(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79088155B7A24482,
        GROUP_NAME,
        "count_rust_b_19_20_21_79088155b7a24482"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79088155b7a24482)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79088155b7a24482)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79088155b7a24482)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79088155b7a24482)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79088155b7a24482)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79088155b7a24482)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79088155b7a24482)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79088155b7a24482)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79088155b7a24482)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79088155b7a24482)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79088155b7a24482)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79088155b7a24482)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79088155b7a24482)]
    fn rust_79088155b7a24482(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79088155b7a24482"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79088155b7a24482(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79088155B7A24482,
        GROUP_NAME,
        "count_rust_b_19_20_21_79088155b7a24482"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79088155b7a24482)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79088155b7a24482)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79088155b7a24482)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79088155b7a24482)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79088155b7a24482)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79088155b7a24482)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79088155b7a24482)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79088155b7a24482)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79088155b7a24482)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79088155b7a24482)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79088155b7a24482)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79088155b7a24482)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79088155b7a24482)]
    fn reference_79088155b7a24482(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79088155b7a24482"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5d41db3cafdd14a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5D41DB3CAFDD14A,
        GROUP_NAME,
        "count_dotnet_b_legendado_leg_dublado_e5d41db3cafdd14a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5d41db3cafdd14a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5d41db3cafdd14a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5d41db3cafdd14a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5d41db3cafdd14a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5d41db3cafdd14a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5d41db3cafdd14a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5d41db3cafdd14a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5d41db3cafdd14a)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5d41db3cafdd14a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5d41db3cafdd14a)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5d41db3cafdd14a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5d41db3cafdd14a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5d41db3cafdd14a)]
    fn native_e5d41db3cafdd14a(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5d41db3cafdd14a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5d41db3cafdd14a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5D41DB3CAFDD14A,
        GROUP_NAME,
        "count_rust_b_legendado_leg_dublado_e5d41db3cafdd14a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5d41db3cafdd14a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5d41db3cafdd14a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5d41db3cafdd14a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5d41db3cafdd14a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5d41db3cafdd14a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5d41db3cafdd14a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5d41db3cafdd14a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5d41db3cafdd14a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5d41db3cafdd14a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5d41db3cafdd14a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5d41db3cafdd14a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5d41db3cafdd14a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5d41db3cafdd14a)]
    fn rust_e5d41db3cafdd14a(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5d41db3cafdd14a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5d41db3cafdd14a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5D41DB3CAFDD14A,
        GROUP_NAME,
        "count_rust_b_legendado_leg_dublado_e5d41db3cafdd14a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5d41db3cafdd14a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5d41db3cafdd14a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5d41db3cafdd14a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5d41db3cafdd14a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5d41db3cafdd14a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5d41db3cafdd14a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5d41db3cafdd14a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5d41db3cafdd14a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5d41db3cafdd14a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5d41db3cafdd14a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5d41db3cafdd14a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5d41db3cafdd14a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5d41db3cafdd14a)]
    fn reference_e5d41db3cafdd14a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5d41db3cafdd14a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_444708caa23b88f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_444708CAA23B88F7, GROUP_NAME, "count_dotnet_s_444708caa23b88f7")]
    #[bench::empty(args = (0usize), setup = setup_native_444708caa23b88f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_444708caa23b88f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_444708caa23b88f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_444708caa23b88f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_444708caa23b88f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_444708caa23b88f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_444708caa23b88f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_444708caa23b88f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_444708caa23b88f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_444708caa23b88f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_444708caa23b88f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_444708caa23b88f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_444708caa23b88f7)]
    fn native_444708caa23b88f7(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_444708caa23b88f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_444708caa23b88f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_444708CAA23B88F7, GROUP_NAME, "count_rust_s_444708caa23b88f7")]
    #[bench::empty(args = (0usize), setup = setup_rust_444708caa23b88f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_444708caa23b88f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_444708caa23b88f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_444708caa23b88f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_444708caa23b88f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_444708caa23b88f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_444708caa23b88f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_444708caa23b88f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_444708caa23b88f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_444708caa23b88f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_444708caa23b88f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_444708caa23b88f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_444708caa23b88f7)]
    fn rust_444708caa23b88f7(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_444708caa23b88f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_444708caa23b88f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_444708CAA23B88F7,
        GROUP_NAME,
        "count_rust_s_444708caa23b88f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_444708caa23b88f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_444708caa23b88f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_444708caa23b88f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_444708caa23b88f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_444708caa23b88f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_444708caa23b88f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_444708caa23b88f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_444708caa23b88f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_444708caa23b88f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_444708caa23b88f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_444708caa23b88f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_444708caa23b88f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_444708caa23b88f7)]
    fn reference_444708caa23b88f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_444708caa23b88f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a495b58fe529c730(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A495B58FE529C730,
        GROUP_NAME,
        "count_dotnet_d_x_m_dvd_a495b58fe529c730"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a495b58fe529c730)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a495b58fe529c730)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a495b58fe529c730)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a495b58fe529c730)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a495b58fe529c730)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a495b58fe529c730)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a495b58fe529c730)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a495b58fe529c730)]
    #[bench::space_run(args = (8usize), setup = setup_native_a495b58fe529c730)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a495b58fe529c730)]
    #[bench::alternating(args = (10usize), setup = setup_native_a495b58fe529c730)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a495b58fe529c730)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a495b58fe529c730)]
    fn native_a495b58fe529c730(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a495b58fe529c730"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a495b58fe529c730(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A495B58FE529C730,
        GROUP_NAME,
        "count_rust_d_x_m_dvd_a495b58fe529c730"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a495b58fe529c730)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a495b58fe529c730)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a495b58fe529c730)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a495b58fe529c730)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a495b58fe529c730)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a495b58fe529c730)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a495b58fe529c730)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a495b58fe529c730)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a495b58fe529c730)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a495b58fe529c730)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a495b58fe529c730)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a495b58fe529c730)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a495b58fe529c730)]
    fn rust_a495b58fe529c730(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a495b58fe529c730"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a495b58fe529c730(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A495B58FE529C730,
        GROUP_NAME,
        "count_rust_d_x_m_dvd_a495b58fe529c730"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a495b58fe529c730)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a495b58fe529c730)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a495b58fe529c730)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a495b58fe529c730)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a495b58fe529c730)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a495b58fe529c730)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a495b58fe529c730)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a495b58fe529c730)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a495b58fe529c730)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a495b58fe529c730)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a495b58fe529c730)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a495b58fe529c730)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a495b58fe529c730)]
    fn reference_a495b58fe529c730(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a495b58fe529c730"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5cdd1f04a020dd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5CDD1F04A020DD0,
        GROUP_NAME,
        "count_dotnet_s_d_part_pt_a5cdd1f04a020dd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5cdd1f04a020dd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5cdd1f04a020dd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5cdd1f04a020dd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5cdd1f04a020dd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5cdd1f04a020dd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5cdd1f04a020dd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5cdd1f04a020dd0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5cdd1f04a020dd0)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5cdd1f04a020dd0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5cdd1f04a020dd0)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5cdd1f04a020dd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5cdd1f04a020dd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5cdd1f04a020dd0)]
    fn native_a5cdd1f04a020dd0(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5cdd1f04a020dd0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5cdd1f04a020dd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5CDD1F04A020DD0,
        GROUP_NAME,
        "count_rust_s_d_part_pt_a5cdd1f04a020dd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5cdd1f04a020dd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5cdd1f04a020dd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5cdd1f04a020dd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5cdd1f04a020dd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5cdd1f04a020dd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5cdd1f04a020dd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5cdd1f04a020dd0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5cdd1f04a020dd0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5cdd1f04a020dd0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5cdd1f04a020dd0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5cdd1f04a020dd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5cdd1f04a020dd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5cdd1f04a020dd0)]
    fn rust_a5cdd1f04a020dd0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5cdd1f04a020dd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5cdd1f04a020dd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5CDD1F04A020DD0,
        GROUP_NAME,
        "count_rust_s_d_part_pt_a5cdd1f04a020dd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5cdd1f04a020dd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5cdd1f04a020dd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5cdd1f04a020dd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5cdd1f04a020dd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5cdd1f04a020dd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5cdd1f04a020dd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5cdd1f04a020dd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5cdd1f04a020dd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5cdd1f04a020dd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5cdd1f04a020dd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5cdd1f04a020dd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5cdd1f04a020dd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5cdd1f04a020dd0)]
    fn reference_a5cdd1f04a020dd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5cdd1f04a020dd0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b07eb170150b03af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B07EB170150B03AF,
        GROUP_NAME,
        "count_dotnet_c_users_secret_b07eb170150b03af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b07eb170150b03af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b07eb170150b03af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b07eb170150b03af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b07eb170150b03af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b07eb170150b03af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b07eb170150b03af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b07eb170150b03af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b07eb170150b03af)]
    #[bench::space_run(args = (8usize), setup = setup_native_b07eb170150b03af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b07eb170150b03af)]
    #[bench::alternating(args = (10usize), setup = setup_native_b07eb170150b03af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b07eb170150b03af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b07eb170150b03af)]
    fn native_b07eb170150b03af(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b07eb170150b03af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b07eb170150b03af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B07EB170150B03AF,
        GROUP_NAME,
        "count_rust_c_users_secret_b07eb170150b03af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b07eb170150b03af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b07eb170150b03af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b07eb170150b03af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b07eb170150b03af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b07eb170150b03af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b07eb170150b03af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b07eb170150b03af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b07eb170150b03af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b07eb170150b03af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b07eb170150b03af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b07eb170150b03af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b07eb170150b03af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b07eb170150b03af)]
    fn rust_b07eb170150b03af(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b07eb170150b03af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b07eb170150b03af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B07EB170150B03AF,
        GROUP_NAME,
        "count_rust_c_users_secret_b07eb170150b03af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b07eb170150b03af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b07eb170150b03af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b07eb170150b03af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b07eb170150b03af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b07eb170150b03af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b07eb170150b03af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b07eb170150b03af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b07eb170150b03af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b07eb170150b03af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b07eb170150b03af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b07eb170150b03af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b07eb170150b03af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b07eb170150b03af)]
    fn reference_b07eb170150b03af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b07eb170150b03af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fce887a1955422ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FCE887A1955422AE,
        GROUP_NAME,
        "count_dotnet_nodemode_nodemode_a_za_fce887a1955422ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fce887a1955422ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fce887a1955422ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fce887a1955422ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fce887a1955422ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fce887a1955422ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fce887a1955422ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fce887a1955422ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fce887a1955422ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_fce887a1955422ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fce887a1955422ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_fce887a1955422ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fce887a1955422ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fce887a1955422ae)]
    fn native_fce887a1955422ae(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fce887a1955422ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fce887a1955422ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCE887A1955422AE,
        GROUP_NAME,
        "count_rust_nodemode_nodemode_a_za_fce887a1955422ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fce887a1955422ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fce887a1955422ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fce887a1955422ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fce887a1955422ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fce887a1955422ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fce887a1955422ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fce887a1955422ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fce887a1955422ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fce887a1955422ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fce887a1955422ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fce887a1955422ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fce887a1955422ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fce887a1955422ae)]
    fn rust_fce887a1955422ae(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fce887a1955422ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fce887a1955422ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCE887A1955422AE,
        GROUP_NAME,
        "count_rust_nodemode_nodemode_a_za_fce887a1955422ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fce887a1955422ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fce887a1955422ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fce887a1955422ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fce887a1955422ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fce887a1955422ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fce887a1955422ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fce887a1955422ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fce887a1955422ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fce887a1955422ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fce887a1955422ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fce887a1955422ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fce887a1955422ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fce887a1955422ae)]
    fn reference_fce887a1955422ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fce887a1955422ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bdc11831a178d862(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BDC11831A178D862,
        GROUP_NAME,
        "count_dotnet_home_users_secret_bdc11831a178d862"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bdc11831a178d862)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bdc11831a178d862)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bdc11831a178d862)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bdc11831a178d862)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bdc11831a178d862)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bdc11831a178d862)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bdc11831a178d862)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bdc11831a178d862)]
    #[bench::space_run(args = (8usize), setup = setup_native_bdc11831a178d862)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bdc11831a178d862)]
    #[bench::alternating(args = (10usize), setup = setup_native_bdc11831a178d862)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bdc11831a178d862)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bdc11831a178d862)]
    fn native_bdc11831a178d862(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bdc11831a178d862"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdc11831a178d862(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDC11831A178D862,
        GROUP_NAME,
        "count_rust_home_users_secret_bdc11831a178d862"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdc11831a178d862)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdc11831a178d862)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdc11831a178d862)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdc11831a178d862)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdc11831a178d862)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdc11831a178d862)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdc11831a178d862)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdc11831a178d862)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdc11831a178d862)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdc11831a178d862)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdc11831a178d862)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdc11831a178d862)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdc11831a178d862)]
    fn rust_bdc11831a178d862(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdc11831a178d862"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdc11831a178d862(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDC11831A178D862,
        GROUP_NAME,
        "count_rust_home_users_secret_bdc11831a178d862"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdc11831a178d862)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdc11831a178d862)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdc11831a178d862)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdc11831a178d862)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdc11831a178d862)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdc11831a178d862)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdc11831a178d862)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdc11831a178d862)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdc11831a178d862)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdc11831a178d862)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdc11831a178d862)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdc11831a178d862)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdc11831a178d862)]
    fn reference_bdc11831a178d862(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdc11831a178d862"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f2ac0fa47bcd2b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F2AC0FA47BCD2B8,
        GROUP_NAME,
        "count_dotnet_s_d_e00_episodetitle_3f2ac0fa47bcd2b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f2ac0fa47bcd2b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f2ac0fa47bcd2b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f2ac0fa47bcd2b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f2ac0fa47bcd2b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f2ac0fa47bcd2b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f2ac0fa47bcd2b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f2ac0fa47bcd2b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f2ac0fa47bcd2b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f2ac0fa47bcd2b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f2ac0fa47bcd2b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f2ac0fa47bcd2b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f2ac0fa47bcd2b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f2ac0fa47bcd2b8)]
    fn native_3f2ac0fa47bcd2b8(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f2ac0fa47bcd2b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f2ac0fa47bcd2b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F2AC0FA47BCD2B8,
        GROUP_NAME,
        "count_rust_s_d_e00_episodetitle_3f2ac0fa47bcd2b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f2ac0fa47bcd2b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f2ac0fa47bcd2b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f2ac0fa47bcd2b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f2ac0fa47bcd2b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f2ac0fa47bcd2b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f2ac0fa47bcd2b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f2ac0fa47bcd2b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f2ac0fa47bcd2b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f2ac0fa47bcd2b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f2ac0fa47bcd2b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f2ac0fa47bcd2b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f2ac0fa47bcd2b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f2ac0fa47bcd2b8)]
    fn rust_3f2ac0fa47bcd2b8(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f2ac0fa47bcd2b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f2ac0fa47bcd2b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F2AC0FA47BCD2B8,
        GROUP_NAME,
        "count_rust_s_d_e00_episodetitle_3f2ac0fa47bcd2b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f2ac0fa47bcd2b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f2ac0fa47bcd2b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f2ac0fa47bcd2b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f2ac0fa47bcd2b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f2ac0fa47bcd2b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f2ac0fa47bcd2b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f2ac0fa47bcd2b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f2ac0fa47bcd2b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f2ac0fa47bcd2b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f2ac0fa47bcd2b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f2ac0fa47bcd2b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f2ac0fa47bcd2b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f2ac0fa47bcd2b8)]
    fn reference_3f2ac0fa47bcd2b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f2ac0fa47bcd2b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc9578b73692fb12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC9578B73692FB12,
        GROUP_NAME,
        "count_dotnet_s_d_special_episodetitle_bc9578b73692fb12"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc9578b73692fb12)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc9578b73692fb12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc9578b73692fb12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc9578b73692fb12)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc9578b73692fb12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc9578b73692fb12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc9578b73692fb12)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc9578b73692fb12)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc9578b73692fb12)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc9578b73692fb12)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc9578b73692fb12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc9578b73692fb12)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc9578b73692fb12)]
    fn native_bc9578b73692fb12(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc9578b73692fb12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc9578b73692fb12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC9578B73692FB12,
        GROUP_NAME,
        "count_rust_s_d_special_episodetitle_bc9578b73692fb12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc9578b73692fb12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc9578b73692fb12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc9578b73692fb12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc9578b73692fb12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc9578b73692fb12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc9578b73692fb12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc9578b73692fb12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc9578b73692fb12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc9578b73692fb12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc9578b73692fb12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc9578b73692fb12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc9578b73692fb12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc9578b73692fb12)]
    fn rust_bc9578b73692fb12(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc9578b73692fb12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc9578b73692fb12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC9578B73692FB12,
        GROUP_NAME,
        "count_rust_s_d_special_episodetitle_bc9578b73692fb12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc9578b73692fb12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc9578b73692fb12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc9578b73692fb12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc9578b73692fb12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc9578b73692fb12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc9578b73692fb12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc9578b73692fb12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc9578b73692fb12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc9578b73692fb12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc9578b73692fb12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc9578b73692fb12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc9578b73692fb12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc9578b73692fb12)]
    fn reference_bc9578b73692fb12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc9578b73692fb12"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae73f3f1ffae2f6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE73F3F1FFAE2F6E,
        GROUP_NAME,
        "count_dotnet_d_jpg_ae73f3f1ffae2f6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae73f3f1ffae2f6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae73f3f1ffae2f6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae73f3f1ffae2f6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae73f3f1ffae2f6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae73f3f1ffae2f6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae73f3f1ffae2f6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae73f3f1ffae2f6e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae73f3f1ffae2f6e)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae73f3f1ffae2f6e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae73f3f1ffae2f6e)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae73f3f1ffae2f6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae73f3f1ffae2f6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae73f3f1ffae2f6e)]
    fn native_ae73f3f1ffae2f6e(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae73f3f1ffae2f6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae73f3f1ffae2f6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AE73F3F1FFAE2F6E, GROUP_NAME, "count_rust_d_jpg_ae73f3f1ffae2f6e")]
    #[bench::empty(args = (0usize), setup = setup_rust_ae73f3f1ffae2f6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae73f3f1ffae2f6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae73f3f1ffae2f6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae73f3f1ffae2f6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae73f3f1ffae2f6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae73f3f1ffae2f6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae73f3f1ffae2f6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae73f3f1ffae2f6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae73f3f1ffae2f6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae73f3f1ffae2f6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae73f3f1ffae2f6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae73f3f1ffae2f6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae73f3f1ffae2f6e)]
    fn rust_ae73f3f1ffae2f6e(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae73f3f1ffae2f6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae73f3f1ffae2f6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE73F3F1FFAE2F6E,
        GROUP_NAME,
        "count_rust_d_jpg_ae73f3f1ffae2f6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae73f3f1ffae2f6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae73f3f1ffae2f6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae73f3f1ffae2f6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae73f3f1ffae2f6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae73f3f1ffae2f6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae73f3f1ffae2f6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae73f3f1ffae2f6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae73f3f1ffae2f6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae73f3f1ffae2f6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae73f3f1ffae2f6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae73f3f1ffae2f6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae73f3f1ffae2f6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae73f3f1ffae2f6e)]
    fn reference_ae73f3f1ffae2f6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae73f3f1ffae2f6e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8057908d7486990e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8057908D7486990E,
        GROUP_NAME,
        "count_dotnet_w_json_yaml_yml_8057908d7486990e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8057908d7486990e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8057908d7486990e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8057908d7486990e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8057908d7486990e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8057908d7486990e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8057908d7486990e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8057908d7486990e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8057908d7486990e)]
    #[bench::space_run(args = (8usize), setup = setup_native_8057908d7486990e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8057908d7486990e)]
    #[bench::alternating(args = (10usize), setup = setup_native_8057908d7486990e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8057908d7486990e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8057908d7486990e)]
    fn native_8057908d7486990e(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8057908d7486990e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8057908d7486990e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8057908D7486990E,
        GROUP_NAME,
        "count_rust_w_json_yaml_yml_8057908d7486990e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8057908d7486990e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8057908d7486990e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8057908d7486990e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8057908d7486990e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8057908d7486990e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8057908d7486990e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8057908d7486990e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8057908d7486990e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8057908d7486990e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8057908d7486990e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8057908d7486990e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8057908d7486990e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8057908d7486990e)]
    fn rust_8057908d7486990e(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8057908d7486990e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8057908d7486990e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8057908D7486990E,
        GROUP_NAME,
        "count_rust_w_json_yaml_yml_8057908d7486990e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8057908d7486990e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8057908d7486990e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8057908d7486990e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8057908d7486990e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8057908d7486990e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8057908d7486990e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8057908d7486990e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8057908d7486990e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8057908d7486990e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8057908d7486990e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8057908d7486990e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8057908d7486990e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8057908d7486990e)]
    fn reference_8057908d7486990e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8057908d7486990e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2eaf3352b5487dbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2EAF3352B5487DBF,
        GROUP_NAME,
        "count_dotnet_p027_p0801_d_2_2eaf3352b5487dbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2eaf3352b5487dbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2eaf3352b5487dbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2eaf3352b5487dbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2eaf3352b5487dbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2eaf3352b5487dbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2eaf3352b5487dbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2eaf3352b5487dbf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2eaf3352b5487dbf)]
    #[bench::space_run(args = (8usize), setup = setup_native_2eaf3352b5487dbf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2eaf3352b5487dbf)]
    #[bench::alternating(args = (10usize), setup = setup_native_2eaf3352b5487dbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2eaf3352b5487dbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2eaf3352b5487dbf)]
    fn native_2eaf3352b5487dbf(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2eaf3352b5487dbf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2eaf3352b5487dbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2EAF3352B5487DBF,
        GROUP_NAME,
        "count_rust_p027_p0801_d_2_2eaf3352b5487dbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2eaf3352b5487dbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2eaf3352b5487dbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2eaf3352b5487dbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2eaf3352b5487dbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2eaf3352b5487dbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2eaf3352b5487dbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2eaf3352b5487dbf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2eaf3352b5487dbf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2eaf3352b5487dbf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2eaf3352b5487dbf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2eaf3352b5487dbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2eaf3352b5487dbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2eaf3352b5487dbf)]
    fn rust_2eaf3352b5487dbf(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2eaf3352b5487dbf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2eaf3352b5487dbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2EAF3352B5487DBF,
        GROUP_NAME,
        "count_rust_p027_p0801_d_2_2eaf3352b5487dbf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2eaf3352b5487dbf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2eaf3352b5487dbf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2eaf3352b5487dbf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2eaf3352b5487dbf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2eaf3352b5487dbf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2eaf3352b5487dbf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2eaf3352b5487dbf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2eaf3352b5487dbf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2eaf3352b5487dbf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2eaf3352b5487dbf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2eaf3352b5487dbf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2eaf3352b5487dbf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2eaf3352b5487dbf)]
    fn reference_2eaf3352b5487dbf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2eaf3352b5487dbf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c734b44848bff3ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C734B44848BFF3CE,
        GROUP_NAME,
        "count_dotnet_t_rss_c734b44848bff3ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c734b44848bff3ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c734b44848bff3ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c734b44848bff3ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c734b44848bff3ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c734b44848bff3ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c734b44848bff3ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c734b44848bff3ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c734b44848bff3ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_c734b44848bff3ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c734b44848bff3ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_c734b44848bff3ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c734b44848bff3ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c734b44848bff3ce)]
    fn native_c734b44848bff3ce(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c734b44848bff3ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c734b44848bff3ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C734B44848BFF3CE, GROUP_NAME, "count_rust_t_rss_c734b44848bff3ce")]
    #[bench::empty(args = (0usize), setup = setup_rust_c734b44848bff3ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c734b44848bff3ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c734b44848bff3ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c734b44848bff3ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c734b44848bff3ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c734b44848bff3ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c734b44848bff3ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c734b44848bff3ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c734b44848bff3ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c734b44848bff3ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c734b44848bff3ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c734b44848bff3ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c734b44848bff3ce)]
    fn rust_c734b44848bff3ce(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c734b44848bff3ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c734b44848bff3ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C734B44848BFF3CE,
        GROUP_NAME,
        "count_rust_t_rss_c734b44848bff3ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c734b44848bff3ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c734b44848bff3ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c734b44848bff3ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c734b44848bff3ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c734b44848bff3ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c734b44848bff3ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c734b44848bff3ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c734b44848bff3ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c734b44848bff3ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c734b44848bff3ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c734b44848bff3ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c734b44848bff3ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c734b44848bff3ce)]
    fn reference_c734b44848bff3ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c734b44848bff3ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80ee8cbda80fbd2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80EE8CBDA80FBD2E,
        GROUP_NAME,
        "count_rust_eadir_thumb_plex_versions_80ee8cbda80fbd2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80ee8cbda80fbd2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80ee8cbda80fbd2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80ee8cbda80fbd2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80ee8cbda80fbd2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80ee8cbda80fbd2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80ee8cbda80fbd2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80ee8cbda80fbd2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80ee8cbda80fbd2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80ee8cbda80fbd2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80ee8cbda80fbd2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80ee8cbda80fbd2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80ee8cbda80fbd2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80ee8cbda80fbd2e)]
    fn rust_80ee8cbda80fbd2e(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80ee8cbda80fbd2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80ee8cbda80fbd2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80EE8CBDA80FBD2E,
        GROUP_NAME,
        "count_rust_eadir_thumb_plex_versions_80ee8cbda80fbd2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80ee8cbda80fbd2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80ee8cbda80fbd2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80ee8cbda80fbd2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80ee8cbda80fbd2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80ee8cbda80fbd2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80ee8cbda80fbd2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80ee8cbda80fbd2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80ee8cbda80fbd2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80ee8cbda80fbd2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80ee8cbda80fbd2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80ee8cbda80fbd2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80ee8cbda80fbd2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80ee8cbda80fbd2e)]
    fn reference_80ee8cbda80fbd2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80ee8cbda80fbd2e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a2f5cbdcc293443(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A2F5CBDCC293443,
        GROUP_NAME,
        "count_dotnet_p_iscyrillic_w_p_1a2f5cbdcc293443"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a2f5cbdcc293443)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a2f5cbdcc293443)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a2f5cbdcc293443)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a2f5cbdcc293443)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a2f5cbdcc293443)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a2f5cbdcc293443)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a2f5cbdcc293443)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a2f5cbdcc293443)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a2f5cbdcc293443)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a2f5cbdcc293443)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a2f5cbdcc293443)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a2f5cbdcc293443)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a2f5cbdcc293443)]
    fn native_1a2f5cbdcc293443(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a2f5cbdcc293443"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a2f5cbdcc293443(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A2F5CBDCC293443,
        GROUP_NAME,
        "count_rust_p_iscyrillic_w_p_1a2f5cbdcc293443"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a2f5cbdcc293443)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a2f5cbdcc293443)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a2f5cbdcc293443)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a2f5cbdcc293443)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a2f5cbdcc293443)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a2f5cbdcc293443)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a2f5cbdcc293443)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a2f5cbdcc293443)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a2f5cbdcc293443)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a2f5cbdcc293443)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a2f5cbdcc293443)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a2f5cbdcc293443)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a2f5cbdcc293443)]
    fn rust_1a2f5cbdcc293443(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a2f5cbdcc293443"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a2f5cbdcc293443(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A2F5CBDCC293443,
        GROUP_NAME,
        "count_rust_p_iscyrillic_w_p_1a2f5cbdcc293443"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a2f5cbdcc293443)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a2f5cbdcc293443)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a2f5cbdcc293443)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a2f5cbdcc293443)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a2f5cbdcc293443)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a2f5cbdcc293443)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a2f5cbdcc293443)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a2f5cbdcc293443)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a2f5cbdcc293443)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a2f5cbdcc293443)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a2f5cbdcc293443)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a2f5cbdcc293443)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a2f5cbdcc293443)]
    fn reference_1a2f5cbdcc293443(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a2f5cbdcc293443"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5f43e7aa12a0e9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5F43E7AA12A0E9B,
        GROUP_NAME,
        "count_dotnet_season_season_d_specials_a5f43e7aa12a0e9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5f43e7aa12a0e9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5f43e7aa12a0e9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5f43e7aa12a0e9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5f43e7aa12a0e9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5f43e7aa12a0e9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5f43e7aa12a0e9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5f43e7aa12a0e9b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5f43e7aa12a0e9b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5f43e7aa12a0e9b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5f43e7aa12a0e9b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5f43e7aa12a0e9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5f43e7aa12a0e9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5f43e7aa12a0e9b)]
    fn native_a5f43e7aa12a0e9b(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5f43e7aa12a0e9b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5f43e7aa12a0e9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5F43E7AA12A0E9B,
        GROUP_NAME,
        "count_rust_season_season_d_specials_a5f43e7aa12a0e9b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5f43e7aa12a0e9b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5f43e7aa12a0e9b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5f43e7aa12a0e9b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5f43e7aa12a0e9b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5f43e7aa12a0e9b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5f43e7aa12a0e9b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5f43e7aa12a0e9b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5f43e7aa12a0e9b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5f43e7aa12a0e9b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5f43e7aa12a0e9b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5f43e7aa12a0e9b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5f43e7aa12a0e9b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5f43e7aa12a0e9b)]
    fn rust_a5f43e7aa12a0e9b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5f43e7aa12a0e9b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5f43e7aa12a0e9b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5F43E7AA12A0E9B,
        GROUP_NAME,
        "count_rust_season_season_d_specials_a5f43e7aa12a0e9b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5f43e7aa12a0e9b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5f43e7aa12a0e9b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5f43e7aa12a0e9b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5f43e7aa12a0e9b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5f43e7aa12a0e9b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5f43e7aa12a0e9b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5f43e7aa12a0e9b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5f43e7aa12a0e9b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5f43e7aa12a0e9b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5f43e7aa12a0e9b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5f43e7aa12a0e9b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5f43e7aa12a0e9b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5f43e7aa12a0e9b)]
    fn reference_a5f43e7aa12a0e9b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5f43e7aa12a0e9b"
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
                criterion::BenchmarkId::new(NATIVE_C112977AE811C804.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c112977ae811c804(regime);
                    bencher.iter(|| native_c112977ae811c804(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C112977AE811C804.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c112977ae811c804(regime);
                    bencher.iter(|| rust_c112977ae811c804(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C112977AE811C804.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c112977ae811c804(regime);
                    bencher.iter(|| reference_c112977ae811c804(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_691B87098677024B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_691b87098677024b(regime);
                    bencher.iter(|| native_691b87098677024b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_691B87098677024B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_691b87098677024b(regime);
                    bencher.iter(|| rust_691b87098677024b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_691B87098677024B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_691b87098677024b(regime);
                    bencher.iter(|| reference_691b87098677024b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6984B9072ABF4776.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6984b9072abf4776(regime);
                    bencher.iter(|| native_6984b9072abf4776(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6984B9072ABF4776.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6984b9072abf4776(regime);
                    bencher.iter(|| rust_6984b9072abf4776(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6984B9072ABF4776.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6984b9072abf4776(regime);
                    bencher.iter(|| reference_6984b9072abf4776(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C30E3CB4C871FA31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c30e3cb4c871fa31(regime);
                    bencher.iter(|| native_c30e3cb4c871fa31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C30E3CB4C871FA31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c30e3cb4c871fa31(regime);
                    bencher.iter(|| rust_c30e3cb4c871fa31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C30E3CB4C871FA31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c30e3cb4c871fa31(regime);
                    bencher.iter(|| reference_c30e3cb4c871fa31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E1477BAF5C40B5DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1477baf5c40b5dc(regime);
                    bencher.iter(|| native_e1477baf5c40b5dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1477BAF5C40B5DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1477baf5c40b5dc(regime);
                    bencher.iter(|| rust_e1477baf5c40b5dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1477BAF5C40B5DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1477baf5c40b5dc(regime);
                    bencher.iter(|| reference_e1477baf5c40b5dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A29FB28969A8B8B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a29fb28969a8b8b8(regime);
                    bencher.iter(|| native_a29fb28969a8b8b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A29FB28969A8B8B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a29fb28969a8b8b8(regime);
                    bencher.iter(|| rust_a29fb28969a8b8b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A29FB28969A8B8B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a29fb28969a8b8b8(regime);
                    bencher.iter(|| reference_a29fb28969a8b8b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_719E0EAD85A87A60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_719e0ead85a87a60(regime);
                    bencher.iter(|| native_719e0ead85a87a60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_719E0EAD85A87A60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_719e0ead85a87a60(regime);
                    bencher.iter(|| rust_719e0ead85a87a60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_719E0EAD85A87A60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_719e0ead85a87a60(regime);
                    bencher.iter(|| reference_719e0ead85a87a60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF8E2AC3DB8A4B8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef8e2ac3db8a4b8a(regime);
                    bencher.iter(|| native_ef8e2ac3db8a4b8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF8E2AC3DB8A4B8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef8e2ac3db8a4b8a(regime);
                    bencher.iter(|| rust_ef8e2ac3db8a4b8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF8E2AC3DB8A4B8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef8e2ac3db8a4b8a(regime);
                    bencher.iter(|| reference_ef8e2ac3db8a4b8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E8448155634A5931.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e8448155634a5931(regime);
                    bencher.iter(|| native_e8448155634a5931(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8448155634A5931.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8448155634a5931(regime);
                    bencher.iter(|| rust_e8448155634a5931(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8448155634A5931.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8448155634a5931(regime);
                    bencher.iter(|| reference_e8448155634a5931(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E40BFF71591B2DC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e40bff71591b2dc0(regime);
                    bencher.iter(|| native_e40bff71591b2dc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E40BFF71591B2DC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e40bff71591b2dc0(regime);
                    bencher.iter(|| rust_e40bff71591b2dc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E40BFF71591B2DC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e40bff71591b2dc0(regime);
                    bencher.iter(|| reference_e40bff71591b2dc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_521AF9EB8B408B10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_521af9eb8b408b10(regime);
                    bencher.iter(|| native_521af9eb8b408b10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_521AF9EB8B408B10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_521af9eb8b408b10(regime);
                    bencher.iter(|| rust_521af9eb8b408b10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_521AF9EB8B408B10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_521af9eb8b408b10(regime);
                    bencher.iter(|| reference_521af9eb8b408b10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D2B41366E5D5CD5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d2b41366e5d5cd5d(regime);
                    bencher.iter(|| native_d2b41366e5d5cd5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2B41366E5D5CD5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2b41366e5d5cd5d(regime);
                    bencher.iter(|| rust_d2b41366e5d5cd5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2B41366E5D5CD5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2b41366e5d5cd5d(regime);
                    bencher.iter(|| reference_d2b41366e5d5cd5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DD347F61FB57BF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3dd347f61fb57bf7(regime);
                    bencher.iter(|| native_3dd347f61fb57bf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DD347F61FB57BF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3dd347f61fb57bf7(regime);
                    bencher.iter(|| rust_3dd347f61fb57bf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DD347F61FB57BF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3dd347f61fb57bf7(regime);
                    bencher.iter(|| reference_3dd347f61fb57bf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43CF82C3D90A1968.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43cf82c3d90a1968(regime);
                    bencher.iter(|| native_43cf82c3d90a1968(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43CF82C3D90A1968.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43cf82c3d90a1968(regime);
                    bencher.iter(|| rust_43cf82c3d90a1968(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43CF82C3D90A1968.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43cf82c3d90a1968(regime);
                    bencher.iter(|| reference_43cf82c3d90a1968(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E87A5471A16F447.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e87a5471a16f447(regime);
                    bencher.iter(|| native_6e87a5471a16f447(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E87A5471A16F447.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e87a5471a16f447(regime);
                    bencher.iter(|| rust_6e87a5471a16f447(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E87A5471A16F447.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e87a5471a16f447(regime);
                    bencher.iter(|| reference_6e87a5471a16f447(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79088155B7A24482.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79088155b7a24482(regime);
                    bencher.iter(|| native_79088155b7a24482(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79088155B7A24482.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79088155b7a24482(regime);
                    bencher.iter(|| rust_79088155b7a24482(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79088155B7A24482.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79088155b7a24482(regime);
                    bencher.iter(|| reference_79088155b7a24482(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5D41DB3CAFDD14A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5d41db3cafdd14a(regime);
                    bencher.iter(|| native_e5d41db3cafdd14a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5D41DB3CAFDD14A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5d41db3cafdd14a(regime);
                    bencher.iter(|| rust_e5d41db3cafdd14a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5D41DB3CAFDD14A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5d41db3cafdd14a(regime);
                    bencher.iter(|| reference_e5d41db3cafdd14a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_444708CAA23B88F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_444708caa23b88f7(regime);
                    bencher.iter(|| native_444708caa23b88f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_444708CAA23B88F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_444708caa23b88f7(regime);
                    bencher.iter(|| rust_444708caa23b88f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_444708CAA23B88F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_444708caa23b88f7(regime);
                    bencher.iter(|| reference_444708caa23b88f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A495B58FE529C730.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a495b58fe529c730(regime);
                    bencher.iter(|| native_a495b58fe529c730(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A495B58FE529C730.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a495b58fe529c730(regime);
                    bencher.iter(|| rust_a495b58fe529c730(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A495B58FE529C730.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a495b58fe529c730(regime);
                    bencher.iter(|| reference_a495b58fe529c730(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5CDD1F04A020DD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5cdd1f04a020dd0(regime);
                    bencher.iter(|| native_a5cdd1f04a020dd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5CDD1F04A020DD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5cdd1f04a020dd0(regime);
                    bencher.iter(|| rust_a5cdd1f04a020dd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5CDD1F04A020DD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5cdd1f04a020dd0(regime);
                    bencher.iter(|| reference_a5cdd1f04a020dd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B07EB170150B03AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b07eb170150b03af(regime);
                    bencher.iter(|| native_b07eb170150b03af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B07EB170150B03AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b07eb170150b03af(regime);
                    bencher.iter(|| rust_b07eb170150b03af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B07EB170150B03AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b07eb170150b03af(regime);
                    bencher.iter(|| reference_b07eb170150b03af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FCE887A1955422AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fce887a1955422ae(regime);
                    bencher.iter(|| native_fce887a1955422ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCE887A1955422AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fce887a1955422ae(regime);
                    bencher.iter(|| rust_fce887a1955422ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCE887A1955422AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fce887a1955422ae(regime);
                    bencher.iter(|| reference_fce887a1955422ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BDC11831A178D862.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bdc11831a178d862(regime);
                    bencher.iter(|| native_bdc11831a178d862(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDC11831A178D862.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdc11831a178d862(regime);
                    bencher.iter(|| rust_bdc11831a178d862(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDC11831A178D862.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdc11831a178d862(regime);
                    bencher.iter(|| reference_bdc11831a178d862(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F2AC0FA47BCD2B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f2ac0fa47bcd2b8(regime);
                    bencher.iter(|| native_3f2ac0fa47bcd2b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F2AC0FA47BCD2B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f2ac0fa47bcd2b8(regime);
                    bencher.iter(|| rust_3f2ac0fa47bcd2b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F2AC0FA47BCD2B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f2ac0fa47bcd2b8(regime);
                    bencher.iter(|| reference_3f2ac0fa47bcd2b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC9578B73692FB12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc9578b73692fb12(regime);
                    bencher.iter(|| native_bc9578b73692fb12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC9578B73692FB12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc9578b73692fb12(regime);
                    bencher.iter(|| rust_bc9578b73692fb12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC9578B73692FB12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc9578b73692fb12(regime);
                    bencher.iter(|| reference_bc9578b73692fb12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE73F3F1FFAE2F6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae73f3f1ffae2f6e(regime);
                    bencher.iter(|| native_ae73f3f1ffae2f6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE73F3F1FFAE2F6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae73f3f1ffae2f6e(regime);
                    bencher.iter(|| rust_ae73f3f1ffae2f6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE73F3F1FFAE2F6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae73f3f1ffae2f6e(regime);
                    bencher.iter(|| reference_ae73f3f1ffae2f6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8057908D7486990E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8057908d7486990e(regime);
                    bencher.iter(|| native_8057908d7486990e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8057908D7486990E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8057908d7486990e(regime);
                    bencher.iter(|| rust_8057908d7486990e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8057908D7486990E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8057908d7486990e(regime);
                    bencher.iter(|| reference_8057908d7486990e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2EAF3352B5487DBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2eaf3352b5487dbf(regime);
                    bencher.iter(|| native_2eaf3352b5487dbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2EAF3352B5487DBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2eaf3352b5487dbf(regime);
                    bencher.iter(|| rust_2eaf3352b5487dbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2EAF3352B5487DBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2eaf3352b5487dbf(regime);
                    bencher.iter(|| reference_2eaf3352b5487dbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C734B44848BFF3CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c734b44848bff3ce(regime);
                    bencher.iter(|| native_c734b44848bff3ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C734B44848BFF3CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c734b44848bff3ce(regime);
                    bencher.iter(|| rust_c734b44848bff3ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C734B44848BFF3CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c734b44848bff3ce(regime);
                    bencher.iter(|| reference_c734b44848bff3ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80EE8CBDA80FBD2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80ee8cbda80fbd2e(regime);
                    bencher.iter(|| rust_80ee8cbda80fbd2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80EE8CBDA80FBD2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80ee8cbda80fbd2e(regime);
                    bencher.iter(|| reference_80ee8cbda80fbd2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A2F5CBDCC293443.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a2f5cbdcc293443(regime);
                    bencher.iter(|| native_1a2f5cbdcc293443(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A2F5CBDCC293443.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a2f5cbdcc293443(regime);
                    bencher.iter(|| rust_1a2f5cbdcc293443(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A2F5CBDCC293443.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a2f5cbdcc293443(regime);
                    bencher.iter(|| reference_1a2f5cbdcc293443(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5F43E7AA12A0E9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5f43e7aa12a0e9b(regime);
                    bencher.iter(|| native_a5f43e7aa12a0e9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5F43E7AA12A0E9B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5f43e7aa12a0e9b(regime);
                    bencher.iter(|| rust_a5f43e7aa12a0e9b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5F43E7AA12A0E9B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5f43e7aa12a0e9b(regime);
                    bencher.iter(|| reference_a5f43e7aa12a0e9b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_C112977AE811C804 , RUST_C112977AE811C804 , REFERENCE_C112977AE811C804 , NATIVE_691B87098677024B , RUST_691B87098677024B , REFERENCE_691B87098677024B , NATIVE_6984B9072ABF4776 , RUST_6984B9072ABF4776 , REFERENCE_6984B9072ABF4776 , NATIVE_C30E3CB4C871FA31 , RUST_C30E3CB4C871FA31 , REFERENCE_C30E3CB4C871FA31 , NATIVE_E1477BAF5C40B5DC , RUST_E1477BAF5C40B5DC , REFERENCE_E1477BAF5C40B5DC , NATIVE_A29FB28969A8B8B8 , RUST_A29FB28969A8B8B8 , REFERENCE_A29FB28969A8B8B8 , NATIVE_719E0EAD85A87A60 , RUST_719E0EAD85A87A60 , REFERENCE_719E0EAD85A87A60 , NATIVE_EF8E2AC3DB8A4B8A , RUST_EF8E2AC3DB8A4B8A , REFERENCE_EF8E2AC3DB8A4B8A , NATIVE_E8448155634A5931 , RUST_E8448155634A5931 , REFERENCE_E8448155634A5931 , NATIVE_E40BFF71591B2DC0 , RUST_E40BFF71591B2DC0 , REFERENCE_E40BFF71591B2DC0 , NATIVE_521AF9EB8B408B10 , RUST_521AF9EB8B408B10 , REFERENCE_521AF9EB8B408B10 , NATIVE_D2B41366E5D5CD5D , RUST_D2B41366E5D5CD5D , REFERENCE_D2B41366E5D5CD5D , NATIVE_3DD347F61FB57BF7 , RUST_3DD347F61FB57BF7 , REFERENCE_3DD347F61FB57BF7 , NATIVE_43CF82C3D90A1968 , RUST_43CF82C3D90A1968 , REFERENCE_43CF82C3D90A1968 , NATIVE_6E87A5471A16F447 , RUST_6E87A5471A16F447 , REFERENCE_6E87A5471A16F447 , NATIVE_79088155B7A24482 , RUST_79088155B7A24482 , REFERENCE_79088155B7A24482 , NATIVE_E5D41DB3CAFDD14A , RUST_E5D41DB3CAFDD14A , REFERENCE_E5D41DB3CAFDD14A , NATIVE_444708CAA23B88F7 , RUST_444708CAA23B88F7 , REFERENCE_444708CAA23B88F7 , NATIVE_A495B58FE529C730 , RUST_A495B58FE529C730 , REFERENCE_A495B58FE529C730 , NATIVE_A5CDD1F04A020DD0 , RUST_A5CDD1F04A020DD0 , REFERENCE_A5CDD1F04A020DD0 , NATIVE_B07EB170150B03AF , RUST_B07EB170150B03AF , REFERENCE_B07EB170150B03AF , NATIVE_FCE887A1955422AE , RUST_FCE887A1955422AE , REFERENCE_FCE887A1955422AE , NATIVE_BDC11831A178D862 , RUST_BDC11831A178D862 , REFERENCE_BDC11831A178D862 , NATIVE_3F2AC0FA47BCD2B8 , RUST_3F2AC0FA47BCD2B8 , REFERENCE_3F2AC0FA47BCD2B8 , NATIVE_BC9578B73692FB12 , RUST_BC9578B73692FB12 , REFERENCE_BC9578B73692FB12 , NATIVE_AE73F3F1FFAE2F6E , RUST_AE73F3F1FFAE2F6E , REFERENCE_AE73F3F1FFAE2F6E , NATIVE_8057908D7486990E , RUST_8057908D7486990E , REFERENCE_8057908D7486990E , NATIVE_2EAF3352B5487DBF , RUST_2EAF3352B5487DBF , REFERENCE_2EAF3352B5487DBF , NATIVE_C734B44848BFF3CE , RUST_C734B44848BFF3CE , REFERENCE_C734B44848BFF3CE , RUST_80EE8CBDA80FBD2E , REFERENCE_80EE8CBDA80FBD2E , NATIVE_1A2F5CBDCC293443 , RUST_1A2F5CBDCC293443 , REFERENCE_1A2F5CBDCC293443 , NATIVE_A5F43E7AA12A0E9B , RUST_A5F43E7AA12A0E9B , REFERENCE_A5F43E7AA12A0E9B] , } , } ,);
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
