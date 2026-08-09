//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_alternation_ascii_anchored_000";
regexity::regex!(
    Native0,
    "((?:\\b|_)(?:IMAX|3D|SDR|HDR|DV)(?:\\b|_))",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "((?:\\b|_)(?:IMAX|3D|SDR|HDR|DV)(?:\\b|_))",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([A-Z])([A-Z]+)($|[A-Z])", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([A-Z])([A-Z]+)($|[A-Z])", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(\\.{1,2}|/|^| )/", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(\\.{1,2}|/|^| )/", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^(/|--)test:ErrorRanges$", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(/|--)test:ErrorRanges$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^(/|--)vserrors$", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^(/|--)vserrors$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(-|--|/)[a-zA-Z]+", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(-|--|/)[a-zA-Z]+", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^(?<type>poster|banner|fanart)\\.(?:png|jpg)",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "^(?<type>poster|banner|fanart)\\.(?:png|jpg)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^(null|Null|NULL|~)$", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(null|Null|NULL|~)$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^(true|True|TRUE|false|False|FALSE)$",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^(true|True|TRUE|false|False|FALSE)$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^(Free|Shared|Basic|Standard|Premium|Isolated)$",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^(Free|Shared|Basic|Standard|Premium|Isolated)$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(?<type>poster|banner|fanart|clearart|discart|keyart|landscape|logo|backdrop|clearlogo)\\.(?:png|jpe?g)",
    dialect = DotNet
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(?<type>poster|banner|fanart|clearart|discart|keyart|landscape|logo|backdrop|clearlogo)\\.(?:png|jpe?g)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^[a-z]{1}$|^[a-z]{1}:$|^[a-z]{1}:\\\\$",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^[a-z]{1}$|^[a-z]{1}:$|^[a-z]{1}:\\\\$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^(global:){0,1}(PID|PSVersionTable|PSEdition|PSHOME|HOST|TRUE|FALSE|NULL)$",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^(global:){0,1}(PID|PSVersionTable|PSEdition|PSHOME|HOST|TRUE|FALSE|NULL)$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^(tt|nm|co|ev|ch|ni)?[0-9]+$", dialect = DotNet);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^(tt|nm|co|ev|ch|ni)?[0-9]+$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^-?(0|[1-9][0-9]*)$", dialect = DotNet);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^-?(0|[1-9][0-9]*)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^#([A-Fa-f0-9]{6}|[A-Fa-f0-9]{3})$",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^#([A-Fa-f0-9]{6}|[A-Fa-f0-9]{3})$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^#([0-9A-Fa-f]{3}|[0-9A-Fa-f]{6})$",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^#([0-9A-Fa-f]{3}|[0-9A-Fa-f]{6})$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^Pipe #[1-9][0-9]* (?:input|stage #[1-9][0-9]*) at line ([1-9][0-9]*)$",
    dialect = DotNet
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^Pipe #[1-9][0-9]* (?:input|stage #[1-9][0-9]*) at line ([1-9][0-9]*)$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "^#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^\\.(_|unmanic|DS_Store$)|^Thumbs\\.db$",
    dialect = DotNet
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^\\.(_|unmanic|DS_Store$)|^Thumbs\\.db$",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\\.(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\\.(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\\.(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\\.(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\\.(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\\.(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "^(?:aux|com[1-9]|con|lpt[1-9]|nul|prn)\\.",
    dialect = DotNet
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "^(?:aux|com[1-9]|con|lpt[1-9]|nul|prn)\\.",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\b(?<rawhd>TrollHD|RawHD|1080i[-_. ]HDTV|Raw[-_. ]HD|MPEG[-_. ]?2)\\b",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\b(?<rawhd>TrollHD|RawHD|1080i[-_. ]HDTV|Raw[-_. ]HD|MPEG[-_. ]?2)\\b",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\b(?:\n                                                                (?<bluray>BluRay|Blu-Ray|HDDVD|BD)|\n                                                                (?<webdl>WEB[-_. ]DL|WEBDL|WebRip|iTunesHD|WebHD)|\n                                                                (?<hdtv>HDTV)|\n                                                                (?<bdrip>BDRip)|\n                                                                (?<brrip>BRRip)|\n                                                                (?<dvd>DVD|DVDRip|NTSC|PAL|xvidvd)|\n                                                                (?<dsr>WS[-_. ]DSR|DSR)|\n                                                                (?<pdtv>PDTV)|\n                                                                (?<sdtv>SDTV)|\n                                                                (?<tvrip>TVRip)\n                                                                )\\b",
    dialect = DotNet
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\b(?:\n                                                                (?<bluray>BluRay|Blu-Ray|HDDVD|BD)|\n                                                                (?<webdl>WEB[-_. ]DL|WEBDL|WebRip|iTunesHD|WebHD)|\n                                                                (?<hdtv>HDTV)|\n                                                                (?<bdrip>BDRip)|\n                                                                (?<brrip>BRRip)|\n                                                                (?<dvd>DVD|DVDRip|NTSC|PAL|xvidvd)|\n                                                                (?<dsr>WS[-_. ]DSR|DSR)|\n                                                                (?<pdtv>PDTV)|\n                                                                (?<sdtv>SDTV)|\n                                                                (?<tvrip>TVRip)\n                                                                )\\b",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\b(?:(?<x264>x264)|(?<h264>h264)|(?<xvidhd>XvidHD)|(?<xvid>Xvid)|(?<divx>divx))\\b",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\b(?:(?<x264>x264)|(?<h264>h264)|(?<xvidhd>XvidHD)|(?<xvid>Xvid)|(?<divx>divx))\\b",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\b(?:(?<q480p>480p|640x480|848x480)|(?<q576p>576p)|(?<q720p>720p|1280x720)|(?<q1080p>1080p|1920x1080))\\b",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\\b(?:(?<q480p>480p|640x480|848x480)|(?<q576p>576p)|(?<q720p>720p|1280x720)|(?<q1080p>1080p|1920x1080))\\b",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\b(?:720p|1080p|2160p|4K)\\b", dialect = DotNet);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\b(?:720p|1080p|2160p|4K)\\b", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\b(?:WEB-DL|BRRip|HDRip|WEBRip|BluRay|Torrent|Download)\\b",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\b(?:WEB-DL|BRRip|HDRip|WEBRip|BluRay|Torrent|Download)\\b",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\.(pem|crt|cer)$", dialect = DotNet);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\.(pem|crt|cer)$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\.(?:json|yaml|yml|csv|txt)$", dialect = DotNet);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\.(?:json|yaml|yml|csv|txt)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(?:^|[-._ ])(p027|p0801)[-._ ]", dialect = DotNet);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(?:^|[-._ ])(p027|p0801)[-._ ]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "(?:\\\\|\\/|^)(?:extras|extrafanart|behind the scenes|deleted scenes|featurettes|interviews|other|scenes|sample[s]?|shorts|trailers)(?:\\\\|\\/)",
    dialect = DotNet
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "(?:\\\\|\\/|^)(?:extras|extrafanart|behind the scenes|deleted scenes|featurettes|interviews|other|scenes|sample[s]?|shorts|trailers)(?:\\\\|\\/)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 560usize,
        id: "7a3bcbf00509f5c5",
        pattern: "((?:\\b|_)(?:IMAX|3D|SDR|HDR|DV)(?:\\b|_))",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
        index: 2362usize,
        id: "d70f6256ed7e5261",
        pattern: "([A-Z])([A-Z]+)($|[A-Z])",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/maui/blob/90afade36f072e82f5918ebaf91427fb42310caa/src/Controls/src/SourceGen/NamingHelpers.cs",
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
        index: 2632usize,
        id: "e1cbc00e0dc97a21",
        pattern: "(\\.{1,2}|/|^| )/",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Compilers/Core/Portable/SourceGeneration/AdditionalSourcesCollection.cs",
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
        index: 8971usize,
        id: "1231924ab6f07741",
        pattern: "^(/|--)test:ErrorRanges$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/fsharp/blob/c251d06dc38db89fa6df30b0b17a233e0ffe403d/src/Compiler/Legacy/LegacyHostedCompilerForTesting.fs",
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
        index: 8972usize,
        id: "7de89d5acdc2e95f",
        pattern: "^(/|--)vserrors$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/fsharp/blob/c251d06dc38db89fa6df30b0b17a233e0ffe403d/src/Compiler/Legacy/LegacyHostedCompilerForTesting.fs",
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
        index: 8836usize,
        id: "d1da2b7105eb21c9",
        pattern: "^(-|--|/)[a-zA-Z]+",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/launcher/Plugins/Microsoft.Plugin.Program/ProgramArgumentParser/InferredProgramArgumentParser.cs",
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
        index: 9454usize,
        id: "19ba969db35e580a",
        pattern: "^(?<type>poster|banner|fanart)\\.(?:png|jpg)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Extras/Metadata/Consumers/Xbmc/XbmcMetadata.cs",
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
        index: 10237usize,
        id: "d0224c4c79f65353",
        pattern: "^(null|Null|NULL|~)$",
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
        index: 10270usize,
        id: "b80e9be9ca4466f9",
        pattern: "^(true|True|TRUE|false|False|FALSE)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.YamlSerialization/Helpers/Regexes.cs",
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
        index: 9555usize,
        id: "f4333e616150249a",
        pattern: "^(Free|Shared|Basic|Standard|Premium|Isolated)$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Websites/Websites/Validations/ValidateServerFarmAttribute.cs",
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
        index: 9455usize,
        id: "5b00587013a57c56",
        pattern: "^(?<type>poster|banner|fanart|clearart|discart|keyart|landscape|logo|backdrop|clearlogo)\\.(?:png|jpe?g)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Extras/Metadata/Consumers/Xbmc/XbmcMetadata.cs",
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
        index: 11654usize,
        id: "2d56358623eb8bd4",
        pattern: "^[a-z]{1}$|^[a-z]{1}:$|^[a-z]{1}:\\\\$",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/Microsoft.PowerShell.Commands.Management/commands/management/ClearRecycleBinCommand.cs",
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
        index: 10151usize,
        id: "2dc0b62db24fe782",
        pattern: "^(global:){0,1}(PID|PSVersionTable|PSEdition|PSHOME|HOST|TRUE|FALSE|NULL)$",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/System.Management.Automation/engine/runtime/Operations/MiscOps.cs",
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
        index: 10273usize,
        id: "26512241935c31d0",
        pattern: "^(tt|nm|co|ev|ch|ni)?[0-9]+$",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/MediaBrowser.Model/Entities/ProviderIdsExtensions.cs",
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
        index: 10336usize,
        id: "6a06a8094807fcaf",
        pattern: "^-?(0|[1-9][0-9]*)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.YamlSerialization/Helpers/Regexes.cs",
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
        index: 8679usize,
        id: "46e34128700e7a5e",
        pattern: "^#([A-Fa-f0-9]{6}|[A-Fa-f0-9]{3})$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Notifications/Pushsafer/PushsaferSettings.cs",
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
        index: 8674usize,
        id: "a52e7a2873fc2070",
        pattern: "^#([0-9A-Fa-f]{3}|[0-9A-Fa-f]{6})$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/AdvancedPaste/AdvancedPaste/Helpers/ClipboardItemHelper.cs",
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
        index: 10826usize,
        id: "4391243f2edebc4c",
        pattern: "^Pipe #[1-9][0-9]* (?:input|stage #[1-9][0-9]*) at line ([1-9][0-9]*)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/fsharp/blob/c251d06dc38db89fa6df30b0b17a233e0ffe403d/src/Compiler/TypedTree/GeneratedNames.fs",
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
        index: 8672usize,
        id: "69eadc24aef63fab",
        pattern: "^#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$",
        engine: ".NET Regex",
        url: "https://github.com/OrchardCMS/OrchardCore/blob/075db7b84a547818e5e1a1749ff0d9a8978ab1d9/src/OrchardCore.Modules/OrchardCore.ContentFields/Settings/TextFieldSettingsDriver.cs",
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
        index: 11778usize,
        id: "bec92f07e1b5168a",
        pattern: "^\\.(_|unmanic|DS_Store$)|^Thumbs\\.db$",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/MediaFiles/DiskScanService.cs",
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
        index: 9070usize,
        id: "66ab320aa415a17d",
        pattern: "^(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\\.(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\\.(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\\.(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/Hosts/HostsUILib/Helpers/ValidationHelper.cs",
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
        index: 9243usize,
        id: "7b02fb0f6c3b9105",
        pattern: "^(?:aux|com[1-9]|con|lpt[1-9]|nul|prn)\\.",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Organizer/FileNameBuilder.cs",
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
        index: 7619usize,
        id: "d30f24e8e7e9f440",
        pattern: "\\b(?<rawhd>TrollHD|RawHD|1080i[-_. ]HDTV|Raw[-_. ]HD|MPEG[-_. ]?2)\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/TvCategoryParser.cs",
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
        index: 7580usize,
        id: "e6c9b15eeae75a18",
        pattern: "\\b(?:\n                                                                (?<bluray>BluRay|Blu-Ray|HDDVD|BD)|\n                                                                (?<webdl>WEB[-_. ]DL|WEBDL|WebRip|iTunesHD|WebHD)|\n                                                                (?<hdtv>HDTV)|\n                                                                (?<bdrip>BDRip)|\n                                                                (?<brrip>BRRip)|\n                                                                (?<dvd>DVD|DVDRip|NTSC|PAL|xvidvd)|\n                                                                (?<dsr>WS[-_. ]DSR|DSR)|\n                                                                (?<pdtv>PDTV)|\n                                                                (?<sdtv>SDTV)|\n                                                                (?<tvrip>TVRip)\n                                                                )\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/TvCategoryParser.cs",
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
        index: 7584usize,
        id: "0a2ecea4c04dd495",
        pattern: "\\b(?:(?<x264>x264)|(?<h264>h264)|(?<xvidhd>XvidHD)|(?<xvid>Xvid)|(?<divx>divx))\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/TvCategoryParser.cs",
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
        index: 7582usize,
        id: "98c1e5fcf9d4c030",
        pattern: "\\b(?:(?<q480p>480p|640x480|848x480)|(?<q576p>576p)|(?<q720p>720p|1280x720)|(?<q1080p>1080p|1920x1080))\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/TvCategoryParser.cs",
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
        index: 7590usize,
        id: "e2362ffa6827b2f5",
        pattern: "\\b(?:720p|1080p|2160p|4K)\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Abstract/PublicBrazilianIndexerBase.cs",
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
        index: 7601usize,
        id: "74db94519ac764e2",
        pattern: "\\b(?:WEB-DL|BRRip|HDRip|WEBRip|BluRay|Torrent|Download)\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Abstract/PublicBrazilianIndexerBase.cs",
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
        index: 6655usize,
        id: "b8c810b9d114d845",
        pattern: "\\.(pem|crt|cer)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/aspnetcore/blob/d013315aeca63d9ade8a0e70f7d28b64582b6346/src/Shared/CertificateGeneration/UnixCertificateManager.cs",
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
        index: 6606usize,
        id: "40f1f18d374fb402",
        pattern: "\\.(?:json|yaml|yml|csv|txt)$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Extensions/OpenApiUrlTreeNodeExtensions.cs",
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
        index: 1045usize,
        id: "41f1f7e538639a6c",
        pattern: "(?:^|[-._ ])(p027|p0801)[-._ ]",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 997usize,
        id: "a129b6110aea1cce",
        pattern: "(?:\\\\|\\/|^)(?:extras|extrafanart|behind the scenes|deleted scenes|featurettes|interviews|other|scenes|sample[s]?|shorts|trailers)(?:\\\\|\\/)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/MediaFiles/DiskScanService.cs",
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
    fn setup_native_7a3bcbf00509f5c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A3BCBF00509F5C5,
        GROUP_NAME,
        "count_dotnet_b_imax_3d_sdr_7a3bcbf00509f5c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a3bcbf00509f5c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a3bcbf00509f5c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a3bcbf00509f5c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a3bcbf00509f5c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a3bcbf00509f5c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a3bcbf00509f5c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a3bcbf00509f5c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a3bcbf00509f5c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a3bcbf00509f5c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a3bcbf00509f5c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a3bcbf00509f5c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a3bcbf00509f5c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a3bcbf00509f5c5)]
    fn native_7a3bcbf00509f5c5(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a3bcbf00509f5c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a3bcbf00509f5c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A3BCBF00509F5C5,
        GROUP_NAME,
        "count_rust_b_imax_3d_sdr_7a3bcbf00509f5c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a3bcbf00509f5c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a3bcbf00509f5c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a3bcbf00509f5c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a3bcbf00509f5c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a3bcbf00509f5c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a3bcbf00509f5c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a3bcbf00509f5c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a3bcbf00509f5c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a3bcbf00509f5c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a3bcbf00509f5c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a3bcbf00509f5c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a3bcbf00509f5c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a3bcbf00509f5c5)]
    fn rust_7a3bcbf00509f5c5(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a3bcbf00509f5c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a3bcbf00509f5c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A3BCBF00509F5C5,
        GROUP_NAME,
        "count_rust_b_imax_3d_sdr_7a3bcbf00509f5c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a3bcbf00509f5c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a3bcbf00509f5c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a3bcbf00509f5c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a3bcbf00509f5c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a3bcbf00509f5c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a3bcbf00509f5c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a3bcbf00509f5c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a3bcbf00509f5c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a3bcbf00509f5c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a3bcbf00509f5c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a3bcbf00509f5c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a3bcbf00509f5c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a3bcbf00509f5c5)]
    fn reference_7a3bcbf00509f5c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a3bcbf00509f5c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d70f6256ed7e5261(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D70F6256ED7E5261,
        GROUP_NAME,
        "count_dotnet_a_z_a_z_d70f6256ed7e5261"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d70f6256ed7e5261)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d70f6256ed7e5261)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d70f6256ed7e5261)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d70f6256ed7e5261)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d70f6256ed7e5261)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d70f6256ed7e5261)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d70f6256ed7e5261)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d70f6256ed7e5261)]
    #[bench::space_run(args = (8usize), setup = setup_native_d70f6256ed7e5261)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d70f6256ed7e5261)]
    #[bench::alternating(args = (10usize), setup = setup_native_d70f6256ed7e5261)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d70f6256ed7e5261)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d70f6256ed7e5261)]
    fn native_d70f6256ed7e5261(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d70f6256ed7e5261"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d70f6256ed7e5261(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D70F6256ED7E5261,
        GROUP_NAME,
        "count_rust_a_z_a_z_d70f6256ed7e5261"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d70f6256ed7e5261)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d70f6256ed7e5261)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d70f6256ed7e5261)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d70f6256ed7e5261)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d70f6256ed7e5261)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d70f6256ed7e5261)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d70f6256ed7e5261)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d70f6256ed7e5261)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d70f6256ed7e5261)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d70f6256ed7e5261)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d70f6256ed7e5261)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d70f6256ed7e5261)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d70f6256ed7e5261)]
    fn rust_d70f6256ed7e5261(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d70f6256ed7e5261"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d70f6256ed7e5261(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D70F6256ED7E5261,
        GROUP_NAME,
        "count_rust_a_z_a_z_d70f6256ed7e5261"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d70f6256ed7e5261)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d70f6256ed7e5261)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d70f6256ed7e5261)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d70f6256ed7e5261)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d70f6256ed7e5261)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d70f6256ed7e5261)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d70f6256ed7e5261)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d70f6256ed7e5261)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d70f6256ed7e5261)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d70f6256ed7e5261)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d70f6256ed7e5261)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d70f6256ed7e5261)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d70f6256ed7e5261)]
    fn reference_d70f6256ed7e5261(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d70f6256ed7e5261"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e1cbc00e0dc97a21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E1CBC00E0DC97A21,
        GROUP_NAME,
        "count_dotnet_1_2_e1cbc00e0dc97a21"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e1cbc00e0dc97a21)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1cbc00e0dc97a21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1cbc00e0dc97a21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1cbc00e0dc97a21)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1cbc00e0dc97a21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1cbc00e0dc97a21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1cbc00e0dc97a21)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1cbc00e0dc97a21)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1cbc00e0dc97a21)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1cbc00e0dc97a21)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1cbc00e0dc97a21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1cbc00e0dc97a21)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1cbc00e0dc97a21)]
    fn native_e1cbc00e0dc97a21(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1cbc00e0dc97a21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1cbc00e0dc97a21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E1CBC00E0DC97A21, GROUP_NAME, "count_rust_1_2_e1cbc00e0dc97a21")]
    #[bench::empty(args = (0usize), setup = setup_rust_e1cbc00e0dc97a21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1cbc00e0dc97a21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1cbc00e0dc97a21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1cbc00e0dc97a21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1cbc00e0dc97a21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1cbc00e0dc97a21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1cbc00e0dc97a21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1cbc00e0dc97a21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1cbc00e0dc97a21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1cbc00e0dc97a21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1cbc00e0dc97a21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1cbc00e0dc97a21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1cbc00e0dc97a21)]
    fn rust_e1cbc00e0dc97a21(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1cbc00e0dc97a21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1cbc00e0dc97a21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1CBC00E0DC97A21,
        GROUP_NAME,
        "count_rust_1_2_e1cbc00e0dc97a21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1cbc00e0dc97a21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1cbc00e0dc97a21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1cbc00e0dc97a21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1cbc00e0dc97a21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1cbc00e0dc97a21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1cbc00e0dc97a21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1cbc00e0dc97a21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1cbc00e0dc97a21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1cbc00e0dc97a21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1cbc00e0dc97a21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1cbc00e0dc97a21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1cbc00e0dc97a21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1cbc00e0dc97a21)]
    fn reference_e1cbc00e0dc97a21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1cbc00e0dc97a21"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1231924ab6f07741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1231924AB6F07741,
        GROUP_NAME,
        "count_dotnet_test_errorranges_1231924ab6f07741"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1231924ab6f07741)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1231924ab6f07741)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1231924ab6f07741)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1231924ab6f07741)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1231924ab6f07741)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1231924ab6f07741)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1231924ab6f07741)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1231924ab6f07741)]
    #[bench::space_run(args = (8usize), setup = setup_native_1231924ab6f07741)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1231924ab6f07741)]
    #[bench::alternating(args = (10usize), setup = setup_native_1231924ab6f07741)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1231924ab6f07741)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1231924ab6f07741)]
    fn native_1231924ab6f07741(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1231924ab6f07741"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1231924ab6f07741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1231924AB6F07741,
        GROUP_NAME,
        "count_rust_test_errorranges_1231924ab6f07741"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1231924ab6f07741)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1231924ab6f07741)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1231924ab6f07741)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1231924ab6f07741)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1231924ab6f07741)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1231924ab6f07741)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1231924ab6f07741)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1231924ab6f07741)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1231924ab6f07741)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1231924ab6f07741)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1231924ab6f07741)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1231924ab6f07741)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1231924ab6f07741)]
    fn rust_1231924ab6f07741(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1231924ab6f07741"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1231924ab6f07741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1231924AB6F07741,
        GROUP_NAME,
        "count_rust_test_errorranges_1231924ab6f07741"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1231924ab6f07741)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1231924ab6f07741)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1231924ab6f07741)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1231924ab6f07741)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1231924ab6f07741)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1231924ab6f07741)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1231924ab6f07741)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1231924ab6f07741)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1231924ab6f07741)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1231924ab6f07741)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1231924ab6f07741)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1231924ab6f07741)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1231924ab6f07741)]
    fn reference_1231924ab6f07741(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1231924ab6f07741"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7de89d5acdc2e95f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7DE89D5ACDC2E95F,
        GROUP_NAME,
        "count_dotnet_vserrors_7de89d5acdc2e95f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7de89d5acdc2e95f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7de89d5acdc2e95f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7de89d5acdc2e95f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7de89d5acdc2e95f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7de89d5acdc2e95f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7de89d5acdc2e95f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7de89d5acdc2e95f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7de89d5acdc2e95f)]
    #[bench::space_run(args = (8usize), setup = setup_native_7de89d5acdc2e95f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7de89d5acdc2e95f)]
    #[bench::alternating(args = (10usize), setup = setup_native_7de89d5acdc2e95f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7de89d5acdc2e95f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7de89d5acdc2e95f)]
    fn native_7de89d5acdc2e95f(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7de89d5acdc2e95f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7de89d5acdc2e95f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DE89D5ACDC2E95F,
        GROUP_NAME,
        "count_rust_vserrors_7de89d5acdc2e95f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7de89d5acdc2e95f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7de89d5acdc2e95f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7de89d5acdc2e95f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7de89d5acdc2e95f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7de89d5acdc2e95f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7de89d5acdc2e95f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7de89d5acdc2e95f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7de89d5acdc2e95f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7de89d5acdc2e95f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7de89d5acdc2e95f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7de89d5acdc2e95f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7de89d5acdc2e95f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7de89d5acdc2e95f)]
    fn rust_7de89d5acdc2e95f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7de89d5acdc2e95f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7de89d5acdc2e95f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DE89D5ACDC2E95F,
        GROUP_NAME,
        "count_rust_vserrors_7de89d5acdc2e95f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7de89d5acdc2e95f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7de89d5acdc2e95f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7de89d5acdc2e95f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7de89d5acdc2e95f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7de89d5acdc2e95f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7de89d5acdc2e95f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7de89d5acdc2e95f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7de89d5acdc2e95f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7de89d5acdc2e95f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7de89d5acdc2e95f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7de89d5acdc2e95f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7de89d5acdc2e95f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7de89d5acdc2e95f)]
    fn reference_7de89d5acdc2e95f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7de89d5acdc2e95f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d1da2b7105eb21c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D1DA2B7105EB21C9,
        GROUP_NAME,
        "count_dotnet_a_za_z_d1da2b7105eb21c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d1da2b7105eb21c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d1da2b7105eb21c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d1da2b7105eb21c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d1da2b7105eb21c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d1da2b7105eb21c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d1da2b7105eb21c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d1da2b7105eb21c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d1da2b7105eb21c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_d1da2b7105eb21c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d1da2b7105eb21c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_d1da2b7105eb21c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d1da2b7105eb21c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d1da2b7105eb21c9)]
    fn native_d1da2b7105eb21c9(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d1da2b7105eb21c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1da2b7105eb21c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1DA2B7105EB21C9,
        GROUP_NAME,
        "count_rust_a_za_z_d1da2b7105eb21c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1da2b7105eb21c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1da2b7105eb21c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1da2b7105eb21c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1da2b7105eb21c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1da2b7105eb21c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1da2b7105eb21c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1da2b7105eb21c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1da2b7105eb21c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1da2b7105eb21c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1da2b7105eb21c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1da2b7105eb21c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1da2b7105eb21c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1da2b7105eb21c9)]
    fn rust_d1da2b7105eb21c9(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1da2b7105eb21c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1da2b7105eb21c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1DA2B7105EB21C9,
        GROUP_NAME,
        "count_rust_a_za_z_d1da2b7105eb21c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1da2b7105eb21c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1da2b7105eb21c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1da2b7105eb21c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1da2b7105eb21c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1da2b7105eb21c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1da2b7105eb21c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1da2b7105eb21c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1da2b7105eb21c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1da2b7105eb21c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1da2b7105eb21c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1da2b7105eb21c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1da2b7105eb21c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1da2b7105eb21c9)]
    fn reference_d1da2b7105eb21c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1da2b7105eb21c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19ba969db35e580a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19BA969DB35E580A,
        GROUP_NAME,
        "count_rust_type_poster_banner_fanart_19ba969db35e580a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19ba969db35e580a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19ba969db35e580a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19ba969db35e580a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19ba969db35e580a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19ba969db35e580a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19ba969db35e580a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19ba969db35e580a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19ba969db35e580a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19ba969db35e580a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19ba969db35e580a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19ba969db35e580a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19ba969db35e580a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19ba969db35e580a)]
    fn rust_19ba969db35e580a(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19ba969db35e580a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19ba969db35e580a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19BA969DB35E580A,
        GROUP_NAME,
        "count_rust_type_poster_banner_fanart_19ba969db35e580a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19ba969db35e580a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19ba969db35e580a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19ba969db35e580a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19ba969db35e580a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19ba969db35e580a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19ba969db35e580a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19ba969db35e580a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19ba969db35e580a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19ba969db35e580a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19ba969db35e580a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19ba969db35e580a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19ba969db35e580a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19ba969db35e580a)]
    fn reference_19ba969db35e580a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19ba969db35e580a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d0224c4c79f65353(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D0224C4C79F65353,
        GROUP_NAME,
        "count_dotnet_null_null_null_d0224c4c79f65353"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d0224c4c79f65353)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d0224c4c79f65353)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d0224c4c79f65353)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d0224c4c79f65353)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d0224c4c79f65353)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d0224c4c79f65353)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d0224c4c79f65353)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d0224c4c79f65353)]
    #[bench::space_run(args = (8usize), setup = setup_native_d0224c4c79f65353)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d0224c4c79f65353)]
    #[bench::alternating(args = (10usize), setup = setup_native_d0224c4c79f65353)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d0224c4c79f65353)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d0224c4c79f65353)]
    fn native_d0224c4c79f65353(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d0224c4c79f65353"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d0224c4c79f65353(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D0224C4C79F65353,
        GROUP_NAME,
        "count_rust_null_null_null_d0224c4c79f65353"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d0224c4c79f65353)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0224c4c79f65353)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0224c4c79f65353)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0224c4c79f65353)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0224c4c79f65353)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0224c4c79f65353)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0224c4c79f65353)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0224c4c79f65353)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0224c4c79f65353)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0224c4c79f65353)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0224c4c79f65353)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0224c4c79f65353)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0224c4c79f65353)]
    fn rust_d0224c4c79f65353(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0224c4c79f65353"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0224c4c79f65353(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0224C4C79F65353,
        GROUP_NAME,
        "count_rust_null_null_null_d0224c4c79f65353"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0224c4c79f65353)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0224c4c79f65353)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0224c4c79f65353)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0224c4c79f65353)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0224c4c79f65353)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0224c4c79f65353)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0224c4c79f65353)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0224c4c79f65353)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0224c4c79f65353)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0224c4c79f65353)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0224c4c79f65353)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0224c4c79f65353)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0224c4c79f65353)]
    fn reference_d0224c4c79f65353(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0224c4c79f65353"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b80e9be9ca4466f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B80E9BE9CA4466F9,
        GROUP_NAME,
        "count_dotnet_true_true_true_false_b80e9be9ca4466f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b80e9be9ca4466f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b80e9be9ca4466f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b80e9be9ca4466f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b80e9be9ca4466f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b80e9be9ca4466f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b80e9be9ca4466f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b80e9be9ca4466f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b80e9be9ca4466f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_b80e9be9ca4466f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b80e9be9ca4466f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_b80e9be9ca4466f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b80e9be9ca4466f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b80e9be9ca4466f9)]
    fn native_b80e9be9ca4466f9(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b80e9be9ca4466f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b80e9be9ca4466f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B80E9BE9CA4466F9,
        GROUP_NAME,
        "count_rust_true_true_true_false_b80e9be9ca4466f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b80e9be9ca4466f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b80e9be9ca4466f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b80e9be9ca4466f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b80e9be9ca4466f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b80e9be9ca4466f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b80e9be9ca4466f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b80e9be9ca4466f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b80e9be9ca4466f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b80e9be9ca4466f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b80e9be9ca4466f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b80e9be9ca4466f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b80e9be9ca4466f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b80e9be9ca4466f9)]
    fn rust_b80e9be9ca4466f9(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b80e9be9ca4466f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b80e9be9ca4466f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B80E9BE9CA4466F9,
        GROUP_NAME,
        "count_rust_true_true_true_false_b80e9be9ca4466f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b80e9be9ca4466f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b80e9be9ca4466f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b80e9be9ca4466f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b80e9be9ca4466f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b80e9be9ca4466f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b80e9be9ca4466f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b80e9be9ca4466f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b80e9be9ca4466f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b80e9be9ca4466f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b80e9be9ca4466f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b80e9be9ca4466f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b80e9be9ca4466f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b80e9be9ca4466f9)]
    fn reference_b80e9be9ca4466f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b80e9be9ca4466f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4333e616150249a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4333E616150249A,
        GROUP_NAME,
        "count_dotnet_free_shared_basic_standard_f4333e616150249a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4333e616150249a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4333e616150249a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4333e616150249a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4333e616150249a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4333e616150249a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4333e616150249a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4333e616150249a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4333e616150249a)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4333e616150249a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4333e616150249a)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4333e616150249a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4333e616150249a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4333e616150249a)]
    fn native_f4333e616150249a(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4333e616150249a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4333e616150249a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4333E616150249A,
        GROUP_NAME,
        "count_rust_free_shared_basic_standard_f4333e616150249a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4333e616150249a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4333e616150249a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4333e616150249a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4333e616150249a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4333e616150249a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4333e616150249a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4333e616150249a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4333e616150249a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4333e616150249a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4333e616150249a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4333e616150249a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4333e616150249a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4333e616150249a)]
    fn rust_f4333e616150249a(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4333e616150249a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4333e616150249a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4333E616150249A,
        GROUP_NAME,
        "count_rust_free_shared_basic_standard_f4333e616150249a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4333e616150249a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4333e616150249a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4333e616150249a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4333e616150249a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4333e616150249a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4333e616150249a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4333e616150249a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4333e616150249a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4333e616150249a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4333e616150249a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4333e616150249a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4333e616150249a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4333e616150249a)]
    fn reference_f4333e616150249a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4333e616150249a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b00587013a57c56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B00587013A57C56,
        GROUP_NAME,
        "count_dotnet_type_poster_banner_fanart_5b00587013a57c56"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b00587013a57c56)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b00587013a57c56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b00587013a57c56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b00587013a57c56)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b00587013a57c56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b00587013a57c56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b00587013a57c56)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b00587013a57c56)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b00587013a57c56)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b00587013a57c56)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b00587013a57c56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b00587013a57c56)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b00587013a57c56)]
    fn native_5b00587013a57c56(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b00587013a57c56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b00587013a57c56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B00587013A57C56,
        GROUP_NAME,
        "count_rust_type_poster_banner_fanart_5b00587013a57c56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b00587013a57c56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b00587013a57c56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b00587013a57c56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b00587013a57c56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b00587013a57c56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b00587013a57c56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b00587013a57c56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b00587013a57c56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b00587013a57c56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b00587013a57c56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b00587013a57c56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b00587013a57c56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b00587013a57c56)]
    fn rust_5b00587013a57c56(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b00587013a57c56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b00587013a57c56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B00587013A57C56,
        GROUP_NAME,
        "count_rust_type_poster_banner_fanart_5b00587013a57c56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b00587013a57c56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b00587013a57c56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b00587013a57c56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b00587013a57c56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b00587013a57c56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b00587013a57c56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b00587013a57c56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b00587013a57c56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b00587013a57c56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b00587013a57c56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b00587013a57c56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b00587013a57c56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b00587013a57c56)]
    fn reference_5b00587013a57c56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b00587013a57c56"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d56358623eb8bd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2D56358623EB8BD4,
        GROUP_NAME,
        "count_dotnet_a_z_1_a_2d56358623eb8bd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2d56358623eb8bd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d56358623eb8bd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d56358623eb8bd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d56358623eb8bd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d56358623eb8bd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d56358623eb8bd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d56358623eb8bd4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d56358623eb8bd4)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d56358623eb8bd4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d56358623eb8bd4)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d56358623eb8bd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d56358623eb8bd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d56358623eb8bd4)]
    fn native_2d56358623eb8bd4(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d56358623eb8bd4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d56358623eb8bd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D56358623EB8BD4,
        GROUP_NAME,
        "count_rust_a_z_1_a_2d56358623eb8bd4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d56358623eb8bd4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d56358623eb8bd4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d56358623eb8bd4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d56358623eb8bd4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d56358623eb8bd4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d56358623eb8bd4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d56358623eb8bd4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d56358623eb8bd4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d56358623eb8bd4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d56358623eb8bd4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d56358623eb8bd4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d56358623eb8bd4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d56358623eb8bd4)]
    fn rust_2d56358623eb8bd4(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d56358623eb8bd4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d56358623eb8bd4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D56358623EB8BD4,
        GROUP_NAME,
        "count_rust_a_z_1_a_2d56358623eb8bd4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d56358623eb8bd4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d56358623eb8bd4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d56358623eb8bd4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d56358623eb8bd4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d56358623eb8bd4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d56358623eb8bd4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d56358623eb8bd4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d56358623eb8bd4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d56358623eb8bd4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d56358623eb8bd4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d56358623eb8bd4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d56358623eb8bd4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d56358623eb8bd4)]
    fn reference_2d56358623eb8bd4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d56358623eb8bd4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2dc0b62db24fe782(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DC0B62DB24FE782,
        GROUP_NAME,
        "count_dotnet_global_0_1_pid_2dc0b62db24fe782"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2dc0b62db24fe782)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2dc0b62db24fe782)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2dc0b62db24fe782)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2dc0b62db24fe782)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2dc0b62db24fe782)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2dc0b62db24fe782)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2dc0b62db24fe782)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2dc0b62db24fe782)]
    #[bench::space_run(args = (8usize), setup = setup_native_2dc0b62db24fe782)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2dc0b62db24fe782)]
    #[bench::alternating(args = (10usize), setup = setup_native_2dc0b62db24fe782)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2dc0b62db24fe782)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2dc0b62db24fe782)]
    fn native_2dc0b62db24fe782(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2dc0b62db24fe782"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2dc0b62db24fe782(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DC0B62DB24FE782,
        GROUP_NAME,
        "count_rust_global_0_1_pid_2dc0b62db24fe782"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2dc0b62db24fe782)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2dc0b62db24fe782)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2dc0b62db24fe782)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2dc0b62db24fe782)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2dc0b62db24fe782)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2dc0b62db24fe782)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2dc0b62db24fe782)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2dc0b62db24fe782)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2dc0b62db24fe782)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2dc0b62db24fe782)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2dc0b62db24fe782)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2dc0b62db24fe782)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2dc0b62db24fe782)]
    fn rust_2dc0b62db24fe782(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2dc0b62db24fe782"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2dc0b62db24fe782(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DC0B62DB24FE782,
        GROUP_NAME,
        "count_rust_global_0_1_pid_2dc0b62db24fe782"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2dc0b62db24fe782)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2dc0b62db24fe782)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2dc0b62db24fe782)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2dc0b62db24fe782)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2dc0b62db24fe782)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2dc0b62db24fe782)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2dc0b62db24fe782)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2dc0b62db24fe782)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2dc0b62db24fe782)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2dc0b62db24fe782)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2dc0b62db24fe782)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2dc0b62db24fe782)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2dc0b62db24fe782)]
    fn reference_2dc0b62db24fe782(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2dc0b62db24fe782"
        );
        std::hint::black_box(result)
    }
    fn setup_native_26512241935c31d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_26512241935C31D0,
        GROUP_NAME,
        "count_dotnet_tt_nm_co_ev_26512241935c31d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_26512241935c31d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_26512241935c31d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_26512241935c31d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_26512241935c31d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_26512241935c31d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_26512241935c31d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_26512241935c31d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_26512241935c31d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_26512241935c31d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_26512241935c31d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_26512241935c31d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_26512241935c31d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_26512241935c31d0)]
    fn native_26512241935c31d0(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_26512241935c31d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26512241935c31d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26512241935C31D0,
        GROUP_NAME,
        "count_rust_tt_nm_co_ev_26512241935c31d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26512241935c31d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26512241935c31d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26512241935c31d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26512241935c31d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26512241935c31d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26512241935c31d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26512241935c31d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26512241935c31d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26512241935c31d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26512241935c31d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26512241935c31d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26512241935c31d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26512241935c31d0)]
    fn rust_26512241935c31d0(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26512241935c31d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26512241935c31d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26512241935C31D0,
        GROUP_NAME,
        "count_rust_tt_nm_co_ev_26512241935c31d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26512241935c31d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26512241935c31d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26512241935c31d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26512241935c31d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26512241935c31d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26512241935c31d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26512241935c31d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26512241935c31d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26512241935c31d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26512241935c31d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26512241935c31d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26512241935c31d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26512241935c31d0)]
    fn reference_26512241935c31d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26512241935c31d0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a06a8094807fcaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A06A8094807FCAF,
        GROUP_NAME,
        "count_dotnet_0_1_9_0_6a06a8094807fcaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a06a8094807fcaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a06a8094807fcaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a06a8094807fcaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a06a8094807fcaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a06a8094807fcaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a06a8094807fcaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a06a8094807fcaf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a06a8094807fcaf)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a06a8094807fcaf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a06a8094807fcaf)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a06a8094807fcaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a06a8094807fcaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a06a8094807fcaf)]
    fn native_6a06a8094807fcaf(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a06a8094807fcaf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a06a8094807fcaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A06A8094807FCAF,
        GROUP_NAME,
        "count_rust_0_1_9_0_6a06a8094807fcaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a06a8094807fcaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a06a8094807fcaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a06a8094807fcaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a06a8094807fcaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a06a8094807fcaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a06a8094807fcaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a06a8094807fcaf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a06a8094807fcaf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a06a8094807fcaf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a06a8094807fcaf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a06a8094807fcaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a06a8094807fcaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a06a8094807fcaf)]
    fn rust_6a06a8094807fcaf(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a06a8094807fcaf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a06a8094807fcaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A06A8094807FCAF,
        GROUP_NAME,
        "count_rust_0_1_9_0_6a06a8094807fcaf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a06a8094807fcaf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a06a8094807fcaf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a06a8094807fcaf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a06a8094807fcaf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a06a8094807fcaf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a06a8094807fcaf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a06a8094807fcaf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a06a8094807fcaf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a06a8094807fcaf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a06a8094807fcaf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a06a8094807fcaf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a06a8094807fcaf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a06a8094807fcaf)]
    fn reference_6a06a8094807fcaf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a06a8094807fcaf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46e34128700e7a5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46E34128700E7A5E,
        GROUP_NAME,
        "count_dotnet_a_fa_f0_9_46e34128700e7a5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46e34128700e7a5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46e34128700e7a5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46e34128700e7a5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46e34128700e7a5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46e34128700e7a5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46e34128700e7a5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46e34128700e7a5e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46e34128700e7a5e)]
    #[bench::space_run(args = (8usize), setup = setup_native_46e34128700e7a5e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46e34128700e7a5e)]
    #[bench::alternating(args = (10usize), setup = setup_native_46e34128700e7a5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46e34128700e7a5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46e34128700e7a5e)]
    fn native_46e34128700e7a5e(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46e34128700e7a5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46e34128700e7a5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46E34128700E7A5E,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_46e34128700e7a5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46e34128700e7a5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46e34128700e7a5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46e34128700e7a5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46e34128700e7a5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46e34128700e7a5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46e34128700e7a5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46e34128700e7a5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46e34128700e7a5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46e34128700e7a5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46e34128700e7a5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46e34128700e7a5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46e34128700e7a5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46e34128700e7a5e)]
    fn rust_46e34128700e7a5e(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46e34128700e7a5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46e34128700e7a5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46E34128700E7A5E,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_46e34128700e7a5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46e34128700e7a5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46e34128700e7a5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46e34128700e7a5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46e34128700e7a5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46e34128700e7a5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46e34128700e7a5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46e34128700e7a5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46e34128700e7a5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46e34128700e7a5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46e34128700e7a5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46e34128700e7a5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46e34128700e7a5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46e34128700e7a5e)]
    fn reference_46e34128700e7a5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46e34128700e7a5e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a52e7a2873fc2070(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A52E7A2873FC2070,
        GROUP_NAME,
        "count_dotnet_0_9a_fa_f_a52e7a2873fc2070"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a52e7a2873fc2070)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a52e7a2873fc2070)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a52e7a2873fc2070)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a52e7a2873fc2070)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a52e7a2873fc2070)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a52e7a2873fc2070)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a52e7a2873fc2070)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a52e7a2873fc2070)]
    #[bench::space_run(args = (8usize), setup = setup_native_a52e7a2873fc2070)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a52e7a2873fc2070)]
    #[bench::alternating(args = (10usize), setup = setup_native_a52e7a2873fc2070)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a52e7a2873fc2070)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a52e7a2873fc2070)]
    fn native_a52e7a2873fc2070(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a52e7a2873fc2070"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a52e7a2873fc2070(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A52E7A2873FC2070,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_a52e7a2873fc2070"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a52e7a2873fc2070)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a52e7a2873fc2070)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a52e7a2873fc2070)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a52e7a2873fc2070)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a52e7a2873fc2070)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a52e7a2873fc2070)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a52e7a2873fc2070)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a52e7a2873fc2070)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a52e7a2873fc2070)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a52e7a2873fc2070)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a52e7a2873fc2070)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a52e7a2873fc2070)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a52e7a2873fc2070)]
    fn rust_a52e7a2873fc2070(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a52e7a2873fc2070"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a52e7a2873fc2070(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A52E7A2873FC2070,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_a52e7a2873fc2070"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a52e7a2873fc2070)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a52e7a2873fc2070)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a52e7a2873fc2070)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a52e7a2873fc2070)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a52e7a2873fc2070)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a52e7a2873fc2070)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a52e7a2873fc2070)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a52e7a2873fc2070)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a52e7a2873fc2070)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a52e7a2873fc2070)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a52e7a2873fc2070)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a52e7a2873fc2070)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a52e7a2873fc2070)]
    fn reference_a52e7a2873fc2070(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a52e7a2873fc2070"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4391243f2edebc4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4391243F2EDEBC4C,
        GROUP_NAME,
        "count_dotnet_pipe_1_9_0_4391243f2edebc4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4391243f2edebc4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4391243f2edebc4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4391243f2edebc4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4391243f2edebc4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4391243f2edebc4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4391243f2edebc4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4391243f2edebc4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4391243f2edebc4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4391243f2edebc4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4391243f2edebc4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4391243f2edebc4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4391243f2edebc4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4391243f2edebc4c)]
    fn native_4391243f2edebc4c(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4391243f2edebc4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4391243f2edebc4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4391243F2EDEBC4C,
        GROUP_NAME,
        "count_rust_pipe_1_9_0_4391243f2edebc4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4391243f2edebc4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4391243f2edebc4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4391243f2edebc4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4391243f2edebc4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4391243f2edebc4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4391243f2edebc4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4391243f2edebc4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4391243f2edebc4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4391243f2edebc4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4391243f2edebc4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4391243f2edebc4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4391243f2edebc4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4391243f2edebc4c)]
    fn rust_4391243f2edebc4c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4391243f2edebc4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4391243f2edebc4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4391243F2EDEBC4C,
        GROUP_NAME,
        "count_rust_pipe_1_9_0_4391243f2edebc4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4391243f2edebc4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4391243f2edebc4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4391243f2edebc4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4391243f2edebc4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4391243f2edebc4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4391243f2edebc4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4391243f2edebc4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4391243f2edebc4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4391243f2edebc4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4391243f2edebc4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4391243f2edebc4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4391243f2edebc4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4391243f2edebc4c)]
    fn reference_4391243f2edebc4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4391243f2edebc4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69eadc24aef63fab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69EADC24AEF63FAB,
        GROUP_NAME,
        "count_dotnet_0_9a_fa_f_69eadc24aef63fab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69eadc24aef63fab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69eadc24aef63fab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69eadc24aef63fab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69eadc24aef63fab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69eadc24aef63fab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69eadc24aef63fab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69eadc24aef63fab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69eadc24aef63fab)]
    #[bench::space_run(args = (8usize), setup = setup_native_69eadc24aef63fab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69eadc24aef63fab)]
    #[bench::alternating(args = (10usize), setup = setup_native_69eadc24aef63fab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69eadc24aef63fab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69eadc24aef63fab)]
    fn native_69eadc24aef63fab(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69eadc24aef63fab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69eadc24aef63fab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69EADC24AEF63FAB,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_69eadc24aef63fab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69eadc24aef63fab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69eadc24aef63fab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69eadc24aef63fab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69eadc24aef63fab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69eadc24aef63fab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69eadc24aef63fab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69eadc24aef63fab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69eadc24aef63fab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69eadc24aef63fab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69eadc24aef63fab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69eadc24aef63fab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69eadc24aef63fab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69eadc24aef63fab)]
    fn rust_69eadc24aef63fab(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69eadc24aef63fab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69eadc24aef63fab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69EADC24AEF63FAB,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_69eadc24aef63fab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69eadc24aef63fab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69eadc24aef63fab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69eadc24aef63fab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69eadc24aef63fab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69eadc24aef63fab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69eadc24aef63fab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69eadc24aef63fab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69eadc24aef63fab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69eadc24aef63fab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69eadc24aef63fab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69eadc24aef63fab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69eadc24aef63fab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69eadc24aef63fab)]
    fn reference_69eadc24aef63fab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69eadc24aef63fab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bec92f07e1b5168a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BEC92F07E1B5168A,
        GROUP_NAME,
        "count_dotnet_unmanic_ds_store_thumbs_bec92f07e1b5168a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bec92f07e1b5168a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bec92f07e1b5168a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bec92f07e1b5168a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bec92f07e1b5168a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bec92f07e1b5168a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bec92f07e1b5168a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bec92f07e1b5168a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bec92f07e1b5168a)]
    #[bench::space_run(args = (8usize), setup = setup_native_bec92f07e1b5168a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bec92f07e1b5168a)]
    #[bench::alternating(args = (10usize), setup = setup_native_bec92f07e1b5168a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bec92f07e1b5168a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bec92f07e1b5168a)]
    fn native_bec92f07e1b5168a(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bec92f07e1b5168a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bec92f07e1b5168a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEC92F07E1B5168A,
        GROUP_NAME,
        "count_rust_unmanic_ds_store_thumbs_bec92f07e1b5168a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bec92f07e1b5168a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bec92f07e1b5168a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bec92f07e1b5168a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bec92f07e1b5168a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bec92f07e1b5168a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bec92f07e1b5168a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bec92f07e1b5168a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bec92f07e1b5168a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bec92f07e1b5168a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bec92f07e1b5168a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bec92f07e1b5168a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bec92f07e1b5168a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bec92f07e1b5168a)]
    fn rust_bec92f07e1b5168a(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bec92f07e1b5168a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bec92f07e1b5168a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEC92F07E1B5168A,
        GROUP_NAME,
        "count_rust_unmanic_ds_store_thumbs_bec92f07e1b5168a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bec92f07e1b5168a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bec92f07e1b5168a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bec92f07e1b5168a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bec92f07e1b5168a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bec92f07e1b5168a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bec92f07e1b5168a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bec92f07e1b5168a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bec92f07e1b5168a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bec92f07e1b5168a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bec92f07e1b5168a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bec92f07e1b5168a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bec92f07e1b5168a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bec92f07e1b5168a)]
    fn reference_bec92f07e1b5168a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bec92f07e1b5168a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_66ab320aa415a17d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66AB320AA415A17D,
        GROUP_NAME,
        "count_dotnet_25_0_5_2_66ab320aa415a17d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66ab320aa415a17d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66ab320aa415a17d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66ab320aa415a17d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66ab320aa415a17d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66ab320aa415a17d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66ab320aa415a17d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66ab320aa415a17d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66ab320aa415a17d)]
    #[bench::space_run(args = (8usize), setup = setup_native_66ab320aa415a17d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66ab320aa415a17d)]
    #[bench::alternating(args = (10usize), setup = setup_native_66ab320aa415a17d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66ab320aa415a17d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66ab320aa415a17d)]
    fn native_66ab320aa415a17d(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66ab320aa415a17d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66ab320aa415a17d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66AB320AA415A17D,
        GROUP_NAME,
        "count_rust_25_0_5_2_66ab320aa415a17d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66ab320aa415a17d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66ab320aa415a17d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66ab320aa415a17d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66ab320aa415a17d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66ab320aa415a17d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66ab320aa415a17d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66ab320aa415a17d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66ab320aa415a17d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66ab320aa415a17d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66ab320aa415a17d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66ab320aa415a17d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66ab320aa415a17d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66ab320aa415a17d)]
    fn rust_66ab320aa415a17d(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66ab320aa415a17d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66ab320aa415a17d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66AB320AA415A17D,
        GROUP_NAME,
        "count_rust_25_0_5_2_66ab320aa415a17d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66ab320aa415a17d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66ab320aa415a17d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66ab320aa415a17d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66ab320aa415a17d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66ab320aa415a17d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66ab320aa415a17d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66ab320aa415a17d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66ab320aa415a17d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66ab320aa415a17d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66ab320aa415a17d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66ab320aa415a17d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66ab320aa415a17d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66ab320aa415a17d)]
    fn reference_66ab320aa415a17d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66ab320aa415a17d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b02fb0f6c3b9105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B02FB0F6C3B9105,
        GROUP_NAME,
        "count_rust_aux_com_1_9_7b02fb0f6c3b9105"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b02fb0f6c3b9105)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b02fb0f6c3b9105)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b02fb0f6c3b9105)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b02fb0f6c3b9105)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b02fb0f6c3b9105)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b02fb0f6c3b9105)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b02fb0f6c3b9105)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b02fb0f6c3b9105)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b02fb0f6c3b9105)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b02fb0f6c3b9105)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b02fb0f6c3b9105)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b02fb0f6c3b9105)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b02fb0f6c3b9105)]
    fn rust_7b02fb0f6c3b9105(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b02fb0f6c3b9105"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b02fb0f6c3b9105(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B02FB0F6C3B9105,
        GROUP_NAME,
        "count_rust_aux_com_1_9_7b02fb0f6c3b9105"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b02fb0f6c3b9105)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b02fb0f6c3b9105)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b02fb0f6c3b9105)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b02fb0f6c3b9105)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b02fb0f6c3b9105)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b02fb0f6c3b9105)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b02fb0f6c3b9105)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b02fb0f6c3b9105)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b02fb0f6c3b9105)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b02fb0f6c3b9105)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b02fb0f6c3b9105)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b02fb0f6c3b9105)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b02fb0f6c3b9105)]
    fn reference_7b02fb0f6c3b9105(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b02fb0f6c3b9105"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d30f24e8e7e9f440(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D30F24E8E7E9F440,
        GROUP_NAME,
        "count_dotnet_b_rawhd_trollhd_rawhd_d30f24e8e7e9f440"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d30f24e8e7e9f440)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d30f24e8e7e9f440)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d30f24e8e7e9f440)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d30f24e8e7e9f440)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d30f24e8e7e9f440)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d30f24e8e7e9f440)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d30f24e8e7e9f440)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d30f24e8e7e9f440)]
    #[bench::space_run(args = (8usize), setup = setup_native_d30f24e8e7e9f440)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d30f24e8e7e9f440)]
    #[bench::alternating(args = (10usize), setup = setup_native_d30f24e8e7e9f440)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d30f24e8e7e9f440)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d30f24e8e7e9f440)]
    fn native_d30f24e8e7e9f440(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d30f24e8e7e9f440"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d30f24e8e7e9f440(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D30F24E8E7E9F440,
        GROUP_NAME,
        "count_rust_b_rawhd_trollhd_rawhd_d30f24e8e7e9f440"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d30f24e8e7e9f440)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d30f24e8e7e9f440)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d30f24e8e7e9f440)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d30f24e8e7e9f440)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d30f24e8e7e9f440)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d30f24e8e7e9f440)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d30f24e8e7e9f440)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d30f24e8e7e9f440)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d30f24e8e7e9f440)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d30f24e8e7e9f440)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d30f24e8e7e9f440)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d30f24e8e7e9f440)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d30f24e8e7e9f440)]
    fn rust_d30f24e8e7e9f440(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d30f24e8e7e9f440"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d30f24e8e7e9f440(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D30F24E8E7E9F440,
        GROUP_NAME,
        "count_rust_b_rawhd_trollhd_rawhd_d30f24e8e7e9f440"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d30f24e8e7e9f440)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d30f24e8e7e9f440)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d30f24e8e7e9f440)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d30f24e8e7e9f440)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d30f24e8e7e9f440)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d30f24e8e7e9f440)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d30f24e8e7e9f440)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d30f24e8e7e9f440)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d30f24e8e7e9f440)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d30f24e8e7e9f440)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d30f24e8e7e9f440)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d30f24e8e7e9f440)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d30f24e8e7e9f440)]
    fn reference_d30f24e8e7e9f440(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d30f24e8e7e9f440"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6c9b15eeae75a18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E6C9B15EEAE75A18,
        GROUP_NAME,
        "count_dotnet_b_bluray_bluray_blu_e6c9b15eeae75a18"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e6c9b15eeae75a18)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6c9b15eeae75a18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6c9b15eeae75a18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6c9b15eeae75a18)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6c9b15eeae75a18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6c9b15eeae75a18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6c9b15eeae75a18)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6c9b15eeae75a18)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6c9b15eeae75a18)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6c9b15eeae75a18)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6c9b15eeae75a18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6c9b15eeae75a18)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6c9b15eeae75a18)]
    fn native_e6c9b15eeae75a18(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6c9b15eeae75a18"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6c9b15eeae75a18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6C9B15EEAE75A18,
        GROUP_NAME,
        "count_rust_b_bluray_bluray_blu_e6c9b15eeae75a18"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6c9b15eeae75a18)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6c9b15eeae75a18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6c9b15eeae75a18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6c9b15eeae75a18)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6c9b15eeae75a18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6c9b15eeae75a18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6c9b15eeae75a18)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6c9b15eeae75a18)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6c9b15eeae75a18)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6c9b15eeae75a18)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6c9b15eeae75a18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6c9b15eeae75a18)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6c9b15eeae75a18)]
    fn rust_e6c9b15eeae75a18(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6c9b15eeae75a18"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6c9b15eeae75a18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6C9B15EEAE75A18,
        GROUP_NAME,
        "count_rust_b_bluray_bluray_blu_e6c9b15eeae75a18"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6c9b15eeae75a18)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6c9b15eeae75a18)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6c9b15eeae75a18)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6c9b15eeae75a18)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6c9b15eeae75a18)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6c9b15eeae75a18)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6c9b15eeae75a18)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6c9b15eeae75a18)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6c9b15eeae75a18)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6c9b15eeae75a18)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6c9b15eeae75a18)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6c9b15eeae75a18)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6c9b15eeae75a18)]
    fn reference_e6c9b15eeae75a18(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6c9b15eeae75a18"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a2ecea4c04dd495(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A2ECEA4C04DD495,
        GROUP_NAME,
        "count_dotnet_b_x264_x264_h264_0a2ecea4c04dd495"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a2ecea4c04dd495)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a2ecea4c04dd495)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a2ecea4c04dd495)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a2ecea4c04dd495)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a2ecea4c04dd495)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a2ecea4c04dd495)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a2ecea4c04dd495)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a2ecea4c04dd495)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a2ecea4c04dd495)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a2ecea4c04dd495)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a2ecea4c04dd495)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a2ecea4c04dd495)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a2ecea4c04dd495)]
    fn native_0a2ecea4c04dd495(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a2ecea4c04dd495"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a2ecea4c04dd495(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0A2ECEA4C04DD495,
        GROUP_NAME,
        "count_rust_b_x264_x264_h264_0a2ecea4c04dd495"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0a2ecea4c04dd495)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a2ecea4c04dd495)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a2ecea4c04dd495)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a2ecea4c04dd495)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a2ecea4c04dd495)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a2ecea4c04dd495)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a2ecea4c04dd495)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a2ecea4c04dd495)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a2ecea4c04dd495)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a2ecea4c04dd495)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a2ecea4c04dd495)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a2ecea4c04dd495)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a2ecea4c04dd495)]
    fn rust_0a2ecea4c04dd495(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a2ecea4c04dd495"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a2ecea4c04dd495(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A2ECEA4C04DD495,
        GROUP_NAME,
        "count_rust_b_x264_x264_h264_0a2ecea4c04dd495"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a2ecea4c04dd495)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a2ecea4c04dd495)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a2ecea4c04dd495)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a2ecea4c04dd495)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a2ecea4c04dd495)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a2ecea4c04dd495)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a2ecea4c04dd495)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a2ecea4c04dd495)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a2ecea4c04dd495)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a2ecea4c04dd495)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a2ecea4c04dd495)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a2ecea4c04dd495)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a2ecea4c04dd495)]
    fn reference_0a2ecea4c04dd495(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a2ecea4c04dd495"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98c1e5fcf9d4c030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98C1E5FCF9D4C030,
        GROUP_NAME,
        "count_dotnet_b_q480p_480p_640x480_98c1e5fcf9d4c030"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98c1e5fcf9d4c030)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98c1e5fcf9d4c030)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98c1e5fcf9d4c030)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98c1e5fcf9d4c030)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98c1e5fcf9d4c030)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98c1e5fcf9d4c030)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98c1e5fcf9d4c030)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98c1e5fcf9d4c030)]
    #[bench::space_run(args = (8usize), setup = setup_native_98c1e5fcf9d4c030)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98c1e5fcf9d4c030)]
    #[bench::alternating(args = (10usize), setup = setup_native_98c1e5fcf9d4c030)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98c1e5fcf9d4c030)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98c1e5fcf9d4c030)]
    fn native_98c1e5fcf9d4c030(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98c1e5fcf9d4c030"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98c1e5fcf9d4c030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98C1E5FCF9D4C030,
        GROUP_NAME,
        "count_rust_b_q480p_480p_640x480_98c1e5fcf9d4c030"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98c1e5fcf9d4c030)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98c1e5fcf9d4c030)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98c1e5fcf9d4c030)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98c1e5fcf9d4c030)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98c1e5fcf9d4c030)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98c1e5fcf9d4c030)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98c1e5fcf9d4c030)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98c1e5fcf9d4c030)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98c1e5fcf9d4c030)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98c1e5fcf9d4c030)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98c1e5fcf9d4c030)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98c1e5fcf9d4c030)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98c1e5fcf9d4c030)]
    fn rust_98c1e5fcf9d4c030(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98c1e5fcf9d4c030"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98c1e5fcf9d4c030(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98C1E5FCF9D4C030,
        GROUP_NAME,
        "count_rust_b_q480p_480p_640x480_98c1e5fcf9d4c030"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98c1e5fcf9d4c030)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98c1e5fcf9d4c030)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98c1e5fcf9d4c030)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98c1e5fcf9d4c030)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98c1e5fcf9d4c030)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98c1e5fcf9d4c030)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98c1e5fcf9d4c030)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98c1e5fcf9d4c030)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98c1e5fcf9d4c030)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98c1e5fcf9d4c030)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98c1e5fcf9d4c030)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98c1e5fcf9d4c030)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98c1e5fcf9d4c030)]
    fn reference_98c1e5fcf9d4c030(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98c1e5fcf9d4c030"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2362ffa6827b2f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2362FFA6827B2F5,
        GROUP_NAME,
        "count_dotnet_b_720p_1080p_2160p_e2362ffa6827b2f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2362ffa6827b2f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2362ffa6827b2f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2362ffa6827b2f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2362ffa6827b2f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2362ffa6827b2f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2362ffa6827b2f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2362ffa6827b2f5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2362ffa6827b2f5)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2362ffa6827b2f5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2362ffa6827b2f5)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2362ffa6827b2f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2362ffa6827b2f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2362ffa6827b2f5)]
    fn native_e2362ffa6827b2f5(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2362ffa6827b2f5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2362ffa6827b2f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2362FFA6827B2F5,
        GROUP_NAME,
        "count_rust_b_720p_1080p_2160p_e2362ffa6827b2f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2362ffa6827b2f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2362ffa6827b2f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2362ffa6827b2f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2362ffa6827b2f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2362ffa6827b2f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2362ffa6827b2f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2362ffa6827b2f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2362ffa6827b2f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2362ffa6827b2f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2362ffa6827b2f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2362ffa6827b2f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2362ffa6827b2f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2362ffa6827b2f5)]
    fn rust_e2362ffa6827b2f5(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2362ffa6827b2f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2362ffa6827b2f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2362FFA6827B2F5,
        GROUP_NAME,
        "count_rust_b_720p_1080p_2160p_e2362ffa6827b2f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2362ffa6827b2f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2362ffa6827b2f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2362ffa6827b2f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2362ffa6827b2f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2362ffa6827b2f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2362ffa6827b2f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2362ffa6827b2f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2362ffa6827b2f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2362ffa6827b2f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2362ffa6827b2f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2362ffa6827b2f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2362ffa6827b2f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2362ffa6827b2f5)]
    fn reference_e2362ffa6827b2f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2362ffa6827b2f5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_74db94519ac764e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_74DB94519AC764E2,
        GROUP_NAME,
        "count_dotnet_b_web_dl_brrip_74db94519ac764e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_74db94519ac764e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_74db94519ac764e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_74db94519ac764e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_74db94519ac764e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_74db94519ac764e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_74db94519ac764e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_74db94519ac764e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_74db94519ac764e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_74db94519ac764e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_74db94519ac764e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_74db94519ac764e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_74db94519ac764e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_74db94519ac764e2)]
    fn native_74db94519ac764e2(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_74db94519ac764e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74db94519ac764e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74DB94519AC764E2,
        GROUP_NAME,
        "count_rust_b_web_dl_brrip_74db94519ac764e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74db94519ac764e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74db94519ac764e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74db94519ac764e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74db94519ac764e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74db94519ac764e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74db94519ac764e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74db94519ac764e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74db94519ac764e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74db94519ac764e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74db94519ac764e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74db94519ac764e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74db94519ac764e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74db94519ac764e2)]
    fn rust_74db94519ac764e2(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74db94519ac764e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74db94519ac764e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74DB94519AC764E2,
        GROUP_NAME,
        "count_rust_b_web_dl_brrip_74db94519ac764e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74db94519ac764e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74db94519ac764e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74db94519ac764e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74db94519ac764e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74db94519ac764e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74db94519ac764e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74db94519ac764e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74db94519ac764e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74db94519ac764e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74db94519ac764e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74db94519ac764e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74db94519ac764e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74db94519ac764e2)]
    fn reference_74db94519ac764e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74db94519ac764e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8c810b9d114d845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8C810B9D114D845,
        GROUP_NAME,
        "count_dotnet_pem_crt_cer_b8c810b9d114d845"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8c810b9d114d845)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8c810b9d114d845)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8c810b9d114d845)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8c810b9d114d845)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8c810b9d114d845)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8c810b9d114d845)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8c810b9d114d845)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8c810b9d114d845)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8c810b9d114d845)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8c810b9d114d845)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8c810b9d114d845)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8c810b9d114d845)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8c810b9d114d845)]
    fn native_b8c810b9d114d845(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8c810b9d114d845"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8c810b9d114d845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8C810B9D114D845,
        GROUP_NAME,
        "count_rust_pem_crt_cer_b8c810b9d114d845"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8c810b9d114d845)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8c810b9d114d845)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8c810b9d114d845)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8c810b9d114d845)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8c810b9d114d845)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8c810b9d114d845)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8c810b9d114d845)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8c810b9d114d845)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8c810b9d114d845)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8c810b9d114d845)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8c810b9d114d845)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8c810b9d114d845)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8c810b9d114d845)]
    fn rust_b8c810b9d114d845(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8c810b9d114d845"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8c810b9d114d845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8C810B9D114D845,
        GROUP_NAME,
        "count_rust_pem_crt_cer_b8c810b9d114d845"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8c810b9d114d845)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8c810b9d114d845)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8c810b9d114d845)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8c810b9d114d845)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8c810b9d114d845)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8c810b9d114d845)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8c810b9d114d845)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8c810b9d114d845)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8c810b9d114d845)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8c810b9d114d845)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8c810b9d114d845)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8c810b9d114d845)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8c810b9d114d845)]
    fn reference_b8c810b9d114d845(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8c810b9d114d845"
        );
        std::hint::black_box(result)
    }
    fn setup_native_40f1f18d374fb402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_40F1F18D374FB402,
        GROUP_NAME,
        "count_dotnet_json_yaml_yml_csv_40f1f18d374fb402"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_40f1f18d374fb402)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_40f1f18d374fb402)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_40f1f18d374fb402)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_40f1f18d374fb402)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_40f1f18d374fb402)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_40f1f18d374fb402)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_40f1f18d374fb402)]
    #[bench::zero_run(args = (7usize), setup = setup_native_40f1f18d374fb402)]
    #[bench::space_run(args = (8usize), setup = setup_native_40f1f18d374fb402)]
    #[bench::newline_run(args = (9usize), setup = setup_native_40f1f18d374fb402)]
    #[bench::alternating(args = (10usize), setup = setup_native_40f1f18d374fb402)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_40f1f18d374fb402)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_40f1f18d374fb402)]
    fn native_40f1f18d374fb402(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_40f1f18d374fb402"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40f1f18d374fb402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40F1F18D374FB402,
        GROUP_NAME,
        "count_rust_json_yaml_yml_csv_40f1f18d374fb402"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40f1f18d374fb402)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40f1f18d374fb402)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40f1f18d374fb402)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40f1f18d374fb402)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40f1f18d374fb402)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40f1f18d374fb402)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40f1f18d374fb402)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40f1f18d374fb402)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40f1f18d374fb402)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40f1f18d374fb402)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40f1f18d374fb402)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40f1f18d374fb402)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40f1f18d374fb402)]
    fn rust_40f1f18d374fb402(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40f1f18d374fb402"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40f1f18d374fb402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40F1F18D374FB402,
        GROUP_NAME,
        "count_rust_json_yaml_yml_csv_40f1f18d374fb402"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40f1f18d374fb402)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40f1f18d374fb402)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40f1f18d374fb402)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40f1f18d374fb402)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40f1f18d374fb402)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40f1f18d374fb402)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40f1f18d374fb402)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40f1f18d374fb402)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40f1f18d374fb402)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40f1f18d374fb402)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40f1f18d374fb402)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40f1f18d374fb402)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40f1f18d374fb402)]
    fn reference_40f1f18d374fb402(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40f1f18d374fb402"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41f1f7e538639a6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41F1F7E538639A6C,
        GROUP_NAME,
        "count_dotnet_p027_p0801_41f1f7e538639a6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41f1f7e538639a6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41f1f7e538639a6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41f1f7e538639a6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41f1f7e538639a6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41f1f7e538639a6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41f1f7e538639a6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41f1f7e538639a6c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41f1f7e538639a6c)]
    #[bench::space_run(args = (8usize), setup = setup_native_41f1f7e538639a6c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41f1f7e538639a6c)]
    #[bench::alternating(args = (10usize), setup = setup_native_41f1f7e538639a6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41f1f7e538639a6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41f1f7e538639a6c)]
    fn native_41f1f7e538639a6c(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41f1f7e538639a6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41f1f7e538639a6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41F1F7E538639A6C,
        GROUP_NAME,
        "count_rust_p027_p0801_41f1f7e538639a6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41f1f7e538639a6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41f1f7e538639a6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41f1f7e538639a6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41f1f7e538639a6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41f1f7e538639a6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41f1f7e538639a6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41f1f7e538639a6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41f1f7e538639a6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41f1f7e538639a6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41f1f7e538639a6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41f1f7e538639a6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41f1f7e538639a6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41f1f7e538639a6c)]
    fn rust_41f1f7e538639a6c(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41f1f7e538639a6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41f1f7e538639a6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41F1F7E538639A6C,
        GROUP_NAME,
        "count_rust_p027_p0801_41f1f7e538639a6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41f1f7e538639a6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41f1f7e538639a6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41f1f7e538639a6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41f1f7e538639a6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41f1f7e538639a6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41f1f7e538639a6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41f1f7e538639a6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41f1f7e538639a6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41f1f7e538639a6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41f1f7e538639a6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41f1f7e538639a6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41f1f7e538639a6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41f1f7e538639a6c)]
    fn reference_41f1f7e538639a6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41f1f7e538639a6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a129b6110aea1cce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A129B6110AEA1CCE,
        GROUP_NAME,
        "count_rust_extras_extrafanart_behind_th_a129b6110aea1cce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a129b6110aea1cce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a129b6110aea1cce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a129b6110aea1cce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a129b6110aea1cce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a129b6110aea1cce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a129b6110aea1cce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a129b6110aea1cce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a129b6110aea1cce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a129b6110aea1cce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a129b6110aea1cce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a129b6110aea1cce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a129b6110aea1cce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a129b6110aea1cce)]
    fn rust_a129b6110aea1cce(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a129b6110aea1cce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a129b6110aea1cce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A129B6110AEA1CCE,
        GROUP_NAME,
        "count_rust_extras_extrafanart_behind_th_a129b6110aea1cce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a129b6110aea1cce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a129b6110aea1cce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a129b6110aea1cce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a129b6110aea1cce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a129b6110aea1cce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a129b6110aea1cce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a129b6110aea1cce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a129b6110aea1cce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a129b6110aea1cce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a129b6110aea1cce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a129b6110aea1cce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a129b6110aea1cce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a129b6110aea1cce)]
    fn reference_a129b6110aea1cce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a129b6110aea1cce"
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
                criterion::BenchmarkId::new(NATIVE_7A3BCBF00509F5C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a3bcbf00509f5c5(regime);
                    bencher.iter(|| native_7a3bcbf00509f5c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A3BCBF00509F5C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a3bcbf00509f5c5(regime);
                    bencher.iter(|| rust_7a3bcbf00509f5c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A3BCBF00509F5C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a3bcbf00509f5c5(regime);
                    bencher.iter(|| reference_7a3bcbf00509f5c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D70F6256ED7E5261.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d70f6256ed7e5261(regime);
                    bencher.iter(|| native_d70f6256ed7e5261(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D70F6256ED7E5261.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d70f6256ed7e5261(regime);
                    bencher.iter(|| rust_d70f6256ed7e5261(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D70F6256ED7E5261.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d70f6256ed7e5261(regime);
                    bencher.iter(|| reference_d70f6256ed7e5261(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E1CBC00E0DC97A21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1cbc00e0dc97a21(regime);
                    bencher.iter(|| native_e1cbc00e0dc97a21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1CBC00E0DC97A21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1cbc00e0dc97a21(regime);
                    bencher.iter(|| rust_e1cbc00e0dc97a21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1CBC00E0DC97A21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1cbc00e0dc97a21(regime);
                    bencher.iter(|| reference_e1cbc00e0dc97a21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1231924AB6F07741.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1231924ab6f07741(regime);
                    bencher.iter(|| native_1231924ab6f07741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1231924AB6F07741.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1231924ab6f07741(regime);
                    bencher.iter(|| rust_1231924ab6f07741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1231924AB6F07741.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1231924ab6f07741(regime);
                    bencher.iter(|| reference_1231924ab6f07741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7DE89D5ACDC2E95F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7de89d5acdc2e95f(regime);
                    bencher.iter(|| native_7de89d5acdc2e95f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DE89D5ACDC2E95F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7de89d5acdc2e95f(regime);
                    bencher.iter(|| rust_7de89d5acdc2e95f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DE89D5ACDC2E95F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7de89d5acdc2e95f(regime);
                    bencher.iter(|| reference_7de89d5acdc2e95f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D1DA2B7105EB21C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d1da2b7105eb21c9(regime);
                    bencher.iter(|| native_d1da2b7105eb21c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1DA2B7105EB21C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1da2b7105eb21c9(regime);
                    bencher.iter(|| rust_d1da2b7105eb21c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1DA2B7105EB21C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1da2b7105eb21c9(regime);
                    bencher.iter(|| reference_d1da2b7105eb21c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19BA969DB35E580A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19ba969db35e580a(regime);
                    bencher.iter(|| rust_19ba969db35e580a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19BA969DB35E580A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19ba969db35e580a(regime);
                    bencher.iter(|| reference_19ba969db35e580a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D0224C4C79F65353.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d0224c4c79f65353(regime);
                    bencher.iter(|| native_d0224c4c79f65353(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D0224C4C79F65353.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0224c4c79f65353(regime);
                    bencher.iter(|| rust_d0224c4c79f65353(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0224C4C79F65353.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0224c4c79f65353(regime);
                    bencher.iter(|| reference_d0224c4c79f65353(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B80E9BE9CA4466F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b80e9be9ca4466f9(regime);
                    bencher.iter(|| native_b80e9be9ca4466f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B80E9BE9CA4466F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b80e9be9ca4466f9(regime);
                    bencher.iter(|| rust_b80e9be9ca4466f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B80E9BE9CA4466F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b80e9be9ca4466f9(regime);
                    bencher.iter(|| reference_b80e9be9ca4466f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4333E616150249A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4333e616150249a(regime);
                    bencher.iter(|| native_f4333e616150249a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4333E616150249A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4333e616150249a(regime);
                    bencher.iter(|| rust_f4333e616150249a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4333E616150249A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4333e616150249a(regime);
                    bencher.iter(|| reference_f4333e616150249a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B00587013A57C56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b00587013a57c56(regime);
                    bencher.iter(|| native_5b00587013a57c56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B00587013A57C56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b00587013a57c56(regime);
                    bencher.iter(|| rust_5b00587013a57c56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B00587013A57C56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b00587013a57c56(regime);
                    bencher.iter(|| reference_5b00587013a57c56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D56358623EB8BD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d56358623eb8bd4(regime);
                    bencher.iter(|| native_2d56358623eb8bd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D56358623EB8BD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d56358623eb8bd4(regime);
                    bencher.iter(|| rust_2d56358623eb8bd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D56358623EB8BD4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d56358623eb8bd4(regime);
                    bencher.iter(|| reference_2d56358623eb8bd4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DC0B62DB24FE782.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2dc0b62db24fe782(regime);
                    bencher.iter(|| native_2dc0b62db24fe782(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DC0B62DB24FE782.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2dc0b62db24fe782(regime);
                    bencher.iter(|| rust_2dc0b62db24fe782(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DC0B62DB24FE782.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2dc0b62db24fe782(regime);
                    bencher.iter(|| reference_2dc0b62db24fe782(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_26512241935C31D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_26512241935c31d0(regime);
                    bencher.iter(|| native_26512241935c31d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26512241935C31D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26512241935c31d0(regime);
                    bencher.iter(|| rust_26512241935c31d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26512241935C31D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26512241935c31d0(regime);
                    bencher.iter(|| reference_26512241935c31d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A06A8094807FCAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a06a8094807fcaf(regime);
                    bencher.iter(|| native_6a06a8094807fcaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A06A8094807FCAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a06a8094807fcaf(regime);
                    bencher.iter(|| rust_6a06a8094807fcaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A06A8094807FCAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a06a8094807fcaf(regime);
                    bencher.iter(|| reference_6a06a8094807fcaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46E34128700E7A5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46e34128700e7a5e(regime);
                    bencher.iter(|| native_46e34128700e7a5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46E34128700E7A5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46e34128700e7a5e(regime);
                    bencher.iter(|| rust_46e34128700e7a5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46E34128700E7A5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46e34128700e7a5e(regime);
                    bencher.iter(|| reference_46e34128700e7a5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A52E7A2873FC2070.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a52e7a2873fc2070(regime);
                    bencher.iter(|| native_a52e7a2873fc2070(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A52E7A2873FC2070.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a52e7a2873fc2070(regime);
                    bencher.iter(|| rust_a52e7a2873fc2070(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A52E7A2873FC2070.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a52e7a2873fc2070(regime);
                    bencher.iter(|| reference_a52e7a2873fc2070(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4391243F2EDEBC4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4391243f2edebc4c(regime);
                    bencher.iter(|| native_4391243f2edebc4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4391243F2EDEBC4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4391243f2edebc4c(regime);
                    bencher.iter(|| rust_4391243f2edebc4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4391243F2EDEBC4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4391243f2edebc4c(regime);
                    bencher.iter(|| reference_4391243f2edebc4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69EADC24AEF63FAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69eadc24aef63fab(regime);
                    bencher.iter(|| native_69eadc24aef63fab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69EADC24AEF63FAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69eadc24aef63fab(regime);
                    bencher.iter(|| rust_69eadc24aef63fab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69EADC24AEF63FAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69eadc24aef63fab(regime);
                    bencher.iter(|| reference_69eadc24aef63fab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BEC92F07E1B5168A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bec92f07e1b5168a(regime);
                    bencher.iter(|| native_bec92f07e1b5168a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEC92F07E1B5168A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bec92f07e1b5168a(regime);
                    bencher.iter(|| rust_bec92f07e1b5168a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEC92F07E1B5168A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bec92f07e1b5168a(regime);
                    bencher.iter(|| reference_bec92f07e1b5168a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_66AB320AA415A17D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66ab320aa415a17d(regime);
                    bencher.iter(|| native_66ab320aa415a17d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66AB320AA415A17D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66ab320aa415a17d(regime);
                    bencher.iter(|| rust_66ab320aa415a17d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66AB320AA415A17D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66ab320aa415a17d(regime);
                    bencher.iter(|| reference_66ab320aa415a17d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B02FB0F6C3B9105.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b02fb0f6c3b9105(regime);
                    bencher.iter(|| rust_7b02fb0f6c3b9105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B02FB0F6C3B9105.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b02fb0f6c3b9105(regime);
                    bencher.iter(|| reference_7b02fb0f6c3b9105(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D30F24E8E7E9F440.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d30f24e8e7e9f440(regime);
                    bencher.iter(|| native_d30f24e8e7e9f440(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D30F24E8E7E9F440.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d30f24e8e7e9f440(regime);
                    bencher.iter(|| rust_d30f24e8e7e9f440(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D30F24E8E7E9F440.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d30f24e8e7e9f440(regime);
                    bencher.iter(|| reference_d30f24e8e7e9f440(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6C9B15EEAE75A18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6c9b15eeae75a18(regime);
                    bencher.iter(|| native_e6c9b15eeae75a18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6C9B15EEAE75A18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6c9b15eeae75a18(regime);
                    bencher.iter(|| rust_e6c9b15eeae75a18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6C9B15EEAE75A18.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6c9b15eeae75a18(regime);
                    bencher.iter(|| reference_e6c9b15eeae75a18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A2ECEA4C04DD495.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a2ecea4c04dd495(regime);
                    bencher.iter(|| native_0a2ecea4c04dd495(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A2ECEA4C04DD495.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a2ecea4c04dd495(regime);
                    bencher.iter(|| rust_0a2ecea4c04dd495(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A2ECEA4C04DD495.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a2ecea4c04dd495(regime);
                    bencher.iter(|| reference_0a2ecea4c04dd495(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98C1E5FCF9D4C030.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98c1e5fcf9d4c030(regime);
                    bencher.iter(|| native_98c1e5fcf9d4c030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98C1E5FCF9D4C030.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98c1e5fcf9d4c030(regime);
                    bencher.iter(|| rust_98c1e5fcf9d4c030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98C1E5FCF9D4C030.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98c1e5fcf9d4c030(regime);
                    bencher.iter(|| reference_98c1e5fcf9d4c030(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2362FFA6827B2F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2362ffa6827b2f5(regime);
                    bencher.iter(|| native_e2362ffa6827b2f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2362FFA6827B2F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2362ffa6827b2f5(regime);
                    bencher.iter(|| rust_e2362ffa6827b2f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2362FFA6827B2F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2362ffa6827b2f5(regime);
                    bencher.iter(|| reference_e2362ffa6827b2f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_74DB94519AC764E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_74db94519ac764e2(regime);
                    bencher.iter(|| native_74db94519ac764e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74DB94519AC764E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74db94519ac764e2(regime);
                    bencher.iter(|| rust_74db94519ac764e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74DB94519AC764E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74db94519ac764e2(regime);
                    bencher.iter(|| reference_74db94519ac764e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8C810B9D114D845.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8c810b9d114d845(regime);
                    bencher.iter(|| native_b8c810b9d114d845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8C810B9D114D845.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8c810b9d114d845(regime);
                    bencher.iter(|| rust_b8c810b9d114d845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8C810B9D114D845.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8c810b9d114d845(regime);
                    bencher.iter(|| reference_b8c810b9d114d845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_40F1F18D374FB402.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_40f1f18d374fb402(regime);
                    bencher.iter(|| native_40f1f18d374fb402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40F1F18D374FB402.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40f1f18d374fb402(regime);
                    bencher.iter(|| rust_40f1f18d374fb402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40F1F18D374FB402.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40f1f18d374fb402(regime);
                    bencher.iter(|| reference_40f1f18d374fb402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41F1F7E538639A6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41f1f7e538639a6c(regime);
                    bencher.iter(|| native_41f1f7e538639a6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41F1F7E538639A6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41f1f7e538639a6c(regime);
                    bencher.iter(|| rust_41f1f7e538639a6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41F1F7E538639A6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41f1f7e538639a6c(regime);
                    bencher.iter(|| reference_41f1f7e538639a6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A129B6110AEA1CCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a129b6110aea1cce(regime);
                    bencher.iter(|| rust_a129b6110aea1cce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A129B6110AEA1CCE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a129b6110aea1cce(regime);
                    bencher.iter(|| reference_a129b6110aea1cce(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_7A3BCBF00509F5C5 , RUST_7A3BCBF00509F5C5 , REFERENCE_7A3BCBF00509F5C5 , NATIVE_D70F6256ED7E5261 , RUST_D70F6256ED7E5261 , REFERENCE_D70F6256ED7E5261 , NATIVE_E1CBC00E0DC97A21 , RUST_E1CBC00E0DC97A21 , REFERENCE_E1CBC00E0DC97A21 , NATIVE_1231924AB6F07741 , RUST_1231924AB6F07741 , REFERENCE_1231924AB6F07741 , NATIVE_7DE89D5ACDC2E95F , RUST_7DE89D5ACDC2E95F , REFERENCE_7DE89D5ACDC2E95F , NATIVE_D1DA2B7105EB21C9 , RUST_D1DA2B7105EB21C9 , REFERENCE_D1DA2B7105EB21C9 , RUST_19BA969DB35E580A , REFERENCE_19BA969DB35E580A , NATIVE_D0224C4C79F65353 , RUST_D0224C4C79F65353 , REFERENCE_D0224C4C79F65353 , NATIVE_B80E9BE9CA4466F9 , RUST_B80E9BE9CA4466F9 , REFERENCE_B80E9BE9CA4466F9 , NATIVE_F4333E616150249A , RUST_F4333E616150249A , REFERENCE_F4333E616150249A , NATIVE_5B00587013A57C56 , RUST_5B00587013A57C56 , REFERENCE_5B00587013A57C56 , NATIVE_2D56358623EB8BD4 , RUST_2D56358623EB8BD4 , REFERENCE_2D56358623EB8BD4 , NATIVE_2DC0B62DB24FE782 , RUST_2DC0B62DB24FE782 , REFERENCE_2DC0B62DB24FE782 , NATIVE_26512241935C31D0 , RUST_26512241935C31D0 , REFERENCE_26512241935C31D0 , NATIVE_6A06A8094807FCAF , RUST_6A06A8094807FCAF , REFERENCE_6A06A8094807FCAF , NATIVE_46E34128700E7A5E , RUST_46E34128700E7A5E , REFERENCE_46E34128700E7A5E , NATIVE_A52E7A2873FC2070 , RUST_A52E7A2873FC2070 , REFERENCE_A52E7A2873FC2070 , NATIVE_4391243F2EDEBC4C , RUST_4391243F2EDEBC4C , REFERENCE_4391243F2EDEBC4C , NATIVE_69EADC24AEF63FAB , RUST_69EADC24AEF63FAB , REFERENCE_69EADC24AEF63FAB , NATIVE_BEC92F07E1B5168A , RUST_BEC92F07E1B5168A , REFERENCE_BEC92F07E1B5168A , NATIVE_66AB320AA415A17D , RUST_66AB320AA415A17D , REFERENCE_66AB320AA415A17D , RUST_7B02FB0F6C3B9105 , REFERENCE_7B02FB0F6C3B9105 , NATIVE_D30F24E8E7E9F440 , RUST_D30F24E8E7E9F440 , REFERENCE_D30F24E8E7E9F440 , NATIVE_E6C9B15EEAE75A18 , RUST_E6C9B15EEAE75A18 , REFERENCE_E6C9B15EEAE75A18 , NATIVE_0A2ECEA4C04DD495 , RUST_0A2ECEA4C04DD495 , REFERENCE_0A2ECEA4C04DD495 , NATIVE_98C1E5FCF9D4C030 , RUST_98C1E5FCF9D4C030 , REFERENCE_98C1E5FCF9D4C030 , NATIVE_E2362FFA6827B2F5 , RUST_E2362FFA6827B2F5 , REFERENCE_E2362FFA6827B2F5 , NATIVE_74DB94519AC764E2 , RUST_74DB94519AC764E2 , REFERENCE_74DB94519AC764E2 , NATIVE_B8C810B9D114D845 , RUST_B8C810B9D114D845 , REFERENCE_B8C810B9D114D845 , NATIVE_40F1F18D374FB402 , RUST_40F1F18D374FB402 , REFERENCE_40F1F18D374FB402 , NATIVE_41F1F7E538639A6C , RUST_41F1F7E538639A6C , REFERENCE_41F1F7E538639A6C , RUST_A129B6110AEA1CCE , REFERENCE_A129B6110AEA1CCE] , } , } ,);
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
