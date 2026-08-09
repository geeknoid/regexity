//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_repeat_unicode_anchored_004";
regexity::regex!(Native0, "\\b[\\w']*\\b", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\b[\\w']*\\b", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\bE(\\d{2,4}[A-Za-z]?)$", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\bE(\\d{2,4}[A-Za-z]?)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\bimdb\\.com/title/(tt\\d{7,})\\b",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\bimdb\\.com/title/(tt\\d{7,})\\b", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\bthis\\.(\\w+)", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\bthis\\.(\\w+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\bEpisode (\\d+)\\b", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\bEpisode (\\d+)\\b", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\bthemoviedb\\.org/movie/(\\d+)\\b",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\bthemoviedb\\.org/movie/(\\d+)\\b", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\bSeason (\\d+)\\b", dialect = DotNet);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\bSeason (\\d+)\\b", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\bS(\\d{2,4})$", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\bS(\\d{2,4})$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\bS(\\d{2,4})E(\\d{2,4}[A-Za-z]?)$",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\bS(\\d{2,4})E(\\d{2,4}[A-Za-z]?)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\bPart\\s+\\d+\\b", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\bPart\\s+\\d+\\b", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\bsign\\s*\\(", dialect = DotNet);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\bsign\\s*\\(", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\B``\\d+", dialect = DotNet);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\B``\\d+", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[+-]\\d{2}:\\d{2}$", dialect = DotNet);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[+-]\\d{2}:\\d{2}$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\w+[+-]?\\d+.*$", dialect = DotNet);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\w+[+-]?\\d+.*$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "@?using ([^;]+);?$", dialect = DotNet);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "@?using ([^;]+);?$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "-?id\\d?}?$", dialect = DotNet);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "-?id\\d?}?$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\W\\d+$", dialect = DotNet);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\W\\d+$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\s[A-Z]{2,4}$", dialect = DotNet);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\s[A-Z]{2,4}$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\W(\\dx)?\\d?\\d$", dialect = DotNet);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\W(\\dx)?\\d?\\d$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "File Size: (.+?)s?$", dialect = DotNet);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "File Size: (.+?)s?$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "Category: (.+)$", dialect = DotNet);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "Category: (.+)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "/embed/([^/]+)$", dialect = DotNet);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "/embed/([^/]+)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\((?<size>\\d+)\\)\\s*:(?<seeders>\\d+) \\/ :(?<leechers>\\d+)$",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\((?<size>\\d+)\\)\\s*:(?<seeders>\\d+) \\/ :(?<leechers>\\d+)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\[(\\d{4})\\]$", dialect = DotNet);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\[(\\d{4})\\]$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "Now listening on: (?<url>.*)\\s*$",
    dialect = DotNet
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "Now listening on: (?<url>.*)\\s*$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "Login to the dashboard at (?<url>.*)\\s*$",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "Login to the dashboard at (?<url>.*)\\s*$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "/documents/(?<documentIndex>\\d*)/sentences/(?<sentenceIndex>\\d*)/assessments/(?<assessmentIndex>\\d*)$",
    dialect = DotNet
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "/documents/(?<documentIndex>\\d*)/sentences/(?<sentenceIndex>\\d*)/assessments/(?<assessmentIndex>\\d*)$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\n                ^                                           # Beginning of line\n                (?<LINE>[0-9]*)                             # Match any number.\n                ,                                           # Comma\n                (?<COLUMN>[0-9]*)                           # Match any number.\n                ,                                           # Comma\n                (?<ENDLINE>[0-9]*)                          # Match any number.\n                ,                                           # Comma\n                (?<ENDCOLUMN>[0-9]*)                        # Match any number.\n                $                                           # End-of-line",
    dialect = DotNet
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\n                ^                                           # Beginning of line\n                (?<LINE>[0-9]*)                             # Match any number.\n                ,                                           # Comma\n                (?<COLUMN>[0-9]*)                           # Match any number.\n                ,                                           # Comma\n                (?<ENDLINE>[0-9]*)                          # Match any number.\n                ,                                           # Comma\n                (?<ENDCOLUMN>[0-9]*)                        # Match any number.\n                $                                           # End-of-line",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\n                ^                                           # Beginning of line\n                (?<LINE>[0-9]*)                             # Match any number.\n                ,                                           # Comma\n                (?<COLUMN>[0-9]*)                           # Match any number.\n                -                                           # Dash\n                (?<ENDCOLUMN>[0-9]*)                        # Match any number.\n                $                                           # End-of-line",
    dialect = DotNet
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\n                ^                                           # Beginning of line\n                (?<LINE>[0-9]*)                             # Match any number.\n                ,                                           # Comma\n                (?<COLUMN>[0-9]*)                           # Match any number.\n                -                                           # Dash\n                (?<ENDCOLUMN>[0-9]*)                        # Match any number.\n                $                                           # End-of-line",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\n                ^                                           # Beginning of line\n                (?<LINE>[0-9]*)                             # Match any number.\n                -                                           # Dash\n                (?<ENDLINE>[0-9]*)                          # Match any number.\n                $                                           # End-of-line",
    dialect = DotNet
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\n                ^                                           # Beginning of line\n                (?<LINE>[0-9]*)                             # Match any number.\n                -                                           # Dash\n                (?<ENDLINE>[0-9]*)                          # Match any number.\n                $                                           # End-of-line",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\n                ^                                           # Beginning of line\n                (?<LINE>[0-9]*)                             # Match any number.\n                ,                                           # Comma\n                (?<COLUMN>[0-9]*)                           # Match any number.\n                $                                           # End-of-line",
    dialect = DotNet
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\n                ^                                           # Beginning of line\n                (?<LINE>[0-9]*)                             # Match any number.\n                ,                                           # Comma\n                (?<COLUMN>[0-9]*)                           # Match any number.\n                $                                           # End-of-line",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\n                ^                                           # Beginning of line\n                (?<LINE>[0-9]*)                             # Match any number.\n                $                                           # End-of-line",
    dialect = DotNet
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\n                ^                                           # Beginning of line\n                (?<LINE>[0-9]*)                             # Match any number.\n                $                                           # End-of-line",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7832usize,
        id: "a5abedb3ec3b7de3",
        pattern: "\\b[\\w']*\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/DivxTotal.cs",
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
        index: 7770usize,
        id: "b6817650a25f53ba",
        pattern: "\\bE(\\d{2,4}[A-Za-z]?)$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Models/DTO/ApiSearch.cs",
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
        index: 7918usize,
        id: "e50d1ade789b369a",
        pattern: "\\bimdb\\.com/title/(tt\\d{7,})\\b",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/MetadataSource/SkyHook/SkyHookProxy.cs",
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
        index: 7992usize,
        id: "b42577e6d3546132",
        pattern: "\\bthis\\.(\\w+)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/maui/blob/90afade36f072e82f5918ebaf91427fb42310caa/src/Controls/src/SourceGen/ExpressionAnalyzer.cs",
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
        index: 7775usize,
        id: "3627331a2c39131e",
        pattern: "\\bEpisode (\\d+)\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AnimeBytes.cs",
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
        index: 7991usize,
        id: "494f270e544e69e2",
        pattern: "\\bthemoviedb\\.org/movie/(\\d+)\\b",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/MetadataSource/SkyHook/SkyHookProxy.cs",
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
        index: 7806usize,
        id: "fa29d15663ddb338",
        pattern: "\\bSeason (\\d+)\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AnimeBytes.cs",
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
        index: 7802usize,
        id: "95c175eaeae61b69",
        pattern: "\\bS(\\d{2,4})$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Models/DTO/ApiSearch.cs",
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
        index: 7803usize,
        id: "488bda679e60531e",
        pattern: "\\bS(\\d{2,4})E(\\d{2,4}[A-Za-z]?)$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Models/DTO/ApiSearch.cs",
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
        index: 7795usize,
        id: "435cd555094c9bf3",
        pattern: "\\bPart\\s+\\d+\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Anilibria.cs",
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
        index: 7979usize,
        id: "8e8801d7ee78c99b",
        pattern: "\\bsign\\s*\\(",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/ext/Microsoft.CmdPal.Ext.Calc/Helper/CalculateEngine.cs",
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
        index: 7276usize,
        id: "eabadf2653340750",
        pattern: "\\B``\\d+",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Dotnet/ManagedReference/Visitors/SpecIdHelper.cs",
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
        index: 5412usize,
        id: "01ecdc7d0e3c2d93",
        pattern: "[+-]\\d{2}:\\d{2}$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Knaben.cs",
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
        index: 8389usize,
        id: "9ec4c21c308ae83d",
        pattern: "\\w+[+-]?\\d+.*$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/launcher/Plugins/Microsoft.PowerToys.Run.Plugin.TimeDate/Components/SearchController.cs",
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
        index: 4543usize,
        id: "aaa27db6895e05d9",
        pattern: "@?using ([^;]+);?$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Razor/src/Razor/src/Microsoft.CodeAnalysis.Razor.Workspaces/Formatting/UsingDirectiveHelper.cs",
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
        index: 3362usize,
        id: "a990a1b4784b942b",
        pattern: "-?id\\d?}?$",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Extensions/OpenApiUrlTreeNodeExtensions.cs",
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
        index: 7310usize,
        id: "07c8158cbf2b537b",
        pattern: "\\W\\d+$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AnimeBytes.cs",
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
        index: 8340usize,
        id: "d66b8a35adea69ce",
        pattern: "\\s[A-Z]{2,4}$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Indexers/XElementExtensions.cs",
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
        index: 7306usize,
        id: "fff88c5c22c691fb",
        pattern: "\\W(\\dx)?\\d?\\d$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AnimeBytes.cs",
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
        index: 4841usize,
        id: "10b5e9f3435a0b05",
        pattern: "File Size: (.+?)s?$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AudioBookBay.cs",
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
        index: 4764usize,
        id: "33d84d2133793e3f",
        pattern: "Category: (.+)$",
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
        index: 3630usize,
        id: "444286fa155c278f",
        pattern: "/embed/([^/]+)$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.MarkdigEngine.Extensions/QuoteSectionNote/QuoteSectionNoteRender.cs",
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
        index: 6383usize,
        id: "728c5f515add991e",
        pattern: "\\((?<size>\\d+)\\)\\s*:(?<seeders>\\d+) \\/ :(?<leechers>\\d+)$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Shazbat.cs",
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
        index: 7366usize,
        id: "ffa60dc928fe0812",
        pattern: "\\[(\\d{4})\\]$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Libble.cs",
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
        index: 5029usize,
        id: "28faa07e9d7982ff",
        pattern: "Now listening on: (?<url>.*)\\s*$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Dotnet.Watch/Watch/Process/WebServerProcessStateObserver.cs",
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
        index: 4946usize,
        id: "a8d570f5e9ad8031",
        pattern: "Login to the dashboard at (?<url>.*)\\s*$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Dotnet.Watch/Watch/Process/WebServerProcessStateObserver.cs",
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
        index: 3629usize,
        id: "226f24c28167a5c0",
        pattern: "/documents/(?<documentIndex>\\d*)/sentences/(?<sentenceIndex>\\d*)/assessments/(?<assessmentIndex>\\d*)$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-sdk-for-net/blob/7e3ea53d6440b00c236e568a6398be0ecbd9b932/sdk/textanalytics/Azure.AI.TextAnalytics/src/SentenceSentiment.cs",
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
        index: 13usize,
        id: "7a22403632ecb6cb",
        pattern: "\n                ^                                           # Beginning of line\n                (?<LINE>[0-9]*)                             # Match any number.\n                ,                                           # Comma\n                (?<COLUMN>[0-9]*)                           # Match any number.\n                ,                                           # Comma\n                (?<ENDLINE>[0-9]*)                          # Match any number.\n                ,                                           # Comma\n                (?<ENDCOLUMN>[0-9]*)                        # Match any number.\n                $                                           # End-of-line",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Compilers/Core/MSBuildTask/CanonicalError.cs",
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
        index: 14usize,
        id: "14d980ca1974a041",
        pattern: "\n                ^                                           # Beginning of line\n                (?<LINE>[0-9]*)                             # Match any number.\n                ,                                           # Comma\n                (?<COLUMN>[0-9]*)                           # Match any number.\n                -                                           # Dash\n                (?<ENDCOLUMN>[0-9]*)                        # Match any number.\n                $                                           # End-of-line",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Compilers/Core/MSBuildTask/CanonicalError.cs",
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
        index: 15usize,
        id: "53c8dd1d935d06a0",
        pattern: "\n                ^                                           # Beginning of line\n                (?<LINE>[0-9]*)                             # Match any number.\n                -                                           # Dash\n                (?<ENDLINE>[0-9]*)                          # Match any number.\n                $                                           # End-of-line",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Compilers/Core/MSBuildTask/CanonicalError.cs",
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
        index: 12usize,
        id: "f067e48ad97d4e67",
        pattern: "\n                ^                                           # Beginning of line\n                (?<LINE>[0-9]*)                             # Match any number.\n                ,                                           # Comma\n                (?<COLUMN>[0-9]*)                           # Match any number.\n                $                                           # End-of-line",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Compilers/Core/MSBuildTask/CanonicalError.cs",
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
        index: 11usize,
        id: "075f7a7423541010",
        pattern: "\n                ^                                           # Beginning of line\n                (?<LINE>[0-9]*)                             # Match any number.\n                $                                           # End-of-line",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/roslyn/blob/db9d3ac1849fe38e93508992e76309063da6ed4c/src/Compilers/Core/MSBuildTask/CanonicalError.cs",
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
    fn setup_native_a5abedb3ec3b7de3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5ABEDB3EC3B7DE3,
        GROUP_NAME,
        "count_dotnet_b_w_b_a5abedb3ec3b7de3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5abedb3ec3b7de3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5abedb3ec3b7de3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5abedb3ec3b7de3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5abedb3ec3b7de3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5abedb3ec3b7de3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5abedb3ec3b7de3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5abedb3ec3b7de3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5abedb3ec3b7de3)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5abedb3ec3b7de3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5abedb3ec3b7de3)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5abedb3ec3b7de3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5abedb3ec3b7de3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5abedb3ec3b7de3)]
    fn native_a5abedb3ec3b7de3(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5abedb3ec3b7de3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5abedb3ec3b7de3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A5ABEDB3EC3B7DE3, GROUP_NAME, "count_rust_b_w_b_a5abedb3ec3b7de3")]
    #[bench::empty(args = (0usize), setup = setup_rust_a5abedb3ec3b7de3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5abedb3ec3b7de3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5abedb3ec3b7de3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5abedb3ec3b7de3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5abedb3ec3b7de3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5abedb3ec3b7de3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5abedb3ec3b7de3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5abedb3ec3b7de3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5abedb3ec3b7de3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5abedb3ec3b7de3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5abedb3ec3b7de3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5abedb3ec3b7de3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5abedb3ec3b7de3)]
    fn rust_a5abedb3ec3b7de3(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5abedb3ec3b7de3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5abedb3ec3b7de3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5ABEDB3EC3B7DE3,
        GROUP_NAME,
        "count_rust_b_w_b_a5abedb3ec3b7de3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5abedb3ec3b7de3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5abedb3ec3b7de3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5abedb3ec3b7de3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5abedb3ec3b7de3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5abedb3ec3b7de3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5abedb3ec3b7de3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5abedb3ec3b7de3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5abedb3ec3b7de3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5abedb3ec3b7de3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5abedb3ec3b7de3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5abedb3ec3b7de3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5abedb3ec3b7de3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5abedb3ec3b7de3)]
    fn reference_a5abedb3ec3b7de3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5abedb3ec3b7de3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6817650a25f53ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6817650A25F53BA,
        GROUP_NAME,
        "count_dotnet_be_d_2_4_b6817650a25f53ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6817650a25f53ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6817650a25f53ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6817650a25f53ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6817650a25f53ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6817650a25f53ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6817650a25f53ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6817650a25f53ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6817650a25f53ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6817650a25f53ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6817650a25f53ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6817650a25f53ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6817650a25f53ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6817650a25f53ba)]
    fn native_b6817650a25f53ba(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6817650a25f53ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6817650a25f53ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6817650A25F53BA,
        GROUP_NAME,
        "count_rust_be_d_2_4_b6817650a25f53ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6817650a25f53ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6817650a25f53ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6817650a25f53ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6817650a25f53ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6817650a25f53ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6817650a25f53ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6817650a25f53ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6817650a25f53ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6817650a25f53ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6817650a25f53ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6817650a25f53ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6817650a25f53ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6817650a25f53ba)]
    fn rust_b6817650a25f53ba(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6817650a25f53ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6817650a25f53ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6817650A25F53BA,
        GROUP_NAME,
        "count_rust_be_d_2_4_b6817650a25f53ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6817650a25f53ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6817650a25f53ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6817650a25f53ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6817650a25f53ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6817650a25f53ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6817650a25f53ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6817650a25f53ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6817650a25f53ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6817650a25f53ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6817650a25f53ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6817650a25f53ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6817650a25f53ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6817650a25f53ba)]
    fn reference_b6817650a25f53ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6817650a25f53ba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e50d1ade789b369a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E50D1ADE789B369A,
        GROUP_NAME,
        "count_dotnet_bimdb_com_title_tt_e50d1ade789b369a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e50d1ade789b369a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e50d1ade789b369a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e50d1ade789b369a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e50d1ade789b369a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e50d1ade789b369a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e50d1ade789b369a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e50d1ade789b369a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e50d1ade789b369a)]
    #[bench::space_run(args = (8usize), setup = setup_native_e50d1ade789b369a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e50d1ade789b369a)]
    #[bench::alternating(args = (10usize), setup = setup_native_e50d1ade789b369a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e50d1ade789b369a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e50d1ade789b369a)]
    fn native_e50d1ade789b369a(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e50d1ade789b369a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e50d1ade789b369a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E50D1ADE789B369A,
        GROUP_NAME,
        "count_rust_bimdb_com_title_tt_e50d1ade789b369a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e50d1ade789b369a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e50d1ade789b369a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e50d1ade789b369a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e50d1ade789b369a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e50d1ade789b369a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e50d1ade789b369a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e50d1ade789b369a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e50d1ade789b369a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e50d1ade789b369a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e50d1ade789b369a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e50d1ade789b369a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e50d1ade789b369a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e50d1ade789b369a)]
    fn rust_e50d1ade789b369a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e50d1ade789b369a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e50d1ade789b369a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E50D1ADE789B369A,
        GROUP_NAME,
        "count_rust_bimdb_com_title_tt_e50d1ade789b369a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e50d1ade789b369a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e50d1ade789b369a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e50d1ade789b369a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e50d1ade789b369a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e50d1ade789b369a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e50d1ade789b369a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e50d1ade789b369a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e50d1ade789b369a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e50d1ade789b369a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e50d1ade789b369a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e50d1ade789b369a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e50d1ade789b369a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e50d1ade789b369a)]
    fn reference_e50d1ade789b369a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e50d1ade789b369a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b42577e6d3546132(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B42577E6D3546132,
        GROUP_NAME,
        "count_dotnet_bthis_w_b42577e6d3546132"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b42577e6d3546132)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b42577e6d3546132)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b42577e6d3546132)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b42577e6d3546132)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b42577e6d3546132)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b42577e6d3546132)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b42577e6d3546132)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b42577e6d3546132)]
    #[bench::space_run(args = (8usize), setup = setup_native_b42577e6d3546132)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b42577e6d3546132)]
    #[bench::alternating(args = (10usize), setup = setup_native_b42577e6d3546132)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b42577e6d3546132)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b42577e6d3546132)]
    fn native_b42577e6d3546132(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b42577e6d3546132"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b42577e6d3546132(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B42577E6D3546132,
        GROUP_NAME,
        "count_rust_bthis_w_b42577e6d3546132"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b42577e6d3546132)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b42577e6d3546132)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b42577e6d3546132)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b42577e6d3546132)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b42577e6d3546132)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b42577e6d3546132)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b42577e6d3546132)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b42577e6d3546132)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b42577e6d3546132)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b42577e6d3546132)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b42577e6d3546132)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b42577e6d3546132)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b42577e6d3546132)]
    fn rust_b42577e6d3546132(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b42577e6d3546132"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b42577e6d3546132(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B42577E6D3546132,
        GROUP_NAME,
        "count_rust_bthis_w_b42577e6d3546132"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b42577e6d3546132)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b42577e6d3546132)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b42577e6d3546132)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b42577e6d3546132)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b42577e6d3546132)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b42577e6d3546132)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b42577e6d3546132)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b42577e6d3546132)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b42577e6d3546132)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b42577e6d3546132)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b42577e6d3546132)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b42577e6d3546132)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b42577e6d3546132)]
    fn reference_b42577e6d3546132(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b42577e6d3546132"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3627331a2c39131e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3627331A2C39131E,
        GROUP_NAME,
        "count_dotnet_bepisode_d_b_3627331a2c39131e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3627331a2c39131e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3627331a2c39131e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3627331a2c39131e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3627331a2c39131e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3627331a2c39131e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3627331a2c39131e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3627331a2c39131e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3627331a2c39131e)]
    #[bench::space_run(args = (8usize), setup = setup_native_3627331a2c39131e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3627331a2c39131e)]
    #[bench::alternating(args = (10usize), setup = setup_native_3627331a2c39131e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3627331a2c39131e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3627331a2c39131e)]
    fn native_3627331a2c39131e(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3627331a2c39131e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3627331a2c39131e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3627331A2C39131E,
        GROUP_NAME,
        "count_rust_bepisode_d_b_3627331a2c39131e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3627331a2c39131e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3627331a2c39131e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3627331a2c39131e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3627331a2c39131e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3627331a2c39131e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3627331a2c39131e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3627331a2c39131e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3627331a2c39131e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3627331a2c39131e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3627331a2c39131e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3627331a2c39131e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3627331a2c39131e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3627331a2c39131e)]
    fn rust_3627331a2c39131e(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3627331a2c39131e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3627331a2c39131e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3627331A2C39131E,
        GROUP_NAME,
        "count_rust_bepisode_d_b_3627331a2c39131e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3627331a2c39131e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3627331a2c39131e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3627331a2c39131e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3627331a2c39131e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3627331a2c39131e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3627331a2c39131e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3627331a2c39131e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3627331a2c39131e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3627331a2c39131e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3627331a2c39131e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3627331a2c39131e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3627331a2c39131e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3627331a2c39131e)]
    fn reference_3627331a2c39131e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3627331a2c39131e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_494f270e544e69e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_494F270E544E69E2,
        GROUP_NAME,
        "count_dotnet_bthemoviedb_org_movie_d_494f270e544e69e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_494f270e544e69e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_494f270e544e69e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_494f270e544e69e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_494f270e544e69e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_494f270e544e69e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_494f270e544e69e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_494f270e544e69e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_494f270e544e69e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_494f270e544e69e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_494f270e544e69e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_494f270e544e69e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_494f270e544e69e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_494f270e544e69e2)]
    fn native_494f270e544e69e2(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_494f270e544e69e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_494f270e544e69e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_494F270E544E69E2,
        GROUP_NAME,
        "count_rust_bthemoviedb_org_movie_d_494f270e544e69e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_494f270e544e69e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_494f270e544e69e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_494f270e544e69e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_494f270e544e69e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_494f270e544e69e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_494f270e544e69e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_494f270e544e69e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_494f270e544e69e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_494f270e544e69e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_494f270e544e69e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_494f270e544e69e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_494f270e544e69e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_494f270e544e69e2)]
    fn rust_494f270e544e69e2(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_494f270e544e69e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_494f270e544e69e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_494F270E544E69E2,
        GROUP_NAME,
        "count_rust_bthemoviedb_org_movie_d_494f270e544e69e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_494f270e544e69e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_494f270e544e69e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_494f270e544e69e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_494f270e544e69e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_494f270e544e69e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_494f270e544e69e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_494f270e544e69e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_494f270e544e69e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_494f270e544e69e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_494f270e544e69e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_494f270e544e69e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_494f270e544e69e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_494f270e544e69e2)]
    fn reference_494f270e544e69e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_494f270e544e69e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa29d15663ddb338(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA29D15663DDB338,
        GROUP_NAME,
        "count_dotnet_bseason_d_b_fa29d15663ddb338"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa29d15663ddb338)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa29d15663ddb338)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa29d15663ddb338)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa29d15663ddb338)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa29d15663ddb338)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa29d15663ddb338)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa29d15663ddb338)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa29d15663ddb338)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa29d15663ddb338)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa29d15663ddb338)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa29d15663ddb338)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa29d15663ddb338)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa29d15663ddb338)]
    fn native_fa29d15663ddb338(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa29d15663ddb338"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa29d15663ddb338(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA29D15663DDB338,
        GROUP_NAME,
        "count_rust_bseason_d_b_fa29d15663ddb338"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa29d15663ddb338)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa29d15663ddb338)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa29d15663ddb338)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa29d15663ddb338)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa29d15663ddb338)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa29d15663ddb338)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa29d15663ddb338)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa29d15663ddb338)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa29d15663ddb338)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa29d15663ddb338)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa29d15663ddb338)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa29d15663ddb338)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa29d15663ddb338)]
    fn rust_fa29d15663ddb338(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa29d15663ddb338"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa29d15663ddb338(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA29D15663DDB338,
        GROUP_NAME,
        "count_rust_bseason_d_b_fa29d15663ddb338"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa29d15663ddb338)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa29d15663ddb338)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa29d15663ddb338)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa29d15663ddb338)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa29d15663ddb338)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa29d15663ddb338)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa29d15663ddb338)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa29d15663ddb338)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa29d15663ddb338)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa29d15663ddb338)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa29d15663ddb338)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa29d15663ddb338)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa29d15663ddb338)]
    fn reference_fa29d15663ddb338(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa29d15663ddb338"
        );
        std::hint::black_box(result)
    }
    fn setup_native_95c175eaeae61b69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_95C175EAEAE61B69,
        GROUP_NAME,
        "count_dotnet_bs_d_2_4_95c175eaeae61b69"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_95c175eaeae61b69)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_95c175eaeae61b69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_95c175eaeae61b69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_95c175eaeae61b69)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_95c175eaeae61b69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_95c175eaeae61b69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_95c175eaeae61b69)]
    #[bench::zero_run(args = (7usize), setup = setup_native_95c175eaeae61b69)]
    #[bench::space_run(args = (8usize), setup = setup_native_95c175eaeae61b69)]
    #[bench::newline_run(args = (9usize), setup = setup_native_95c175eaeae61b69)]
    #[bench::alternating(args = (10usize), setup = setup_native_95c175eaeae61b69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_95c175eaeae61b69)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_95c175eaeae61b69)]
    fn native_95c175eaeae61b69(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_95c175eaeae61b69"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95c175eaeae61b69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95C175EAEAE61B69,
        GROUP_NAME,
        "count_rust_bs_d_2_4_95c175eaeae61b69"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95c175eaeae61b69)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95c175eaeae61b69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95c175eaeae61b69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95c175eaeae61b69)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95c175eaeae61b69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95c175eaeae61b69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95c175eaeae61b69)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95c175eaeae61b69)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95c175eaeae61b69)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95c175eaeae61b69)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95c175eaeae61b69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95c175eaeae61b69)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95c175eaeae61b69)]
    fn rust_95c175eaeae61b69(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95c175eaeae61b69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95c175eaeae61b69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95C175EAEAE61B69,
        GROUP_NAME,
        "count_rust_bs_d_2_4_95c175eaeae61b69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95c175eaeae61b69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95c175eaeae61b69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95c175eaeae61b69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95c175eaeae61b69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95c175eaeae61b69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95c175eaeae61b69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95c175eaeae61b69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95c175eaeae61b69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95c175eaeae61b69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95c175eaeae61b69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95c175eaeae61b69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95c175eaeae61b69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95c175eaeae61b69)]
    fn reference_95c175eaeae61b69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95c175eaeae61b69"
        );
        std::hint::black_box(result)
    }
    fn setup_native_488bda679e60531e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_488BDA679E60531E,
        GROUP_NAME,
        "count_dotnet_bs_d_2_4_488bda679e60531e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_488bda679e60531e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_488bda679e60531e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_488bda679e60531e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_488bda679e60531e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_488bda679e60531e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_488bda679e60531e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_488bda679e60531e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_488bda679e60531e)]
    #[bench::space_run(args = (8usize), setup = setup_native_488bda679e60531e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_488bda679e60531e)]
    #[bench::alternating(args = (10usize), setup = setup_native_488bda679e60531e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_488bda679e60531e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_488bda679e60531e)]
    fn native_488bda679e60531e(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_488bda679e60531e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_488bda679e60531e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_488BDA679E60531E,
        GROUP_NAME,
        "count_rust_bs_d_2_4_488bda679e60531e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_488bda679e60531e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_488bda679e60531e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_488bda679e60531e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_488bda679e60531e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_488bda679e60531e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_488bda679e60531e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_488bda679e60531e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_488bda679e60531e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_488bda679e60531e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_488bda679e60531e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_488bda679e60531e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_488bda679e60531e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_488bda679e60531e)]
    fn rust_488bda679e60531e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_488bda679e60531e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_488bda679e60531e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_488BDA679E60531E,
        GROUP_NAME,
        "count_rust_bs_d_2_4_488bda679e60531e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_488bda679e60531e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_488bda679e60531e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_488bda679e60531e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_488bda679e60531e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_488bda679e60531e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_488bda679e60531e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_488bda679e60531e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_488bda679e60531e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_488bda679e60531e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_488bda679e60531e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_488bda679e60531e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_488bda679e60531e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_488bda679e60531e)]
    fn reference_488bda679e60531e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_488bda679e60531e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_435cd555094c9bf3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_435CD555094C9BF3,
        GROUP_NAME,
        "count_dotnet_bpart_s_d_b_435cd555094c9bf3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_435cd555094c9bf3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_435cd555094c9bf3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_435cd555094c9bf3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_435cd555094c9bf3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_435cd555094c9bf3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_435cd555094c9bf3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_435cd555094c9bf3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_435cd555094c9bf3)]
    #[bench::space_run(args = (8usize), setup = setup_native_435cd555094c9bf3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_435cd555094c9bf3)]
    #[bench::alternating(args = (10usize), setup = setup_native_435cd555094c9bf3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_435cd555094c9bf3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_435cd555094c9bf3)]
    fn native_435cd555094c9bf3(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_435cd555094c9bf3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_435cd555094c9bf3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_435CD555094C9BF3,
        GROUP_NAME,
        "count_rust_bpart_s_d_b_435cd555094c9bf3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_435cd555094c9bf3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_435cd555094c9bf3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_435cd555094c9bf3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_435cd555094c9bf3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_435cd555094c9bf3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_435cd555094c9bf3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_435cd555094c9bf3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_435cd555094c9bf3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_435cd555094c9bf3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_435cd555094c9bf3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_435cd555094c9bf3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_435cd555094c9bf3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_435cd555094c9bf3)]
    fn rust_435cd555094c9bf3(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_435cd555094c9bf3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_435cd555094c9bf3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_435CD555094C9BF3,
        GROUP_NAME,
        "count_rust_bpart_s_d_b_435cd555094c9bf3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_435cd555094c9bf3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_435cd555094c9bf3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_435cd555094c9bf3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_435cd555094c9bf3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_435cd555094c9bf3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_435cd555094c9bf3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_435cd555094c9bf3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_435cd555094c9bf3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_435cd555094c9bf3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_435cd555094c9bf3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_435cd555094c9bf3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_435cd555094c9bf3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_435cd555094c9bf3)]
    fn reference_435cd555094c9bf3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_435cd555094c9bf3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e8801d7ee78c99b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E8801D7EE78C99B,
        GROUP_NAME,
        "count_dotnet_bsign_s_8e8801d7ee78c99b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e8801d7ee78c99b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e8801d7ee78c99b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e8801d7ee78c99b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e8801d7ee78c99b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e8801d7ee78c99b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e8801d7ee78c99b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e8801d7ee78c99b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e8801d7ee78c99b)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e8801d7ee78c99b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e8801d7ee78c99b)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e8801d7ee78c99b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e8801d7ee78c99b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e8801d7ee78c99b)]
    fn native_8e8801d7ee78c99b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e8801d7ee78c99b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e8801d7ee78c99b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E8801D7EE78C99B,
        GROUP_NAME,
        "count_rust_bsign_s_8e8801d7ee78c99b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e8801d7ee78c99b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e8801d7ee78c99b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e8801d7ee78c99b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e8801d7ee78c99b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e8801d7ee78c99b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e8801d7ee78c99b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e8801d7ee78c99b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e8801d7ee78c99b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e8801d7ee78c99b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e8801d7ee78c99b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e8801d7ee78c99b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e8801d7ee78c99b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e8801d7ee78c99b)]
    fn rust_8e8801d7ee78c99b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e8801d7ee78c99b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e8801d7ee78c99b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E8801D7EE78C99B,
        GROUP_NAME,
        "count_rust_bsign_s_8e8801d7ee78c99b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e8801d7ee78c99b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e8801d7ee78c99b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e8801d7ee78c99b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e8801d7ee78c99b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e8801d7ee78c99b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e8801d7ee78c99b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e8801d7ee78c99b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e8801d7ee78c99b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e8801d7ee78c99b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e8801d7ee78c99b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e8801d7ee78c99b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e8801d7ee78c99b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e8801d7ee78c99b)]
    fn reference_8e8801d7ee78c99b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e8801d7ee78c99b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eabadf2653340750(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EABADF2653340750,
        GROUP_NAME,
        "count_dotnet_b_d_eabadf2653340750"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eabadf2653340750)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eabadf2653340750)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eabadf2653340750)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eabadf2653340750)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eabadf2653340750)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eabadf2653340750)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eabadf2653340750)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eabadf2653340750)]
    #[bench::space_run(args = (8usize), setup = setup_native_eabadf2653340750)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eabadf2653340750)]
    #[bench::alternating(args = (10usize), setup = setup_native_eabadf2653340750)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eabadf2653340750)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eabadf2653340750)]
    fn native_eabadf2653340750(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eabadf2653340750"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eabadf2653340750(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EABADF2653340750, GROUP_NAME, "count_rust_b_d_eabadf2653340750")]
    #[bench::empty(args = (0usize), setup = setup_rust_eabadf2653340750)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eabadf2653340750)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eabadf2653340750)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eabadf2653340750)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eabadf2653340750)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eabadf2653340750)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eabadf2653340750)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eabadf2653340750)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eabadf2653340750)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eabadf2653340750)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eabadf2653340750)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eabadf2653340750)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eabadf2653340750)]
    fn rust_eabadf2653340750(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eabadf2653340750"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eabadf2653340750(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EABADF2653340750,
        GROUP_NAME,
        "count_rust_b_d_eabadf2653340750"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eabadf2653340750)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eabadf2653340750)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eabadf2653340750)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eabadf2653340750)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eabadf2653340750)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eabadf2653340750)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eabadf2653340750)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eabadf2653340750)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eabadf2653340750)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eabadf2653340750)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eabadf2653340750)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eabadf2653340750)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eabadf2653340750)]
    fn reference_eabadf2653340750(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eabadf2653340750"
        );
        std::hint::black_box(result)
    }
    fn setup_native_01ecdc7d0e3c2d93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_01ECDC7D0E3C2D93,
        GROUP_NAME,
        "count_dotnet_d_2_d_2_01ecdc7d0e3c2d93"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_01ecdc7d0e3c2d93)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_01ecdc7d0e3c2d93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_01ecdc7d0e3c2d93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_01ecdc7d0e3c2d93)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_01ecdc7d0e3c2d93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_01ecdc7d0e3c2d93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_01ecdc7d0e3c2d93)]
    #[bench::zero_run(args = (7usize), setup = setup_native_01ecdc7d0e3c2d93)]
    #[bench::space_run(args = (8usize), setup = setup_native_01ecdc7d0e3c2d93)]
    #[bench::newline_run(args = (9usize), setup = setup_native_01ecdc7d0e3c2d93)]
    #[bench::alternating(args = (10usize), setup = setup_native_01ecdc7d0e3c2d93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_01ecdc7d0e3c2d93)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_01ecdc7d0e3c2d93)]
    fn native_01ecdc7d0e3c2d93(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_01ecdc7d0e3c2d93"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_01ecdc7d0e3c2d93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_01ECDC7D0E3C2D93,
        GROUP_NAME,
        "count_rust_d_2_d_2_01ecdc7d0e3c2d93"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_01ecdc7d0e3c2d93)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_01ecdc7d0e3c2d93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_01ecdc7d0e3c2d93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_01ecdc7d0e3c2d93)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_01ecdc7d0e3c2d93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_01ecdc7d0e3c2d93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_01ecdc7d0e3c2d93)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_01ecdc7d0e3c2d93)]
    #[bench::space_run(args = (8usize), setup = setup_rust_01ecdc7d0e3c2d93)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_01ecdc7d0e3c2d93)]
    #[bench::alternating(args = (10usize), setup = setup_rust_01ecdc7d0e3c2d93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_01ecdc7d0e3c2d93)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_01ecdc7d0e3c2d93)]
    fn rust_01ecdc7d0e3c2d93(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_01ecdc7d0e3c2d93"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01ecdc7d0e3c2d93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01ECDC7D0E3C2D93,
        GROUP_NAME,
        "count_rust_d_2_d_2_01ecdc7d0e3c2d93"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01ecdc7d0e3c2d93)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01ecdc7d0e3c2d93)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01ecdc7d0e3c2d93)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01ecdc7d0e3c2d93)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01ecdc7d0e3c2d93)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01ecdc7d0e3c2d93)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01ecdc7d0e3c2d93)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01ecdc7d0e3c2d93)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01ecdc7d0e3c2d93)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01ecdc7d0e3c2d93)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01ecdc7d0e3c2d93)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01ecdc7d0e3c2d93)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01ecdc7d0e3c2d93)]
    fn reference_01ecdc7d0e3c2d93(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01ecdc7d0e3c2d93"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9ec4c21c308ae83d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9EC4C21C308AE83D,
        GROUP_NAME,
        "count_dotnet_w_d_9ec4c21c308ae83d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9ec4c21c308ae83d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9ec4c21c308ae83d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9ec4c21c308ae83d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9ec4c21c308ae83d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9ec4c21c308ae83d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9ec4c21c308ae83d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9ec4c21c308ae83d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9ec4c21c308ae83d)]
    #[bench::space_run(args = (8usize), setup = setup_native_9ec4c21c308ae83d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9ec4c21c308ae83d)]
    #[bench::alternating(args = (10usize), setup = setup_native_9ec4c21c308ae83d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9ec4c21c308ae83d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9ec4c21c308ae83d)]
    fn native_9ec4c21c308ae83d(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9ec4c21c308ae83d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ec4c21c308ae83d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9EC4C21C308AE83D, GROUP_NAME, "count_rust_w_d_9ec4c21c308ae83d")]
    #[bench::empty(args = (0usize), setup = setup_rust_9ec4c21c308ae83d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ec4c21c308ae83d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ec4c21c308ae83d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ec4c21c308ae83d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ec4c21c308ae83d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ec4c21c308ae83d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ec4c21c308ae83d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ec4c21c308ae83d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ec4c21c308ae83d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ec4c21c308ae83d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ec4c21c308ae83d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ec4c21c308ae83d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ec4c21c308ae83d)]
    fn rust_9ec4c21c308ae83d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ec4c21c308ae83d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ec4c21c308ae83d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9EC4C21C308AE83D,
        GROUP_NAME,
        "count_rust_w_d_9ec4c21c308ae83d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ec4c21c308ae83d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ec4c21c308ae83d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ec4c21c308ae83d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ec4c21c308ae83d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ec4c21c308ae83d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ec4c21c308ae83d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ec4c21c308ae83d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ec4c21c308ae83d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ec4c21c308ae83d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ec4c21c308ae83d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ec4c21c308ae83d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ec4c21c308ae83d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ec4c21c308ae83d)]
    fn reference_9ec4c21c308ae83d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ec4c21c308ae83d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aaa27db6895e05d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AAA27DB6895E05D9,
        GROUP_NAME,
        "count_dotnet_using_aaa27db6895e05d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aaa27db6895e05d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aaa27db6895e05d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aaa27db6895e05d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aaa27db6895e05d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aaa27db6895e05d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aaa27db6895e05d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aaa27db6895e05d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aaa27db6895e05d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_aaa27db6895e05d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aaa27db6895e05d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_aaa27db6895e05d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aaa27db6895e05d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aaa27db6895e05d9)]
    fn native_aaa27db6895e05d9(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aaa27db6895e05d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aaa27db6895e05d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AAA27DB6895E05D9, GROUP_NAME, "count_rust_using_aaa27db6895e05d9")]
    #[bench::empty(args = (0usize), setup = setup_rust_aaa27db6895e05d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aaa27db6895e05d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aaa27db6895e05d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aaa27db6895e05d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aaa27db6895e05d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aaa27db6895e05d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aaa27db6895e05d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aaa27db6895e05d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aaa27db6895e05d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aaa27db6895e05d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aaa27db6895e05d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aaa27db6895e05d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aaa27db6895e05d9)]
    fn rust_aaa27db6895e05d9(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aaa27db6895e05d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aaa27db6895e05d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AAA27DB6895E05D9,
        GROUP_NAME,
        "count_rust_using_aaa27db6895e05d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aaa27db6895e05d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aaa27db6895e05d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aaa27db6895e05d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aaa27db6895e05d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aaa27db6895e05d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aaa27db6895e05d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aaa27db6895e05d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aaa27db6895e05d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aaa27db6895e05d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aaa27db6895e05d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aaa27db6895e05d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aaa27db6895e05d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aaa27db6895e05d9)]
    fn reference_aaa27db6895e05d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aaa27db6895e05d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a990a1b4784b942b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A990A1B4784B942B,
        GROUP_NAME,
        "count_dotnet_id_d_a990a1b4784b942b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a990a1b4784b942b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a990a1b4784b942b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a990a1b4784b942b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a990a1b4784b942b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a990a1b4784b942b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a990a1b4784b942b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a990a1b4784b942b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a990a1b4784b942b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a990a1b4784b942b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a990a1b4784b942b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a990a1b4784b942b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a990a1b4784b942b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a990a1b4784b942b)]
    fn native_a990a1b4784b942b(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a990a1b4784b942b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a990a1b4784b942b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A990A1B4784B942B, GROUP_NAME, "count_rust_id_d_a990a1b4784b942b")]
    #[bench::empty(args = (0usize), setup = setup_rust_a990a1b4784b942b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a990a1b4784b942b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a990a1b4784b942b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a990a1b4784b942b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a990a1b4784b942b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a990a1b4784b942b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a990a1b4784b942b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a990a1b4784b942b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a990a1b4784b942b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a990a1b4784b942b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a990a1b4784b942b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a990a1b4784b942b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a990a1b4784b942b)]
    fn rust_a990a1b4784b942b(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a990a1b4784b942b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a990a1b4784b942b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A990A1B4784B942B,
        GROUP_NAME,
        "count_rust_id_d_a990a1b4784b942b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a990a1b4784b942b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a990a1b4784b942b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a990a1b4784b942b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a990a1b4784b942b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a990a1b4784b942b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a990a1b4784b942b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a990a1b4784b942b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a990a1b4784b942b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a990a1b4784b942b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a990a1b4784b942b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a990a1b4784b942b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a990a1b4784b942b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a990a1b4784b942b)]
    fn reference_a990a1b4784b942b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a990a1b4784b942b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_07c8158cbf2b537b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_07C8158CBF2B537B,
        GROUP_NAME,
        "count_dotnet_w_d_07c8158cbf2b537b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_07c8158cbf2b537b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_07c8158cbf2b537b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_07c8158cbf2b537b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_07c8158cbf2b537b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_07c8158cbf2b537b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_07c8158cbf2b537b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_07c8158cbf2b537b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_07c8158cbf2b537b)]
    #[bench::space_run(args = (8usize), setup = setup_native_07c8158cbf2b537b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_07c8158cbf2b537b)]
    #[bench::alternating(args = (10usize), setup = setup_native_07c8158cbf2b537b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_07c8158cbf2b537b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_07c8158cbf2b537b)]
    fn native_07c8158cbf2b537b(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_07c8158cbf2b537b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07c8158cbf2b537b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_07C8158CBF2B537B, GROUP_NAME, "count_rust_w_d_07c8158cbf2b537b")]
    #[bench::empty(args = (0usize), setup = setup_rust_07c8158cbf2b537b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07c8158cbf2b537b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07c8158cbf2b537b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07c8158cbf2b537b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07c8158cbf2b537b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07c8158cbf2b537b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07c8158cbf2b537b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07c8158cbf2b537b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07c8158cbf2b537b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07c8158cbf2b537b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07c8158cbf2b537b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07c8158cbf2b537b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07c8158cbf2b537b)]
    fn rust_07c8158cbf2b537b(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07c8158cbf2b537b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07c8158cbf2b537b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07C8158CBF2B537B,
        GROUP_NAME,
        "count_rust_w_d_07c8158cbf2b537b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07c8158cbf2b537b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07c8158cbf2b537b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07c8158cbf2b537b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07c8158cbf2b537b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07c8158cbf2b537b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07c8158cbf2b537b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07c8158cbf2b537b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07c8158cbf2b537b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07c8158cbf2b537b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07c8158cbf2b537b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07c8158cbf2b537b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07c8158cbf2b537b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07c8158cbf2b537b)]
    fn reference_07c8158cbf2b537b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07c8158cbf2b537b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d66b8a35adea69ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D66B8A35ADEA69CE,
        GROUP_NAME,
        "count_dotnet_s_a_z_2_d66b8a35adea69ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d66b8a35adea69ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d66b8a35adea69ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d66b8a35adea69ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d66b8a35adea69ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d66b8a35adea69ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d66b8a35adea69ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d66b8a35adea69ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d66b8a35adea69ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_d66b8a35adea69ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d66b8a35adea69ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_d66b8a35adea69ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d66b8a35adea69ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d66b8a35adea69ce)]
    fn native_d66b8a35adea69ce(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d66b8a35adea69ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d66b8a35adea69ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D66B8A35ADEA69CE,
        GROUP_NAME,
        "count_rust_s_a_z_2_d66b8a35adea69ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d66b8a35adea69ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d66b8a35adea69ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d66b8a35adea69ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d66b8a35adea69ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d66b8a35adea69ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d66b8a35adea69ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d66b8a35adea69ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d66b8a35adea69ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d66b8a35adea69ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d66b8a35adea69ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d66b8a35adea69ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d66b8a35adea69ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d66b8a35adea69ce)]
    fn rust_d66b8a35adea69ce(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d66b8a35adea69ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d66b8a35adea69ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D66B8A35ADEA69CE,
        GROUP_NAME,
        "count_rust_s_a_z_2_d66b8a35adea69ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d66b8a35adea69ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d66b8a35adea69ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d66b8a35adea69ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d66b8a35adea69ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d66b8a35adea69ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d66b8a35adea69ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d66b8a35adea69ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d66b8a35adea69ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d66b8a35adea69ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d66b8a35adea69ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d66b8a35adea69ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d66b8a35adea69ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d66b8a35adea69ce)]
    fn reference_d66b8a35adea69ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d66b8a35adea69ce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fff88c5c22c691fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FFF88C5C22C691FB,
        GROUP_NAME,
        "count_dotnet_w_dx_d_d_fff88c5c22c691fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fff88c5c22c691fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fff88c5c22c691fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fff88c5c22c691fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fff88c5c22c691fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fff88c5c22c691fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fff88c5c22c691fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fff88c5c22c691fb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fff88c5c22c691fb)]
    #[bench::space_run(args = (8usize), setup = setup_native_fff88c5c22c691fb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fff88c5c22c691fb)]
    #[bench::alternating(args = (10usize), setup = setup_native_fff88c5c22c691fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fff88c5c22c691fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fff88c5c22c691fb)]
    fn native_fff88c5c22c691fb(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fff88c5c22c691fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fff88c5c22c691fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFF88C5C22C691FB,
        GROUP_NAME,
        "count_rust_w_dx_d_d_fff88c5c22c691fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fff88c5c22c691fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fff88c5c22c691fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fff88c5c22c691fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fff88c5c22c691fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fff88c5c22c691fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fff88c5c22c691fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fff88c5c22c691fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fff88c5c22c691fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fff88c5c22c691fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fff88c5c22c691fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fff88c5c22c691fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fff88c5c22c691fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fff88c5c22c691fb)]
    fn rust_fff88c5c22c691fb(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fff88c5c22c691fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fff88c5c22c691fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFF88C5C22C691FB,
        GROUP_NAME,
        "count_rust_w_dx_d_d_fff88c5c22c691fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fff88c5c22c691fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fff88c5c22c691fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fff88c5c22c691fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fff88c5c22c691fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fff88c5c22c691fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fff88c5c22c691fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fff88c5c22c691fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fff88c5c22c691fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fff88c5c22c691fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fff88c5c22c691fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fff88c5c22c691fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fff88c5c22c691fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fff88c5c22c691fb)]
    fn reference_fff88c5c22c691fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fff88c5c22c691fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10b5e9f3435a0b05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_10B5E9F3435A0B05,
        GROUP_NAME,
        "count_dotnet_file_size_s_10b5e9f3435a0b05"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_10b5e9f3435a0b05)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10b5e9f3435a0b05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10b5e9f3435a0b05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10b5e9f3435a0b05)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10b5e9f3435a0b05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10b5e9f3435a0b05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10b5e9f3435a0b05)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10b5e9f3435a0b05)]
    #[bench::space_run(args = (8usize), setup = setup_native_10b5e9f3435a0b05)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10b5e9f3435a0b05)]
    #[bench::alternating(args = (10usize), setup = setup_native_10b5e9f3435a0b05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10b5e9f3435a0b05)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10b5e9f3435a0b05)]
    fn native_10b5e9f3435a0b05(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10b5e9f3435a0b05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10b5e9f3435a0b05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10B5E9F3435A0B05,
        GROUP_NAME,
        "count_rust_file_size_s_10b5e9f3435a0b05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10b5e9f3435a0b05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10b5e9f3435a0b05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10b5e9f3435a0b05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10b5e9f3435a0b05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10b5e9f3435a0b05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10b5e9f3435a0b05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10b5e9f3435a0b05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10b5e9f3435a0b05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10b5e9f3435a0b05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10b5e9f3435a0b05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10b5e9f3435a0b05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10b5e9f3435a0b05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10b5e9f3435a0b05)]
    fn rust_10b5e9f3435a0b05(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10b5e9f3435a0b05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10b5e9f3435a0b05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10B5E9F3435A0B05,
        GROUP_NAME,
        "count_rust_file_size_s_10b5e9f3435a0b05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10b5e9f3435a0b05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10b5e9f3435a0b05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10b5e9f3435a0b05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10b5e9f3435a0b05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10b5e9f3435a0b05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10b5e9f3435a0b05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10b5e9f3435a0b05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10b5e9f3435a0b05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10b5e9f3435a0b05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10b5e9f3435a0b05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10b5e9f3435a0b05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10b5e9f3435a0b05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10b5e9f3435a0b05)]
    fn reference_10b5e9f3435a0b05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10b5e9f3435a0b05"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33d84d2133793e3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33D84D2133793E3F,
        GROUP_NAME,
        "count_dotnet_category_33d84d2133793e3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33d84d2133793e3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33d84d2133793e3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33d84d2133793e3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33d84d2133793e3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33d84d2133793e3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33d84d2133793e3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33d84d2133793e3f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33d84d2133793e3f)]
    #[bench::space_run(args = (8usize), setup = setup_native_33d84d2133793e3f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33d84d2133793e3f)]
    #[bench::alternating(args = (10usize), setup = setup_native_33d84d2133793e3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33d84d2133793e3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33d84d2133793e3f)]
    fn native_33d84d2133793e3f(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33d84d2133793e3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_33d84d2133793e3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_33D84D2133793E3F,
        GROUP_NAME,
        "count_rust_category_33d84d2133793e3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_33d84d2133793e3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_33d84d2133793e3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_33d84d2133793e3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_33d84d2133793e3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_33d84d2133793e3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_33d84d2133793e3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_33d84d2133793e3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_33d84d2133793e3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_33d84d2133793e3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_33d84d2133793e3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_33d84d2133793e3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_33d84d2133793e3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_33d84d2133793e3f)]
    fn rust_33d84d2133793e3f(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_33d84d2133793e3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_33d84d2133793e3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_33D84D2133793E3F,
        GROUP_NAME,
        "count_rust_category_33d84d2133793e3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_33d84d2133793e3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_33d84d2133793e3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_33d84d2133793e3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_33d84d2133793e3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_33d84d2133793e3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_33d84d2133793e3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_33d84d2133793e3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_33d84d2133793e3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_33d84d2133793e3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_33d84d2133793e3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_33d84d2133793e3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_33d84d2133793e3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_33d84d2133793e3f)]
    fn reference_33d84d2133793e3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_33d84d2133793e3f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_444286fa155c278f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_444286FA155C278F,
        GROUP_NAME,
        "count_dotnet_embed_444286fa155c278f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_444286fa155c278f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_444286fa155c278f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_444286fa155c278f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_444286fa155c278f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_444286fa155c278f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_444286fa155c278f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_444286fa155c278f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_444286fa155c278f)]
    #[bench::space_run(args = (8usize), setup = setup_native_444286fa155c278f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_444286fa155c278f)]
    #[bench::alternating(args = (10usize), setup = setup_native_444286fa155c278f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_444286fa155c278f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_444286fa155c278f)]
    fn native_444286fa155c278f(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_444286fa155c278f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_444286fa155c278f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_444286FA155C278F, GROUP_NAME, "count_rust_embed_444286fa155c278f")]
    #[bench::empty(args = (0usize), setup = setup_rust_444286fa155c278f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_444286fa155c278f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_444286fa155c278f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_444286fa155c278f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_444286fa155c278f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_444286fa155c278f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_444286fa155c278f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_444286fa155c278f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_444286fa155c278f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_444286fa155c278f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_444286fa155c278f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_444286fa155c278f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_444286fa155c278f)]
    fn rust_444286fa155c278f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_444286fa155c278f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_444286fa155c278f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_444286FA155C278F,
        GROUP_NAME,
        "count_rust_embed_444286fa155c278f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_444286fa155c278f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_444286fa155c278f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_444286fa155c278f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_444286fa155c278f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_444286fa155c278f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_444286fa155c278f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_444286fa155c278f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_444286fa155c278f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_444286fa155c278f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_444286fa155c278f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_444286fa155c278f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_444286fa155c278f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_444286fa155c278f)]
    fn reference_444286fa155c278f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_444286fa155c278f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_728c5f515add991e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_728C5F515ADD991E,
        GROUP_NAME,
        "count_dotnet_size_d_s_seeders_728c5f515add991e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_728c5f515add991e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_728c5f515add991e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_728c5f515add991e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_728c5f515add991e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_728c5f515add991e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_728c5f515add991e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_728c5f515add991e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_728c5f515add991e)]
    #[bench::space_run(args = (8usize), setup = setup_native_728c5f515add991e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_728c5f515add991e)]
    #[bench::alternating(args = (10usize), setup = setup_native_728c5f515add991e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_728c5f515add991e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_728c5f515add991e)]
    fn native_728c5f515add991e(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_728c5f515add991e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_728c5f515add991e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_728C5F515ADD991E,
        GROUP_NAME,
        "count_rust_size_d_s_seeders_728c5f515add991e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_728c5f515add991e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_728c5f515add991e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_728c5f515add991e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_728c5f515add991e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_728c5f515add991e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_728c5f515add991e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_728c5f515add991e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_728c5f515add991e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_728c5f515add991e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_728c5f515add991e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_728c5f515add991e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_728c5f515add991e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_728c5f515add991e)]
    fn rust_728c5f515add991e(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_728c5f515add991e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_728c5f515add991e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_728C5F515ADD991E,
        GROUP_NAME,
        "count_rust_size_d_s_seeders_728c5f515add991e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_728c5f515add991e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_728c5f515add991e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_728c5f515add991e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_728c5f515add991e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_728c5f515add991e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_728c5f515add991e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_728c5f515add991e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_728c5f515add991e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_728c5f515add991e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_728c5f515add991e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_728c5f515add991e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_728c5f515add991e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_728c5f515add991e)]
    fn reference_728c5f515add991e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_728c5f515add991e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ffa60dc928fe0812(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FFA60DC928FE0812,
        GROUP_NAME,
        "count_dotnet_d_4_ffa60dc928fe0812"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ffa60dc928fe0812)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ffa60dc928fe0812)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ffa60dc928fe0812)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ffa60dc928fe0812)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ffa60dc928fe0812)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ffa60dc928fe0812)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ffa60dc928fe0812)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ffa60dc928fe0812)]
    #[bench::space_run(args = (8usize), setup = setup_native_ffa60dc928fe0812)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ffa60dc928fe0812)]
    #[bench::alternating(args = (10usize), setup = setup_native_ffa60dc928fe0812)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ffa60dc928fe0812)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ffa60dc928fe0812)]
    fn native_ffa60dc928fe0812(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ffa60dc928fe0812"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffa60dc928fe0812(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FFA60DC928FE0812, GROUP_NAME, "count_rust_d_4_ffa60dc928fe0812")]
    #[bench::empty(args = (0usize), setup = setup_rust_ffa60dc928fe0812)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffa60dc928fe0812)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffa60dc928fe0812)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffa60dc928fe0812)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffa60dc928fe0812)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffa60dc928fe0812)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffa60dc928fe0812)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffa60dc928fe0812)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffa60dc928fe0812)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffa60dc928fe0812)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffa60dc928fe0812)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffa60dc928fe0812)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffa60dc928fe0812)]
    fn rust_ffa60dc928fe0812(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffa60dc928fe0812"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffa60dc928fe0812(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFA60DC928FE0812,
        GROUP_NAME,
        "count_rust_d_4_ffa60dc928fe0812"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffa60dc928fe0812)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffa60dc928fe0812)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffa60dc928fe0812)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffa60dc928fe0812)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffa60dc928fe0812)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffa60dc928fe0812)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffa60dc928fe0812)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffa60dc928fe0812)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffa60dc928fe0812)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffa60dc928fe0812)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffa60dc928fe0812)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffa60dc928fe0812)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffa60dc928fe0812)]
    fn reference_ffa60dc928fe0812(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffa60dc928fe0812"
        );
        std::hint::black_box(result)
    }
    fn setup_native_28faa07e9d7982ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_28FAA07E9D7982FF,
        GROUP_NAME,
        "count_dotnet_now_listening_on_url_28faa07e9d7982ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_28faa07e9d7982ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28faa07e9d7982ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28faa07e9d7982ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28faa07e9d7982ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28faa07e9d7982ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28faa07e9d7982ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28faa07e9d7982ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28faa07e9d7982ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_28faa07e9d7982ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28faa07e9d7982ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_28faa07e9d7982ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28faa07e9d7982ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28faa07e9d7982ff)]
    fn native_28faa07e9d7982ff(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28faa07e9d7982ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28faa07e9d7982ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28FAA07E9D7982FF,
        GROUP_NAME,
        "count_rust_now_listening_on_url_28faa07e9d7982ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28faa07e9d7982ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28faa07e9d7982ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28faa07e9d7982ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28faa07e9d7982ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28faa07e9d7982ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28faa07e9d7982ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28faa07e9d7982ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28faa07e9d7982ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28faa07e9d7982ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28faa07e9d7982ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28faa07e9d7982ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28faa07e9d7982ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28faa07e9d7982ff)]
    fn rust_28faa07e9d7982ff(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28faa07e9d7982ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28faa07e9d7982ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28FAA07E9D7982FF,
        GROUP_NAME,
        "count_rust_now_listening_on_url_28faa07e9d7982ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28faa07e9d7982ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28faa07e9d7982ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28faa07e9d7982ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28faa07e9d7982ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28faa07e9d7982ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28faa07e9d7982ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28faa07e9d7982ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28faa07e9d7982ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28faa07e9d7982ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28faa07e9d7982ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28faa07e9d7982ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28faa07e9d7982ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28faa07e9d7982ff)]
    fn reference_28faa07e9d7982ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28faa07e9d7982ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8d570f5e9ad8031(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8D570F5E9AD8031,
        GROUP_NAME,
        "count_dotnet_login_to_the_dashboard_a8d570f5e9ad8031"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8d570f5e9ad8031)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8d570f5e9ad8031)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8d570f5e9ad8031)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8d570f5e9ad8031)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8d570f5e9ad8031)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8d570f5e9ad8031)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8d570f5e9ad8031)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8d570f5e9ad8031)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8d570f5e9ad8031)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8d570f5e9ad8031)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8d570f5e9ad8031)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8d570f5e9ad8031)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8d570f5e9ad8031)]
    fn native_a8d570f5e9ad8031(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8d570f5e9ad8031"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8d570f5e9ad8031(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8D570F5E9AD8031,
        GROUP_NAME,
        "count_rust_login_to_the_dashboard_a8d570f5e9ad8031"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8d570f5e9ad8031)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8d570f5e9ad8031)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8d570f5e9ad8031)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8d570f5e9ad8031)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8d570f5e9ad8031)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8d570f5e9ad8031)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8d570f5e9ad8031)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8d570f5e9ad8031)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8d570f5e9ad8031)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8d570f5e9ad8031)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8d570f5e9ad8031)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8d570f5e9ad8031)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8d570f5e9ad8031)]
    fn rust_a8d570f5e9ad8031(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8d570f5e9ad8031"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8d570f5e9ad8031(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8D570F5E9AD8031,
        GROUP_NAME,
        "count_rust_login_to_the_dashboard_a8d570f5e9ad8031"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8d570f5e9ad8031)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8d570f5e9ad8031)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8d570f5e9ad8031)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8d570f5e9ad8031)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8d570f5e9ad8031)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8d570f5e9ad8031)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8d570f5e9ad8031)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8d570f5e9ad8031)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8d570f5e9ad8031)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8d570f5e9ad8031)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8d570f5e9ad8031)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8d570f5e9ad8031)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8d570f5e9ad8031)]
    fn reference_a8d570f5e9ad8031(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8d570f5e9ad8031"
        );
        std::hint::black_box(result)
    }
    fn setup_native_226f24c28167a5c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_226F24C28167A5C0,
        GROUP_NAME,
        "count_dotnet_documents_documentindex_d_se_226f24c28167a5c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_226f24c28167a5c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_226f24c28167a5c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_226f24c28167a5c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_226f24c28167a5c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_226f24c28167a5c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_226f24c28167a5c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_226f24c28167a5c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_226f24c28167a5c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_226f24c28167a5c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_226f24c28167a5c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_226f24c28167a5c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_226f24c28167a5c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_226f24c28167a5c0)]
    fn native_226f24c28167a5c0(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_226f24c28167a5c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_226f24c28167a5c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_226F24C28167A5C0,
        GROUP_NAME,
        "count_rust_documents_documentindex_d_se_226f24c28167a5c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_226f24c28167a5c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_226f24c28167a5c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_226f24c28167a5c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_226f24c28167a5c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_226f24c28167a5c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_226f24c28167a5c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_226f24c28167a5c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_226f24c28167a5c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_226f24c28167a5c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_226f24c28167a5c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_226f24c28167a5c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_226f24c28167a5c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_226f24c28167a5c0)]
    fn rust_226f24c28167a5c0(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_226f24c28167a5c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_226f24c28167a5c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_226F24C28167A5C0,
        GROUP_NAME,
        "count_rust_documents_documentindex_d_se_226f24c28167a5c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_226f24c28167a5c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_226f24c28167a5c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_226f24c28167a5c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_226f24c28167a5c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_226f24c28167a5c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_226f24c28167a5c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_226f24c28167a5c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_226f24c28167a5c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_226f24c28167a5c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_226f24c28167a5c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_226f24c28167a5c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_226f24c28167a5c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_226f24c28167a5c0)]
    fn reference_226f24c28167a5c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_226f24c28167a5c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a22403632ecb6cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A22403632ECB6CB,
        GROUP_NAME,
        "count_dotnet_beginning_of_line_line_7a22403632ecb6cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a22403632ecb6cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a22403632ecb6cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a22403632ecb6cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a22403632ecb6cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a22403632ecb6cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a22403632ecb6cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a22403632ecb6cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a22403632ecb6cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a22403632ecb6cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a22403632ecb6cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a22403632ecb6cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a22403632ecb6cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a22403632ecb6cb)]
    fn native_7a22403632ecb6cb(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a22403632ecb6cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a22403632ecb6cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A22403632ECB6CB,
        GROUP_NAME,
        "count_rust_beginning_of_line_line_7a22403632ecb6cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a22403632ecb6cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a22403632ecb6cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a22403632ecb6cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a22403632ecb6cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a22403632ecb6cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a22403632ecb6cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a22403632ecb6cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a22403632ecb6cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a22403632ecb6cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a22403632ecb6cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a22403632ecb6cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a22403632ecb6cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a22403632ecb6cb)]
    fn rust_7a22403632ecb6cb(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a22403632ecb6cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a22403632ecb6cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A22403632ECB6CB,
        GROUP_NAME,
        "count_rust_beginning_of_line_line_7a22403632ecb6cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a22403632ecb6cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a22403632ecb6cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a22403632ecb6cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a22403632ecb6cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a22403632ecb6cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a22403632ecb6cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a22403632ecb6cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a22403632ecb6cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a22403632ecb6cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a22403632ecb6cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a22403632ecb6cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a22403632ecb6cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a22403632ecb6cb)]
    fn reference_7a22403632ecb6cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a22403632ecb6cb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_14d980ca1974a041(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_14D980CA1974A041,
        GROUP_NAME,
        "count_dotnet_beginning_of_line_line_14d980ca1974a041"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_14d980ca1974a041)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_14d980ca1974a041)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_14d980ca1974a041)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_14d980ca1974a041)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_14d980ca1974a041)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_14d980ca1974a041)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_14d980ca1974a041)]
    #[bench::zero_run(args = (7usize), setup = setup_native_14d980ca1974a041)]
    #[bench::space_run(args = (8usize), setup = setup_native_14d980ca1974a041)]
    #[bench::newline_run(args = (9usize), setup = setup_native_14d980ca1974a041)]
    #[bench::alternating(args = (10usize), setup = setup_native_14d980ca1974a041)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_14d980ca1974a041)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_14d980ca1974a041)]
    fn native_14d980ca1974a041(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_14d980ca1974a041"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14d980ca1974a041(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14D980CA1974A041,
        GROUP_NAME,
        "count_rust_beginning_of_line_line_14d980ca1974a041"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14d980ca1974a041)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14d980ca1974a041)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14d980ca1974a041)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14d980ca1974a041)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14d980ca1974a041)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14d980ca1974a041)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14d980ca1974a041)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14d980ca1974a041)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14d980ca1974a041)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14d980ca1974a041)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14d980ca1974a041)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14d980ca1974a041)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14d980ca1974a041)]
    fn rust_14d980ca1974a041(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14d980ca1974a041"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14d980ca1974a041(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14D980CA1974A041,
        GROUP_NAME,
        "count_rust_beginning_of_line_line_14d980ca1974a041"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14d980ca1974a041)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14d980ca1974a041)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14d980ca1974a041)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14d980ca1974a041)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14d980ca1974a041)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14d980ca1974a041)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14d980ca1974a041)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14d980ca1974a041)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14d980ca1974a041)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14d980ca1974a041)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14d980ca1974a041)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14d980ca1974a041)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14d980ca1974a041)]
    fn reference_14d980ca1974a041(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14d980ca1974a041"
        );
        std::hint::black_box(result)
    }
    fn setup_native_53c8dd1d935d06a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53C8DD1D935D06A0,
        GROUP_NAME,
        "count_dotnet_beginning_of_line_line_53c8dd1d935d06a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53c8dd1d935d06a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53c8dd1d935d06a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53c8dd1d935d06a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53c8dd1d935d06a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53c8dd1d935d06a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53c8dd1d935d06a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53c8dd1d935d06a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53c8dd1d935d06a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_53c8dd1d935d06a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53c8dd1d935d06a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_53c8dd1d935d06a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53c8dd1d935d06a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53c8dd1d935d06a0)]
    fn native_53c8dd1d935d06a0(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53c8dd1d935d06a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53c8dd1d935d06a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53C8DD1D935D06A0,
        GROUP_NAME,
        "count_rust_beginning_of_line_line_53c8dd1d935d06a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53c8dd1d935d06a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53c8dd1d935d06a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53c8dd1d935d06a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53c8dd1d935d06a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53c8dd1d935d06a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53c8dd1d935d06a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53c8dd1d935d06a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53c8dd1d935d06a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53c8dd1d935d06a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53c8dd1d935d06a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53c8dd1d935d06a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53c8dd1d935d06a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53c8dd1d935d06a0)]
    fn rust_53c8dd1d935d06a0(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53c8dd1d935d06a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53c8dd1d935d06a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53C8DD1D935D06A0,
        GROUP_NAME,
        "count_rust_beginning_of_line_line_53c8dd1d935d06a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53c8dd1d935d06a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53c8dd1d935d06a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53c8dd1d935d06a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53c8dd1d935d06a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53c8dd1d935d06a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53c8dd1d935d06a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53c8dd1d935d06a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53c8dd1d935d06a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53c8dd1d935d06a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53c8dd1d935d06a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53c8dd1d935d06a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53c8dd1d935d06a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53c8dd1d935d06a0)]
    fn reference_53c8dd1d935d06a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53c8dd1d935d06a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f067e48ad97d4e67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F067E48AD97D4E67,
        GROUP_NAME,
        "count_dotnet_beginning_of_line_line_f067e48ad97d4e67"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f067e48ad97d4e67)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f067e48ad97d4e67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f067e48ad97d4e67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f067e48ad97d4e67)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f067e48ad97d4e67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f067e48ad97d4e67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f067e48ad97d4e67)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f067e48ad97d4e67)]
    #[bench::space_run(args = (8usize), setup = setup_native_f067e48ad97d4e67)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f067e48ad97d4e67)]
    #[bench::alternating(args = (10usize), setup = setup_native_f067e48ad97d4e67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f067e48ad97d4e67)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f067e48ad97d4e67)]
    fn native_f067e48ad97d4e67(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f067e48ad97d4e67"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f067e48ad97d4e67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F067E48AD97D4E67,
        GROUP_NAME,
        "count_rust_beginning_of_line_line_f067e48ad97d4e67"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f067e48ad97d4e67)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f067e48ad97d4e67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f067e48ad97d4e67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f067e48ad97d4e67)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f067e48ad97d4e67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f067e48ad97d4e67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f067e48ad97d4e67)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f067e48ad97d4e67)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f067e48ad97d4e67)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f067e48ad97d4e67)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f067e48ad97d4e67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f067e48ad97d4e67)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f067e48ad97d4e67)]
    fn rust_f067e48ad97d4e67(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f067e48ad97d4e67"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f067e48ad97d4e67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F067E48AD97D4E67,
        GROUP_NAME,
        "count_rust_beginning_of_line_line_f067e48ad97d4e67"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f067e48ad97d4e67)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f067e48ad97d4e67)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f067e48ad97d4e67)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f067e48ad97d4e67)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f067e48ad97d4e67)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f067e48ad97d4e67)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f067e48ad97d4e67)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f067e48ad97d4e67)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f067e48ad97d4e67)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f067e48ad97d4e67)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f067e48ad97d4e67)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f067e48ad97d4e67)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f067e48ad97d4e67)]
    fn reference_f067e48ad97d4e67(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f067e48ad97d4e67"
        );
        std::hint::black_box(result)
    }
    fn setup_native_075f7a7423541010(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_075F7A7423541010,
        GROUP_NAME,
        "count_dotnet_beginning_of_line_line_075f7a7423541010"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_075f7a7423541010)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_075f7a7423541010)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_075f7a7423541010)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_075f7a7423541010)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_075f7a7423541010)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_075f7a7423541010)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_075f7a7423541010)]
    #[bench::zero_run(args = (7usize), setup = setup_native_075f7a7423541010)]
    #[bench::space_run(args = (8usize), setup = setup_native_075f7a7423541010)]
    #[bench::newline_run(args = (9usize), setup = setup_native_075f7a7423541010)]
    #[bench::alternating(args = (10usize), setup = setup_native_075f7a7423541010)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_075f7a7423541010)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_075f7a7423541010)]
    fn native_075f7a7423541010(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_075f7a7423541010"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_075f7a7423541010(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_075F7A7423541010,
        GROUP_NAME,
        "count_rust_beginning_of_line_line_075f7a7423541010"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_075f7a7423541010)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_075f7a7423541010)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_075f7a7423541010)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_075f7a7423541010)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_075f7a7423541010)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_075f7a7423541010)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_075f7a7423541010)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_075f7a7423541010)]
    #[bench::space_run(args = (8usize), setup = setup_rust_075f7a7423541010)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_075f7a7423541010)]
    #[bench::alternating(args = (10usize), setup = setup_rust_075f7a7423541010)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_075f7a7423541010)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_075f7a7423541010)]
    fn rust_075f7a7423541010(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_075f7a7423541010"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_075f7a7423541010(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_075F7A7423541010,
        GROUP_NAME,
        "count_rust_beginning_of_line_line_075f7a7423541010"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_075f7a7423541010)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_075f7a7423541010)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_075f7a7423541010)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_075f7a7423541010)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_075f7a7423541010)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_075f7a7423541010)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_075f7a7423541010)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_075f7a7423541010)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_075f7a7423541010)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_075f7a7423541010)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_075f7a7423541010)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_075f7a7423541010)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_075f7a7423541010)]
    fn reference_075f7a7423541010(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_075f7a7423541010"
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
                criterion::BenchmarkId::new(NATIVE_A5ABEDB3EC3B7DE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5abedb3ec3b7de3(regime);
                    bencher.iter(|| native_a5abedb3ec3b7de3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5ABEDB3EC3B7DE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5abedb3ec3b7de3(regime);
                    bencher.iter(|| rust_a5abedb3ec3b7de3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5ABEDB3EC3B7DE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5abedb3ec3b7de3(regime);
                    bencher.iter(|| reference_a5abedb3ec3b7de3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6817650A25F53BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6817650a25f53ba(regime);
                    bencher.iter(|| native_b6817650a25f53ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6817650A25F53BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6817650a25f53ba(regime);
                    bencher.iter(|| rust_b6817650a25f53ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6817650A25F53BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6817650a25f53ba(regime);
                    bencher.iter(|| reference_b6817650a25f53ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E50D1ADE789B369A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e50d1ade789b369a(regime);
                    bencher.iter(|| native_e50d1ade789b369a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E50D1ADE789B369A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e50d1ade789b369a(regime);
                    bencher.iter(|| rust_e50d1ade789b369a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E50D1ADE789B369A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e50d1ade789b369a(regime);
                    bencher.iter(|| reference_e50d1ade789b369a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B42577E6D3546132.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b42577e6d3546132(regime);
                    bencher.iter(|| native_b42577e6d3546132(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B42577E6D3546132.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b42577e6d3546132(regime);
                    bencher.iter(|| rust_b42577e6d3546132(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B42577E6D3546132.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b42577e6d3546132(regime);
                    bencher.iter(|| reference_b42577e6d3546132(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3627331A2C39131E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3627331a2c39131e(regime);
                    bencher.iter(|| native_3627331a2c39131e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3627331A2C39131E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3627331a2c39131e(regime);
                    bencher.iter(|| rust_3627331a2c39131e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3627331A2C39131E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3627331a2c39131e(regime);
                    bencher.iter(|| reference_3627331a2c39131e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_494F270E544E69E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_494f270e544e69e2(regime);
                    bencher.iter(|| native_494f270e544e69e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_494F270E544E69E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_494f270e544e69e2(regime);
                    bencher.iter(|| rust_494f270e544e69e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_494F270E544E69E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_494f270e544e69e2(regime);
                    bencher.iter(|| reference_494f270e544e69e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA29D15663DDB338.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa29d15663ddb338(regime);
                    bencher.iter(|| native_fa29d15663ddb338(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA29D15663DDB338.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa29d15663ddb338(regime);
                    bencher.iter(|| rust_fa29d15663ddb338(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA29D15663DDB338.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa29d15663ddb338(regime);
                    bencher.iter(|| reference_fa29d15663ddb338(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_95C175EAEAE61B69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_95c175eaeae61b69(regime);
                    bencher.iter(|| native_95c175eaeae61b69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95C175EAEAE61B69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95c175eaeae61b69(regime);
                    bencher.iter(|| rust_95c175eaeae61b69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95C175EAEAE61B69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95c175eaeae61b69(regime);
                    bencher.iter(|| reference_95c175eaeae61b69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_488BDA679E60531E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_488bda679e60531e(regime);
                    bencher.iter(|| native_488bda679e60531e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_488BDA679E60531E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_488bda679e60531e(regime);
                    bencher.iter(|| rust_488bda679e60531e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_488BDA679E60531E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_488bda679e60531e(regime);
                    bencher.iter(|| reference_488bda679e60531e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_435CD555094C9BF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_435cd555094c9bf3(regime);
                    bencher.iter(|| native_435cd555094c9bf3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_435CD555094C9BF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_435cd555094c9bf3(regime);
                    bencher.iter(|| rust_435cd555094c9bf3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_435CD555094C9BF3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_435cd555094c9bf3(regime);
                    bencher.iter(|| reference_435cd555094c9bf3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E8801D7EE78C99B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e8801d7ee78c99b(regime);
                    bencher.iter(|| native_8e8801d7ee78c99b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E8801D7EE78C99B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e8801d7ee78c99b(regime);
                    bencher.iter(|| rust_8e8801d7ee78c99b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E8801D7EE78C99B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e8801d7ee78c99b(regime);
                    bencher.iter(|| reference_8e8801d7ee78c99b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EABADF2653340750.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eabadf2653340750(regime);
                    bencher.iter(|| native_eabadf2653340750(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EABADF2653340750.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eabadf2653340750(regime);
                    bencher.iter(|| rust_eabadf2653340750(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EABADF2653340750.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eabadf2653340750(regime);
                    bencher.iter(|| reference_eabadf2653340750(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_01ECDC7D0E3C2D93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_01ecdc7d0e3c2d93(regime);
                    bencher.iter(|| native_01ecdc7d0e3c2d93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_01ECDC7D0E3C2D93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_01ecdc7d0e3c2d93(regime);
                    bencher.iter(|| rust_01ecdc7d0e3c2d93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01ECDC7D0E3C2D93.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01ecdc7d0e3c2d93(regime);
                    bencher.iter(|| reference_01ecdc7d0e3c2d93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9EC4C21C308AE83D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9ec4c21c308ae83d(regime);
                    bencher.iter(|| native_9ec4c21c308ae83d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9EC4C21C308AE83D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ec4c21c308ae83d(regime);
                    bencher.iter(|| rust_9ec4c21c308ae83d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9EC4C21C308AE83D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ec4c21c308ae83d(regime);
                    bencher.iter(|| reference_9ec4c21c308ae83d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AAA27DB6895E05D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aaa27db6895e05d9(regime);
                    bencher.iter(|| native_aaa27db6895e05d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AAA27DB6895E05D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aaa27db6895e05d9(regime);
                    bencher.iter(|| rust_aaa27db6895e05d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AAA27DB6895E05D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aaa27db6895e05d9(regime);
                    bencher.iter(|| reference_aaa27db6895e05d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A990A1B4784B942B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a990a1b4784b942b(regime);
                    bencher.iter(|| native_a990a1b4784b942b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A990A1B4784B942B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a990a1b4784b942b(regime);
                    bencher.iter(|| rust_a990a1b4784b942b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A990A1B4784B942B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a990a1b4784b942b(regime);
                    bencher.iter(|| reference_a990a1b4784b942b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_07C8158CBF2B537B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_07c8158cbf2b537b(regime);
                    bencher.iter(|| native_07c8158cbf2b537b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07C8158CBF2B537B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07c8158cbf2b537b(regime);
                    bencher.iter(|| rust_07c8158cbf2b537b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07C8158CBF2B537B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07c8158cbf2b537b(regime);
                    bencher.iter(|| reference_07c8158cbf2b537b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D66B8A35ADEA69CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d66b8a35adea69ce(regime);
                    bencher.iter(|| native_d66b8a35adea69ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D66B8A35ADEA69CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d66b8a35adea69ce(regime);
                    bencher.iter(|| rust_d66b8a35adea69ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D66B8A35ADEA69CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d66b8a35adea69ce(regime);
                    bencher.iter(|| reference_d66b8a35adea69ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FFF88C5C22C691FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fff88c5c22c691fb(regime);
                    bencher.iter(|| native_fff88c5c22c691fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFF88C5C22C691FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fff88c5c22c691fb(regime);
                    bencher.iter(|| rust_fff88c5c22c691fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFF88C5C22C691FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fff88c5c22c691fb(regime);
                    bencher.iter(|| reference_fff88c5c22c691fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10B5E9F3435A0B05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10b5e9f3435a0b05(regime);
                    bencher.iter(|| native_10b5e9f3435a0b05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10B5E9F3435A0B05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10b5e9f3435a0b05(regime);
                    bencher.iter(|| rust_10b5e9f3435a0b05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10B5E9F3435A0B05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10b5e9f3435a0b05(regime);
                    bencher.iter(|| reference_10b5e9f3435a0b05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33D84D2133793E3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33d84d2133793e3f(regime);
                    bencher.iter(|| native_33d84d2133793e3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_33D84D2133793E3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_33d84d2133793e3f(regime);
                    bencher.iter(|| rust_33d84d2133793e3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_33D84D2133793E3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_33d84d2133793e3f(regime);
                    bencher.iter(|| reference_33d84d2133793e3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_444286FA155C278F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_444286fa155c278f(regime);
                    bencher.iter(|| native_444286fa155c278f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_444286FA155C278F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_444286fa155c278f(regime);
                    bencher.iter(|| rust_444286fa155c278f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_444286FA155C278F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_444286fa155c278f(regime);
                    bencher.iter(|| reference_444286fa155c278f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_728C5F515ADD991E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_728c5f515add991e(regime);
                    bencher.iter(|| native_728c5f515add991e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_728C5F515ADD991E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_728c5f515add991e(regime);
                    bencher.iter(|| rust_728c5f515add991e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_728C5F515ADD991E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_728c5f515add991e(regime);
                    bencher.iter(|| reference_728c5f515add991e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FFA60DC928FE0812.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ffa60dc928fe0812(regime);
                    bencher.iter(|| native_ffa60dc928fe0812(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFA60DC928FE0812.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffa60dc928fe0812(regime);
                    bencher.iter(|| rust_ffa60dc928fe0812(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFA60DC928FE0812.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffa60dc928fe0812(regime);
                    bencher.iter(|| reference_ffa60dc928fe0812(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_28FAA07E9D7982FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28faa07e9d7982ff(regime);
                    bencher.iter(|| native_28faa07e9d7982ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28FAA07E9D7982FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28faa07e9d7982ff(regime);
                    bencher.iter(|| rust_28faa07e9d7982ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28FAA07E9D7982FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28faa07e9d7982ff(regime);
                    bencher.iter(|| reference_28faa07e9d7982ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8D570F5E9AD8031.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8d570f5e9ad8031(regime);
                    bencher.iter(|| native_a8d570f5e9ad8031(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8D570F5E9AD8031.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8d570f5e9ad8031(regime);
                    bencher.iter(|| rust_a8d570f5e9ad8031(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8D570F5E9AD8031.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8d570f5e9ad8031(regime);
                    bencher.iter(|| reference_a8d570f5e9ad8031(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_226F24C28167A5C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_226f24c28167a5c0(regime);
                    bencher.iter(|| native_226f24c28167a5c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_226F24C28167A5C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_226f24c28167a5c0(regime);
                    bencher.iter(|| rust_226f24c28167a5c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_226F24C28167A5C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_226f24c28167a5c0(regime);
                    bencher.iter(|| reference_226f24c28167a5c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A22403632ECB6CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a22403632ecb6cb(regime);
                    bencher.iter(|| native_7a22403632ecb6cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A22403632ECB6CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a22403632ecb6cb(regime);
                    bencher.iter(|| rust_7a22403632ecb6cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A22403632ECB6CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a22403632ecb6cb(regime);
                    bencher.iter(|| reference_7a22403632ecb6cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_14D980CA1974A041.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_14d980ca1974a041(regime);
                    bencher.iter(|| native_14d980ca1974a041(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14D980CA1974A041.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14d980ca1974a041(regime);
                    bencher.iter(|| rust_14d980ca1974a041(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14D980CA1974A041.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14d980ca1974a041(regime);
                    bencher.iter(|| reference_14d980ca1974a041(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_53C8DD1D935D06A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53c8dd1d935d06a0(regime);
                    bencher.iter(|| native_53c8dd1d935d06a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53C8DD1D935D06A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53c8dd1d935d06a0(regime);
                    bencher.iter(|| rust_53c8dd1d935d06a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53C8DD1D935D06A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53c8dd1d935d06a0(regime);
                    bencher.iter(|| reference_53c8dd1d935d06a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F067E48AD97D4E67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f067e48ad97d4e67(regime);
                    bencher.iter(|| native_f067e48ad97d4e67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F067E48AD97D4E67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f067e48ad97d4e67(regime);
                    bencher.iter(|| rust_f067e48ad97d4e67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F067E48AD97D4E67.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f067e48ad97d4e67(regime);
                    bencher.iter(|| reference_f067e48ad97d4e67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_075F7A7423541010.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_075f7a7423541010(regime);
                    bencher.iter(|| native_075f7a7423541010(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_075F7A7423541010.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_075f7a7423541010(regime);
                    bencher.iter(|| rust_075f7a7423541010(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_075F7A7423541010.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_075f7a7423541010(regime);
                    bencher.iter(|| reference_075f7a7423541010(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_A5ABEDB3EC3B7DE3 , RUST_A5ABEDB3EC3B7DE3 , REFERENCE_A5ABEDB3EC3B7DE3 , NATIVE_B6817650A25F53BA , RUST_B6817650A25F53BA , REFERENCE_B6817650A25F53BA , NATIVE_E50D1ADE789B369A , RUST_E50D1ADE789B369A , REFERENCE_E50D1ADE789B369A , NATIVE_B42577E6D3546132 , RUST_B42577E6D3546132 , REFERENCE_B42577E6D3546132 , NATIVE_3627331A2C39131E , RUST_3627331A2C39131E , REFERENCE_3627331A2C39131E , NATIVE_494F270E544E69E2 , RUST_494F270E544E69E2 , REFERENCE_494F270E544E69E2 , NATIVE_FA29D15663DDB338 , RUST_FA29D15663DDB338 , REFERENCE_FA29D15663DDB338 , NATIVE_95C175EAEAE61B69 , RUST_95C175EAEAE61B69 , REFERENCE_95C175EAEAE61B69 , NATIVE_488BDA679E60531E , RUST_488BDA679E60531E , REFERENCE_488BDA679E60531E , NATIVE_435CD555094C9BF3 , RUST_435CD555094C9BF3 , REFERENCE_435CD555094C9BF3 , NATIVE_8E8801D7EE78C99B , RUST_8E8801D7EE78C99B , REFERENCE_8E8801D7EE78C99B , NATIVE_EABADF2653340750 , RUST_EABADF2653340750 , REFERENCE_EABADF2653340750 , NATIVE_01ECDC7D0E3C2D93 , RUST_01ECDC7D0E3C2D93 , REFERENCE_01ECDC7D0E3C2D93 , NATIVE_9EC4C21C308AE83D , RUST_9EC4C21C308AE83D , REFERENCE_9EC4C21C308AE83D , NATIVE_AAA27DB6895E05D9 , RUST_AAA27DB6895E05D9 , REFERENCE_AAA27DB6895E05D9 , NATIVE_A990A1B4784B942B , RUST_A990A1B4784B942B , REFERENCE_A990A1B4784B942B , NATIVE_07C8158CBF2B537B , RUST_07C8158CBF2B537B , REFERENCE_07C8158CBF2B537B , NATIVE_D66B8A35ADEA69CE , RUST_D66B8A35ADEA69CE , REFERENCE_D66B8A35ADEA69CE , NATIVE_FFF88C5C22C691FB , RUST_FFF88C5C22C691FB , REFERENCE_FFF88C5C22C691FB , NATIVE_10B5E9F3435A0B05 , RUST_10B5E9F3435A0B05 , REFERENCE_10B5E9F3435A0B05 , NATIVE_33D84D2133793E3F , RUST_33D84D2133793E3F , REFERENCE_33D84D2133793E3F , NATIVE_444286FA155C278F , RUST_444286FA155C278F , REFERENCE_444286FA155C278F , NATIVE_728C5F515ADD991E , RUST_728C5F515ADD991E , REFERENCE_728C5F515ADD991E , NATIVE_FFA60DC928FE0812 , RUST_FFA60DC928FE0812 , REFERENCE_FFA60DC928FE0812 , NATIVE_28FAA07E9D7982FF , RUST_28FAA07E9D7982FF , REFERENCE_28FAA07E9D7982FF , NATIVE_A8D570F5E9AD8031 , RUST_A8D570F5E9AD8031 , REFERENCE_A8D570F5E9AD8031 , NATIVE_226F24C28167A5C0 , RUST_226F24C28167A5C0 , REFERENCE_226F24C28167A5C0 , NATIVE_7A22403632ECB6CB , RUST_7A22403632ECB6CB , REFERENCE_7A22403632ECB6CB , NATIVE_14D980CA1974A041 , RUST_14D980CA1974A041 , REFERENCE_14D980CA1974A041 , NATIVE_53C8DD1D935D06A0 , RUST_53C8DD1D935D06A0 , REFERENCE_53C8DD1D935D06A0 , NATIVE_F067E48AD97D4E67 , RUST_F067E48AD97D4E67 , REFERENCE_F067E48AD97D4E67 , NATIVE_075F7A7423541010 , RUST_075F7A7423541010 , REFERENCE_075F7A7423541010] , } , } ,);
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
