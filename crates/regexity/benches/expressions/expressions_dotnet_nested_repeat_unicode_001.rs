//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_nested_repeat_unicode_001";
regexity::regex!(Native0, "/capitulo-(\\d+)(-al-(\\d+))?", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "/capitulo-(\\d+)(-al-(\\d+))?", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\%(?<var>[\\w.]+)(\\?\\?(?<default>[\\w.]+))?",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\%(?<var>[\\w.]+)(\\?\\?(?<default>[\\w.]+))?",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/?(?<Scope>.*)?",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/?(?<Scope>.*)?",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?ix)\n      \\[\n        (\n          (?:[A-F0-9]{1,4}:){7}[A-F0-9]{1,4}              |\n          (?:[A-F0-9]{1,4}:){1,7}:                         |\n          (?:[A-F0-9]{1,4}:){1,6}:[A-F0-9]{1,4}           |\n          (?:[A-F0-9]{1,4}:){1,5}(?::[A-F0-9]{1,4}){1,2}  |\n          (?:[A-F0-9]{1,4}:){1,4}(?::[A-F0-9]{1,4}){1,3}  |\n          (?:[A-F0-9]{1,4}:){1,3}(?::[A-F0-9]{1,4}){1,4}  |\n          (?:[A-F0-9]{1,4}:){1,2}(?::[A-F0-9]{1,4}){1,5}  |\n          [A-F0-9]{1,4}:(?::[A-F0-9]{1,4}){1,6}           |\n          :(?::[A-F0-9]{1,4}){1,7}                        |\n          (?:[A-F0-9]{1,4}:){6}\\d{1,3}(?:\\.\\d{1,3}){3}    |\n          (?:[A-F0-9]{1,4}:){1,5}:(?:\\d{1,3}\\.){3}\\d{1,3} |\n          (?:[A-F0-9]{1,4}:){1,4}:(?:\\d{1,3}\\.){3}\\d{1,3} |\n          (?:[A-F0-9]{1,4}:){1,3}:(?:\\d{1,3}\\.){3}\\d{1,3} |\n          (?:[A-F0-9]{1,4}:){1,2}:(?:\\d{1,3}\\.){3}\\d{1,3} |\n          [A-F0-9]{1,4}:(?:\\d{1,3}\\.){3}\\d{1,3}           |\n          :(?:\\d{1,3}\\.){3}\\d{1,3}\n        )\n        (?:%\\w+)?                          # optional zone id\n      \\]\n      (?: : (?<port>\\d{1,5}) )?            # optional port",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?ix)\n      \\[\n        (\n          (?:[A-F0-9]{1,4}:){7}[A-F0-9]{1,4}              |\n          (?:[A-F0-9]{1,4}:){1,7}:                         |\n          (?:[A-F0-9]{1,4}:){1,6}:[A-F0-9]{1,4}           |\n          (?:[A-F0-9]{1,4}:){1,5}(?::[A-F0-9]{1,4}){1,2}  |\n          (?:[A-F0-9]{1,4}:){1,4}(?::[A-F0-9]{1,4}){1,3}  |\n          (?:[A-F0-9]{1,4}:){1,3}(?::[A-F0-9]{1,4}){1,4}  |\n          (?:[A-F0-9]{1,4}:){1,2}(?::[A-F0-9]{1,4}){1,5}  |\n          [A-F0-9]{1,4}:(?::[A-F0-9]{1,4}){1,6}           |\n          :(?::[A-F0-9]{1,4}){1,7}                        |\n          (?:[A-F0-9]{1,4}:){6}\\d{1,3}(?:\\.\\d{1,3}){3}    |\n          (?:[A-F0-9]{1,4}:){1,5}:(?:\\d{1,3}\\.){3}\\d{1,3} |\n          (?:[A-F0-9]{1,4}:){1,4}:(?:\\d{1,3}\\.){3}\\d{1,3} |\n          (?:[A-F0-9]{1,4}:){1,3}:(?:\\d{1,3}\\.){3}\\d{1,3} |\n          (?:[A-F0-9]{1,4}:){1,2}:(?:\\d{1,3}\\.){3}\\d{1,3} |\n          [A-F0-9]{1,4}:(?:\\d{1,3}\\.){3}\\d{1,3}           |\n          :(?:\\d{1,3}\\.){3}\\d{1,3}\n        )\n        (?:%\\w+)?                          # optional zone id\n      \\]\n      (?: : (?<port>\\d{1,5}) )?            # optional port",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "# @missing:\\s+([0-9A-F]+)(?:\\.\\.([0-9A-F]+))?;\\s+(\\w+)",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "# @missing:\\s+([0-9A-F]+)(?:\\.\\.([0-9A-F]+))?;\\s+(\\w+)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "<\\w+((\\s+[^\"'>/=\\s\\p{Cc}]+(\\s*=\\s*(?:\".*?\"|'.*?'|[^'\">\\s]+))?)+\\s*|\\s*)/?>",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "<\\w+((\\s+[^\"'>/=\\s\\p{Cc}]+(\\s*=\\s*(?:\".*?\"|'.*?'|[^'\">\\s]+))?)+\\s*|\\s*)/?>",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\(\\d+(?:\\.\\d+)?\\s*(?:GB|MB)\\)",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\(\\d+(?:\\.\\d+)?\\s*(?:GB|MB)\\)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "Stream #\\d+:\\d+(?:\\(.+?\\))?: Video: (?<Codec>.+?) \\(.+?,.+?, (?<Width>\\d+)x(?<Height>\\d+).+?, (?<FPS>\\d+(?:\\.\\d+)?) fps",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "Stream #\\d+:\\d+(?:\\(.+?\\))?: Video: (?<Codec>.+?) \\(.+?,.+?, (?<Width>\\d+)x(?<Height>\\d+).+?, (?<FPS>\\d+(?:\\.\\d+)?) fps",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "Stream #\\d+:\\d+(?:\\(.+?\\))?: Audio: (?<Codec>.+?)(?: \\(|,)",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "Stream #\\d+:\\d+(?:\\(.+?\\))?: Audio: (?<Codec>.+?)(?: \\(|,)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "<link\\s+rel=\"preload\"(\\s+id=\"(?<group>[^\"]+)\")?\\s*[/]?>",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "<link\\s+rel=\"preload\"(\\s+id=\"(?<group>[^\"]+)\")?\\s*[/]?>",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\[remote\\s+\\\"(.+)?\\\"\\]", dialect = DotNet);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\[remote\\s+\\\"(.+)?\\\"\\]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "@\\(\\s*(?<itemname>[_A-Za-z][_\\-0-9a-zA-Z]*)(?<has_transform>\\s*->\\s*'(?<transform>[^']*)')?(?<has_separator>\\s*,\\s*'(?<separator>[^']*)')?\\s*\\)",
    dialect = DotNet
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "@\\(\\s*(?<itemname>[_A-Za-z][_\\-0-9a-zA-Z]*)(?<has_transform>\\s*->\\s*'(?<transform>[^']*)')?(?<has_separator>\\s*,\\s*'(?<separator>[^']*)')?\\s*\\)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "Season\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
    dialect = DotNet
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "Season\\s*[:]*\\s+(\\d+(?:-\\d+)?)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "Season\\s*[:]*\\s+(\\d+).+(?:Episodes?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "Season\\s*[:]*\\s+(\\d+).+(?:Episodes?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "Season\\s*[:]*\\s+(\\d+).+(?:Episodes?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*of\\s*([\\w?])",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "Season\\s*[:]*\\s+(\\d+).+(?:Episodes?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*of\\s*([\\w?])",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "%\\(\\s*((?<name>[_a-zA-Z][_\\-0-9a-zA-Z]*)\\.)?(?<meta>[_a-zA-Z][_\\-0-9a-zA-Z]*)\\s*\\)",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "%\\(\\s*((?<name>[_a-zA-Z][_\\-0-9a-zA-Z]*)\\.)?(?<meta>[_a-zA-Z][_\\-0-9a-zA-Z]*)\\s*\\)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "Cap\\.(\\s+)?(\\d+)", dialect = DotNet);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "Cap\\.(\\s+)?(\\d+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\[Cap\\.(\\s+)?(\\d+)\\]", dialect = DotNet);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\[Cap\\.(\\s+)?(\\d+)\\]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "Сезон\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
    dialect = DotNet
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "Сезон\\s*[:]*\\s+(\\d+(?:-\\d+)?)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "Сезон\\s*[:]*\\s+(\\d+).+(?:Серии|Эпизод|Выпуски)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
    dialect = DotNet
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "Сезон\\s*[:]*\\s+(\\d+).+(?:Серии|Эпизод|Выпуски)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "Сезон\\s*[:]*\\s+(\\d+).+(?:Серии|Эпизод|Выпуски)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*из\\s*([\\w?])",
    dialect = DotNet
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "Сезон\\s*[:]*\\s+(\\d+).+(?:Серии|Эпизод|Выпуски)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*из\\s*([\\w?])",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "Сезон\\s*[:]*\\s+(\\d+).+(?:Серії|Серія|Серій|Епізоди?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
    dialect = DotNet
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "Сезон\\s*[:]*\\s+(\\d+).+(?:Серії|Серія|Серій|Епізоди?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "Сезон\\s*[:]*\\s+(\\d+).+(?:Серії|Серія|Серій|Епізоди?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*з\\s*([\\w?])",
    dialect = DotNet
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "Сезон\\s*[:]*\\s+(\\d+).+(?:Серії|Серія|Серій|Епізоди?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*з\\s*([\\w?])",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(?:(\\w+)=\"([^\"]*)\")+", dialect = DotNet);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(?:(\\w+)=\"([^\"]*)\")+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(p_\\d+_)?", dialect = DotNet);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(p_\\d+_)?", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\n                    # Match colors\n                    (\n                        \\#([0-9a-fA-F]{3,8}) # Hex colors (#RGB, #RRGGBB, #RRGGBBAA)\n                        |rgb\\(\\s*\\d+%\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*\\) # rgb(percent, percent, percent)\n                        |rgba\\(\\s*\\d+%\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*,\\s*\\d+(?:\\.\\d+)?\\s*\\) # rgba(percent, percent, percent, alpha)\n                        |rgb\\(\\s*\\d+\\s*,\\s*\\d+\\s*,\\s*\\d+\\s*\\) # rgb(int, int, int)\n                        |rgba\\(\\s*\\d+\\s*,\\s*\\d+\\s*,\\s*\\d+\\s*,\\s*\\d+(?:\\.\\d+)?\\s*\\) # rgba(int, int, int, alpha)\n                        |hsl\\(\\s*\\d+\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*\\) # hsl(hue, saturation, lightness)\n                        |hsla\\(\\s*\\d+\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*,\\s*\\d+(?:\\.\\d+)?\\s*\\) # hsla(hue, saturation, lightness, alpha)\n                        |hsv\\(\\s*\\d+\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*\\) # hsl(hue, saturation, value)\n                        |hsva\\(\\s*\\d+\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*,\\s*\\d+(?:\\.\\d+)?\\s*\\) # hsla(hue, saturation, value, alpha)\n                        |[a-zA-Z]+ # X11 named colors (e.g., AliceBlue, limegreen)\n    \n                    )\n                    | # Match numbers\n                    (\n                        -?\\d+(?:\\.\\d+)?(?:[eE][+-]?\\d+)?  # Floats or scientific notation\n                    )\n                ",
    dialect = DotNet
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\n                    # Match colors\n                    (\n                        \\#([0-9a-fA-F]{3,8}) # Hex colors (#RGB, #RRGGBB, #RRGGBBAA)\n                        |rgb\\(\\s*\\d+%\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*\\) # rgb(percent, percent, percent)\n                        |rgba\\(\\s*\\d+%\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*,\\s*\\d+(?:\\.\\d+)?\\s*\\) # rgba(percent, percent, percent, alpha)\n                        |rgb\\(\\s*\\d+\\s*,\\s*\\d+\\s*,\\s*\\d+\\s*\\) # rgb(int, int, int)\n                        |rgba\\(\\s*\\d+\\s*,\\s*\\d+\\s*,\\s*\\d+\\s*,\\s*\\d+(?:\\.\\d+)?\\s*\\) # rgba(int, int, int, alpha)\n                        |hsl\\(\\s*\\d+\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*\\) # hsl(hue, saturation, lightness)\n                        |hsla\\(\\s*\\d+\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*,\\s*\\d+(?:\\.\\d+)?\\s*\\) # hsla(hue, saturation, lightness, alpha)\n                        |hsv\\(\\s*\\d+\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*\\) # hsl(hue, saturation, value)\n                        |hsva\\(\\s*\\d+\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*,\\s*\\d+(?:\\.\\d+)?\\s*\\) # hsla(hue, saturation, value, alpha)\n                        |[a-zA-Z]+ # X11 named colors (e.g., AliceBlue, limegreen)\n    \n                    )\n                    | # Match numbers\n                    (\n                        -?\\d+(?:\\.\\d+)?(?:[eE][+-]?\\d+)?  # Floats or scientific notation\n                    )\n                ",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
static ENTRIES: [support::Entry; 26usize] = [
    support::Entry {
        local: 0usize,
        index: 3627usize,
        id: "69c1fa65f827f205",
        pattern: "/capitulo-(\\d+)(-al-(\\d+))?",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Wolfmax4K.cs",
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
        index: 6353usize,
        id: "e4b3ac54a19e7794",
        pattern: "\\%(?<var>[\\w.]+)(\\?\\?(?<default>[\\w.]+))?",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/tools/sqlmetal/src/DbMetal/Utility/EnvironmentExtension.cs",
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
        index: 3653usize,
        id: "cfedfaf6f4f94f08",
        pattern: "/subscriptions/(?<Subscription>.*)/resourceGroups/(?<ResourceGroup>.*)/providers/Microsoft.DocumentDB/databaseAccounts/(?<DatabaseAccount>.*)/?(?<Scope>.*)?",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/CosmosDB/CosmosDB/Helpers/RoleHelper.cs",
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
        index: 1636usize,
        id: "30f6c3e9836f0135",
        pattern: "(?ix)\n      \\[\n        (\n          (?:[A-F0-9]{1,4}:){7}[A-F0-9]{1,4}              |\n          (?:[A-F0-9]{1,4}:){1,7}:                         |\n          (?:[A-F0-9]{1,4}:){1,6}:[A-F0-9]{1,4}           |\n          (?:[A-F0-9]{1,4}:){1,5}(?::[A-F0-9]{1,4}){1,2}  |\n          (?:[A-F0-9]{1,4}:){1,4}(?::[A-F0-9]{1,4}){1,3}  |\n          (?:[A-F0-9]{1,4}:){1,3}(?::[A-F0-9]{1,4}){1,4}  |\n          (?:[A-F0-9]{1,4}:){1,2}(?::[A-F0-9]{1,4}){1,5}  |\n          [A-F0-9]{1,4}:(?::[A-F0-9]{1,4}){1,6}           |\n          :(?::[A-F0-9]{1,4}){1,7}                        |\n          (?:[A-F0-9]{1,4}:){6}\\d{1,3}(?:\\.\\d{1,3}){3}    |\n          (?:[A-F0-9]{1,4}:){1,5}:(?:\\d{1,3}\\.){3}\\d{1,3} |\n          (?:[A-F0-9]{1,4}:){1,4}:(?:\\d{1,3}\\.){3}\\d{1,3} |\n          (?:[A-F0-9]{1,4}:){1,3}:(?:\\d{1,3}\\.){3}\\d{1,3} |\n          (?:[A-F0-9]{1,4}:){1,2}:(?:\\d{1,3}\\.){3}\\d{1,3} |\n          [A-F0-9]{1,4}:(?:\\d{1,3}\\.){3}\\d{1,3}           |\n          :(?:\\d{1,3}\\.){3}\\d{1,3}\n        )\n        (?:%\\w+)?                          # optional zone id\n      \\]\n      (?: : (?<port>\\d{1,5}) )?            # optional port",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/cmdpal/Microsoft.CmdPal.Common/Services/Sanitizer/NetworkRuleProvider.cs",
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
        index: 292usize,
        id: "2338465d2be9c741",
        pattern: "# @missing:\\s+([0-9A-F]+)(?:\\.\\.([0-9A-F]+))?;\\s+(\\w+)",
        engine: ".NET Regex",
        url: "https://github.com/AvaloniaUI/Avalonia/blob/27667c71d0cf90b38bb185f11173788a614d9dd3/src/tools/Avalonia.UnicodeTrieGenerator/UnicodeDataGenerator.cs",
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
        index: 4341usize,
        id: "f666e13ade8fd79b",
        pattern: "<\\w+((\\s+[^\"'>/=\\s\\p{Cc}]+(\\s*=\\s*(?:\".*?\"|'.*?'|[^'\">\\s]+))?)+\\s*|\\s*)/?>",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/Microsoft.PowerShell.Commands.Utility/commands/utility/WebCmdlet/Common/BasicHtmlWebResponseObject.Common.cs",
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
        index: 6530usize,
        id: "8605047fc9ebd264",
        pattern: "\\(\\d+(?:\\.\\d+)?\\s*(?:GB|MB)\\)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Abstract/PublicBrazilianIndexerBase.cs",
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
        index: 5173usize,
        id: "a295859295e3e961",
        pattern: "Stream #\\d+:\\d+(?:\\(.+?\\))?: Video: (?<Codec>.+?) \\(.+?,.+?, (?<Width>\\d+)x(?<Height>\\d+).+?, (?<FPS>\\d+(?:\\.\\d+)?) fps",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.HelpersLib/Media/FFmpegCLIManager.cs",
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
        index: 5172usize,
        id: "6e10ed4e0010448e",
        pattern: "Stream #\\d+:\\d+(?:\\(.+?\\))?: Audio: (?<Codec>.+?)(?: \\(|,)",
        engine: ".NET Regex",
        url: "https://github.com/ShareX/ShareX/blob/20048db1370f59cf26d6aa86fa7bee4ee8ec49aa/ShareX.HelpersLib/Media/FFmpegCLIManager.cs",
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
        index: 4416usize,
        id: "0888dbd7acba8cf5",
        pattern: "<link\\s+rel=\"preload\"(\\s+id=\"(?<group>[^\"]+)\")?\\s*[/]?>",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/StaticWebAssetsSdk/Tasks/OverrideHtmlAssetPlaceholders.cs",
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
        index: 7455usize,
        id: "2874dd9a650dc244",
        pattern: "\\[remote\\s+\\\"(.+)?\\\"\\]",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Common/Git/GitUtility.cs",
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
        index: 4555usize,
        id: "adf9bb449982545e",
        pattern: "@\\(\\s*(?<itemname>[_A-Za-z][_\\-0-9a-zA-Z]*)(?<has_transform>\\s*->\\s*'(?<transform>[^']*)')?(?<has_separator>\\s*,\\s*'(?<separator>[^']*)')?\\s*\\)",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/Microsoft.Build.Engine/Microsoft.Build.BuildEngine/Expression.cs",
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
        index: 5151usize,
        id: "c017bec919529a96",
        pattern: "Season\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Toloka.cs",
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
        index: 5152usize,
        id: "be040f41fc186e98",
        pattern: "Season\\s*[:]*\\s+(\\d+).+(?:Episodes?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Toloka.cs",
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
        index: 5153usize,
        id: "e29b584aac26d918",
        pattern: "Season\\s*[:]*\\s+(\\d+).+(?:Episodes?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*of\\s*([\\w?])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Toloka.cs",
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
        index: 407usize,
        id: "f5c4abbc64919e17",
        pattern: "%\\(\\s*((?<name>[_a-zA-Z][_\\-0-9a-zA-Z]*)\\.)?(?<meta>[_a-zA-Z][_\\-0-9a-zA-Z]*)\\s*\\)",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/Microsoft.Build.Engine/Microsoft.Build.BuildEngine/Expression.cs",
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
        index: 4761usize,
        id: "0d0b1cbb4353e245",
        pattern: "Cap\\.(\\s+)?(\\d+)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Wolfmax4K.cs",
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
        index: 7380usize,
        id: "a0b92bcab295fc07",
        pattern: "\\[Cap\\.(\\s+)?(\\d+)\\]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Wolfmax4K.cs",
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
        index: 13985usize,
        id: "f7fc10b89ab93083",
        pattern: "Сезон\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
        index: 13987usize,
        id: "489890a0b021431d",
        pattern: "Сезон\\s*[:]*\\s+(\\d+).+(?:Серии|Эпизод|Выпуски)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
        index: 13988usize,
        id: "8c8d576c1ff30fe7",
        pattern: "Сезон\\s*[:]*\\s+(\\d+).+(?:Серии|Эпизод|Выпуски)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*из\\s*([\\w?])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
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
        index: 13989usize,
        id: "e17fc4d34930efa6",
        pattern: "Сезон\\s*[:]*\\s+(\\d+).+(?:Серії|Серія|Серій|Епізоди?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Toloka.cs",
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
        index: 13990usize,
        id: "24e4f6a0f7697b32",
        pattern: "Сезон\\s*[:]*\\s+(\\d+).+(?:Серії|Серія|Серій|Епізоди?)+\\s*[:]*\\s+(\\d+(?:-\\d+)?)\\s*з\\s*([\\w?])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Toloka.cs",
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
        index: 866usize,
        id: "ef43159595faa6b1",
        pattern: "(?:(\\w+)=\"([^\"]*)\")+",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Accounts/Authentication/Utilities/ClaimsChallengeUtilities.cs",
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
        index: 3164usize,
        id: "bb88eff2c39bb1a4",
        pattern: "(p_\\d+_)?",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/runtime/blob/cd254340926a9de135f596224d5d4daff12c2395/src/mono/tools/jitdiff/jitdiff.cs",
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
        index: 1usize,
        id: "4d9d8f62ad547d0b",
        pattern: "\n                    # Match colors\n                    (\n                        \\#([0-9a-fA-F]{3,8}) # Hex colors (#RGB, #RRGGBB, #RRGGBBAA)\n                        |rgb\\(\\s*\\d+%\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*\\) # rgb(percent, percent, percent)\n                        |rgba\\(\\s*\\d+%\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*,\\s*\\d+(?:\\.\\d+)?\\s*\\) # rgba(percent, percent, percent, alpha)\n                        |rgb\\(\\s*\\d+\\s*,\\s*\\d+\\s*,\\s*\\d+\\s*\\) # rgb(int, int, int)\n                        |rgba\\(\\s*\\d+\\s*,\\s*\\d+\\s*,\\s*\\d+\\s*,\\s*\\d+(?:\\.\\d+)?\\s*\\) # rgba(int, int, int, alpha)\n                        |hsl\\(\\s*\\d+\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*\\) # hsl(hue, saturation, lightness)\n                        |hsla\\(\\s*\\d+\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*,\\s*\\d+(?:\\.\\d+)?\\s*\\) # hsla(hue, saturation, lightness, alpha)\n                        |hsv\\(\\s*\\d+\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*\\) # hsl(hue, saturation, value)\n                        |hsva\\(\\s*\\d+\\s*,\\s*\\d+%\\s*,\\s*\\d+%\\s*,\\s*\\d+(?:\\.\\d+)?\\s*\\) # hsla(hue, saturation, value, alpha)\n                        |[a-zA-Z]+ # X11 named colors (e.g., AliceBlue, limegreen)\n    \n                    )\n                    | # Match numbers\n                    (\n                        -?\\d+(?:\\.\\d+)?(?:[eE][+-]?\\d+)?  # Floats or scientific notation\n                    )\n                ",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/maui/blob/90afade36f072e82f5918ebaf91427fb42310caa/src/Controls/src/Core/ShadowTypeConverter.cs",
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
];
mod measurements {
    use super::*;
    fn setup_native_69c1fa65f827f205(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69C1FA65F827F205,
        GROUP_NAME,
        "count_dotnet_capitulo_d_al_d_69c1fa65f827f205"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69c1fa65f827f205)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69c1fa65f827f205)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69c1fa65f827f205)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69c1fa65f827f205)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69c1fa65f827f205)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69c1fa65f827f205)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69c1fa65f827f205)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69c1fa65f827f205)]
    #[bench::space_run(args = (8usize), setup = setup_native_69c1fa65f827f205)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69c1fa65f827f205)]
    #[bench::alternating(args = (10usize), setup = setup_native_69c1fa65f827f205)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69c1fa65f827f205)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69c1fa65f827f205)]
    fn native_69c1fa65f827f205(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69c1fa65f827f205"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69c1fa65f827f205(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69C1FA65F827F205,
        GROUP_NAME,
        "count_rust_capitulo_d_al_d_69c1fa65f827f205"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69c1fa65f827f205)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69c1fa65f827f205)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69c1fa65f827f205)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69c1fa65f827f205)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69c1fa65f827f205)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69c1fa65f827f205)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69c1fa65f827f205)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69c1fa65f827f205)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69c1fa65f827f205)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69c1fa65f827f205)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69c1fa65f827f205)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69c1fa65f827f205)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69c1fa65f827f205)]
    fn rust_69c1fa65f827f205(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69c1fa65f827f205"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69c1fa65f827f205(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69C1FA65F827F205,
        GROUP_NAME,
        "count_rust_capitulo_d_al_d_69c1fa65f827f205"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69c1fa65f827f205)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69c1fa65f827f205)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69c1fa65f827f205)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69c1fa65f827f205)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69c1fa65f827f205)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69c1fa65f827f205)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69c1fa65f827f205)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69c1fa65f827f205)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69c1fa65f827f205)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69c1fa65f827f205)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69c1fa65f827f205)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69c1fa65f827f205)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69c1fa65f827f205)]
    fn reference_69c1fa65f827f205(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69c1fa65f827f205"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4b3ac54a19e7794(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4B3AC54A19E7794,
        GROUP_NAME,
        "count_dotnet_var_w_default_w_e4b3ac54a19e7794"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4b3ac54a19e7794)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4b3ac54a19e7794)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4b3ac54a19e7794)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4b3ac54a19e7794)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4b3ac54a19e7794)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4b3ac54a19e7794)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4b3ac54a19e7794)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4b3ac54a19e7794)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4b3ac54a19e7794)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4b3ac54a19e7794)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4b3ac54a19e7794)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4b3ac54a19e7794)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4b3ac54a19e7794)]
    fn native_e4b3ac54a19e7794(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4b3ac54a19e7794"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4b3ac54a19e7794(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4B3AC54A19E7794,
        GROUP_NAME,
        "count_rust_var_w_default_w_e4b3ac54a19e7794"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4b3ac54a19e7794)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4b3ac54a19e7794)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4b3ac54a19e7794)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4b3ac54a19e7794)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4b3ac54a19e7794)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4b3ac54a19e7794)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4b3ac54a19e7794)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4b3ac54a19e7794)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4b3ac54a19e7794)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4b3ac54a19e7794)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4b3ac54a19e7794)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4b3ac54a19e7794)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4b3ac54a19e7794)]
    fn rust_e4b3ac54a19e7794(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4b3ac54a19e7794"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4b3ac54a19e7794(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4B3AC54A19E7794,
        GROUP_NAME,
        "count_rust_var_w_default_w_e4b3ac54a19e7794"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4b3ac54a19e7794)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4b3ac54a19e7794)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4b3ac54a19e7794)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4b3ac54a19e7794)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4b3ac54a19e7794)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4b3ac54a19e7794)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4b3ac54a19e7794)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4b3ac54a19e7794)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4b3ac54a19e7794)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4b3ac54a19e7794)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4b3ac54a19e7794)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4b3ac54a19e7794)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4b3ac54a19e7794)]
    fn reference_e4b3ac54a19e7794(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4b3ac54a19e7794"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cfedfaf6f4f94f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CFEDFAF6F4F94F08,
        GROUP_NAME,
        "count_rust_subscriptions_subscription_r_cfedfaf6f4f94f08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cfedfaf6f4f94f08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cfedfaf6f4f94f08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cfedfaf6f4f94f08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cfedfaf6f4f94f08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cfedfaf6f4f94f08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cfedfaf6f4f94f08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cfedfaf6f4f94f08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cfedfaf6f4f94f08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cfedfaf6f4f94f08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cfedfaf6f4f94f08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cfedfaf6f4f94f08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cfedfaf6f4f94f08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cfedfaf6f4f94f08)]
    fn rust_cfedfaf6f4f94f08(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cfedfaf6f4f94f08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cfedfaf6f4f94f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFEDFAF6F4F94F08,
        GROUP_NAME,
        "count_rust_subscriptions_subscription_r_cfedfaf6f4f94f08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cfedfaf6f4f94f08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cfedfaf6f4f94f08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cfedfaf6f4f94f08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cfedfaf6f4f94f08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cfedfaf6f4f94f08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cfedfaf6f4f94f08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cfedfaf6f4f94f08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cfedfaf6f4f94f08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cfedfaf6f4f94f08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cfedfaf6f4f94f08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cfedfaf6f4f94f08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cfedfaf6f4f94f08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cfedfaf6f4f94f08)]
    fn reference_cfedfaf6f4f94f08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cfedfaf6f4f94f08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_30f6c3e9836f0135(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_30F6C3E9836F0135,
        GROUP_NAME,
        "count_dotnet_ix_a_f0_9_30f6c3e9836f0135"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_30f6c3e9836f0135)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_30f6c3e9836f0135)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_30f6c3e9836f0135)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_30f6c3e9836f0135)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_30f6c3e9836f0135)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_30f6c3e9836f0135)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_30f6c3e9836f0135)]
    #[bench::zero_run(args = (7usize), setup = setup_native_30f6c3e9836f0135)]
    #[bench::space_run(args = (8usize), setup = setup_native_30f6c3e9836f0135)]
    #[bench::newline_run(args = (9usize), setup = setup_native_30f6c3e9836f0135)]
    #[bench::alternating(args = (10usize), setup = setup_native_30f6c3e9836f0135)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_30f6c3e9836f0135)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_30f6c3e9836f0135)]
    fn native_30f6c3e9836f0135(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_30f6c3e9836f0135"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30f6c3e9836f0135(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30F6C3E9836F0135,
        GROUP_NAME,
        "count_rust_ix_a_f0_9_30f6c3e9836f0135"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30f6c3e9836f0135)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30f6c3e9836f0135)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30f6c3e9836f0135)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30f6c3e9836f0135)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30f6c3e9836f0135)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30f6c3e9836f0135)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30f6c3e9836f0135)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30f6c3e9836f0135)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30f6c3e9836f0135)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30f6c3e9836f0135)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30f6c3e9836f0135)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30f6c3e9836f0135)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30f6c3e9836f0135)]
    fn rust_30f6c3e9836f0135(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30f6c3e9836f0135"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30f6c3e9836f0135(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30F6C3E9836F0135,
        GROUP_NAME,
        "count_rust_ix_a_f0_9_30f6c3e9836f0135"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30f6c3e9836f0135)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30f6c3e9836f0135)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30f6c3e9836f0135)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30f6c3e9836f0135)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30f6c3e9836f0135)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30f6c3e9836f0135)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30f6c3e9836f0135)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30f6c3e9836f0135)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30f6c3e9836f0135)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30f6c3e9836f0135)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30f6c3e9836f0135)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30f6c3e9836f0135)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30f6c3e9836f0135)]
    fn reference_30f6c3e9836f0135(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30f6c3e9836f0135"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2338465d2be9c741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2338465D2BE9C741,
        GROUP_NAME,
        "count_dotnet_missing_s_0_9a_2338465d2be9c741"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2338465d2be9c741)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2338465d2be9c741)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2338465d2be9c741)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2338465d2be9c741)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2338465d2be9c741)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2338465d2be9c741)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2338465d2be9c741)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2338465d2be9c741)]
    #[bench::space_run(args = (8usize), setup = setup_native_2338465d2be9c741)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2338465d2be9c741)]
    #[bench::alternating(args = (10usize), setup = setup_native_2338465d2be9c741)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2338465d2be9c741)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2338465d2be9c741)]
    fn native_2338465d2be9c741(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2338465d2be9c741"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2338465d2be9c741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2338465D2BE9C741,
        GROUP_NAME,
        "count_rust_missing_s_0_9a_2338465d2be9c741"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2338465d2be9c741)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2338465d2be9c741)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2338465d2be9c741)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2338465d2be9c741)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2338465d2be9c741)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2338465d2be9c741)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2338465d2be9c741)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2338465d2be9c741)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2338465d2be9c741)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2338465d2be9c741)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2338465d2be9c741)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2338465d2be9c741)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2338465d2be9c741)]
    fn rust_2338465d2be9c741(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2338465d2be9c741"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2338465d2be9c741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2338465D2BE9C741,
        GROUP_NAME,
        "count_rust_missing_s_0_9a_2338465d2be9c741"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2338465d2be9c741)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2338465d2be9c741)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2338465d2be9c741)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2338465d2be9c741)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2338465d2be9c741)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2338465d2be9c741)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2338465d2be9c741)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2338465d2be9c741)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2338465d2be9c741)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2338465d2be9c741)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2338465d2be9c741)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2338465d2be9c741)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2338465d2be9c741)]
    fn reference_2338465d2be9c741(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2338465d2be9c741"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f666e13ade8fd79b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F666E13ADE8FD79B,
        GROUP_NAME,
        "count_dotnet_w_s_s_p_f666e13ade8fd79b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f666e13ade8fd79b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f666e13ade8fd79b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f666e13ade8fd79b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f666e13ade8fd79b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f666e13ade8fd79b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f666e13ade8fd79b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f666e13ade8fd79b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f666e13ade8fd79b)]
    #[bench::space_run(args = (8usize), setup = setup_native_f666e13ade8fd79b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f666e13ade8fd79b)]
    #[bench::alternating(args = (10usize), setup = setup_native_f666e13ade8fd79b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f666e13ade8fd79b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f666e13ade8fd79b)]
    fn native_f666e13ade8fd79b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f666e13ade8fd79b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f666e13ade8fd79b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F666E13ADE8FD79B,
        GROUP_NAME,
        "count_rust_w_s_s_p_f666e13ade8fd79b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f666e13ade8fd79b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f666e13ade8fd79b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f666e13ade8fd79b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f666e13ade8fd79b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f666e13ade8fd79b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f666e13ade8fd79b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f666e13ade8fd79b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f666e13ade8fd79b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f666e13ade8fd79b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f666e13ade8fd79b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f666e13ade8fd79b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f666e13ade8fd79b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f666e13ade8fd79b)]
    fn rust_f666e13ade8fd79b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f666e13ade8fd79b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f666e13ade8fd79b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F666E13ADE8FD79B,
        GROUP_NAME,
        "count_rust_w_s_s_p_f666e13ade8fd79b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f666e13ade8fd79b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f666e13ade8fd79b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f666e13ade8fd79b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f666e13ade8fd79b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f666e13ade8fd79b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f666e13ade8fd79b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f666e13ade8fd79b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f666e13ade8fd79b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f666e13ade8fd79b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f666e13ade8fd79b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f666e13ade8fd79b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f666e13ade8fd79b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f666e13ade8fd79b)]
    fn reference_f666e13ade8fd79b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f666e13ade8fd79b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8605047fc9ebd264(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8605047FC9EBD264,
        GROUP_NAME,
        "count_rust_d_d_s_gb_8605047fc9ebd264"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8605047fc9ebd264)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8605047fc9ebd264)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8605047fc9ebd264)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8605047fc9ebd264)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8605047fc9ebd264)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8605047fc9ebd264)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8605047fc9ebd264)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8605047fc9ebd264)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8605047fc9ebd264)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8605047fc9ebd264)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8605047fc9ebd264)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8605047fc9ebd264)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8605047fc9ebd264)]
    fn rust_8605047fc9ebd264(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8605047fc9ebd264"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8605047fc9ebd264(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8605047FC9EBD264,
        GROUP_NAME,
        "count_rust_d_d_s_gb_8605047fc9ebd264"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8605047fc9ebd264)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8605047fc9ebd264)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8605047fc9ebd264)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8605047fc9ebd264)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8605047fc9ebd264)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8605047fc9ebd264)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8605047fc9ebd264)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8605047fc9ebd264)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8605047fc9ebd264)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8605047fc9ebd264)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8605047fc9ebd264)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8605047fc9ebd264)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8605047fc9ebd264)]
    fn reference_8605047fc9ebd264(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8605047fc9ebd264"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a295859295e3e961(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A295859295E3E961,
        GROUP_NAME,
        "count_dotnet_stream_d_d_video_a295859295e3e961"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a295859295e3e961)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a295859295e3e961)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a295859295e3e961)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a295859295e3e961)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a295859295e3e961)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a295859295e3e961)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a295859295e3e961)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a295859295e3e961)]
    #[bench::space_run(args = (8usize), setup = setup_native_a295859295e3e961)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a295859295e3e961)]
    #[bench::alternating(args = (10usize), setup = setup_native_a295859295e3e961)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a295859295e3e961)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a295859295e3e961)]
    fn native_a295859295e3e961(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a295859295e3e961"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a295859295e3e961(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A295859295E3E961,
        GROUP_NAME,
        "count_rust_stream_d_d_video_a295859295e3e961"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a295859295e3e961)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a295859295e3e961)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a295859295e3e961)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a295859295e3e961)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a295859295e3e961)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a295859295e3e961)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a295859295e3e961)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a295859295e3e961)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a295859295e3e961)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a295859295e3e961)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a295859295e3e961)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a295859295e3e961)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a295859295e3e961)]
    fn rust_a295859295e3e961(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a295859295e3e961"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a295859295e3e961(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A295859295E3E961,
        GROUP_NAME,
        "count_rust_stream_d_d_video_a295859295e3e961"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a295859295e3e961)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a295859295e3e961)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a295859295e3e961)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a295859295e3e961)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a295859295e3e961)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a295859295e3e961)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a295859295e3e961)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a295859295e3e961)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a295859295e3e961)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a295859295e3e961)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a295859295e3e961)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a295859295e3e961)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a295859295e3e961)]
    fn reference_a295859295e3e961(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a295859295e3e961"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e10ed4e0010448e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E10ED4E0010448E,
        GROUP_NAME,
        "count_dotnet_stream_d_d_audio_6e10ed4e0010448e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e10ed4e0010448e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e10ed4e0010448e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e10ed4e0010448e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e10ed4e0010448e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e10ed4e0010448e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e10ed4e0010448e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e10ed4e0010448e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e10ed4e0010448e)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e10ed4e0010448e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e10ed4e0010448e)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e10ed4e0010448e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e10ed4e0010448e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e10ed4e0010448e)]
    fn native_6e10ed4e0010448e(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e10ed4e0010448e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e10ed4e0010448e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E10ED4E0010448E,
        GROUP_NAME,
        "count_rust_stream_d_d_audio_6e10ed4e0010448e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e10ed4e0010448e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e10ed4e0010448e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e10ed4e0010448e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e10ed4e0010448e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e10ed4e0010448e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e10ed4e0010448e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e10ed4e0010448e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e10ed4e0010448e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e10ed4e0010448e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e10ed4e0010448e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e10ed4e0010448e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e10ed4e0010448e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e10ed4e0010448e)]
    fn rust_6e10ed4e0010448e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e10ed4e0010448e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e10ed4e0010448e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E10ED4E0010448E,
        GROUP_NAME,
        "count_rust_stream_d_d_audio_6e10ed4e0010448e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e10ed4e0010448e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e10ed4e0010448e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e10ed4e0010448e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e10ed4e0010448e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e10ed4e0010448e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e10ed4e0010448e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e10ed4e0010448e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e10ed4e0010448e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e10ed4e0010448e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e10ed4e0010448e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e10ed4e0010448e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e10ed4e0010448e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e10ed4e0010448e)]
    fn reference_6e10ed4e0010448e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e10ed4e0010448e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0888dbd7acba8cf5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0888DBD7ACBA8CF5,
        GROUP_NAME,
        "count_rust_link_s_rel_preload_0888dbd7acba8cf5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0888dbd7acba8cf5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0888dbd7acba8cf5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0888dbd7acba8cf5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0888dbd7acba8cf5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0888dbd7acba8cf5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0888dbd7acba8cf5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0888dbd7acba8cf5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0888dbd7acba8cf5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0888dbd7acba8cf5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0888dbd7acba8cf5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0888dbd7acba8cf5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0888dbd7acba8cf5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0888dbd7acba8cf5)]
    fn rust_0888dbd7acba8cf5(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0888dbd7acba8cf5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0888dbd7acba8cf5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0888DBD7ACBA8CF5,
        GROUP_NAME,
        "count_rust_link_s_rel_preload_0888dbd7acba8cf5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0888dbd7acba8cf5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0888dbd7acba8cf5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0888dbd7acba8cf5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0888dbd7acba8cf5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0888dbd7acba8cf5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0888dbd7acba8cf5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0888dbd7acba8cf5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0888dbd7acba8cf5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0888dbd7acba8cf5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0888dbd7acba8cf5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0888dbd7acba8cf5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0888dbd7acba8cf5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0888dbd7acba8cf5)]
    fn reference_0888dbd7acba8cf5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0888dbd7acba8cf5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2874dd9a650dc244(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2874DD9A650DC244,
        GROUP_NAME,
        "count_rust_remote_s_2874dd9a650dc244"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2874dd9a650dc244)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2874dd9a650dc244)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2874dd9a650dc244)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2874dd9a650dc244)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2874dd9a650dc244)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2874dd9a650dc244)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2874dd9a650dc244)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2874dd9a650dc244)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2874dd9a650dc244)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2874dd9a650dc244)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2874dd9a650dc244)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2874dd9a650dc244)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2874dd9a650dc244)]
    fn rust_2874dd9a650dc244(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2874dd9a650dc244"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2874dd9a650dc244(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2874DD9A650DC244,
        GROUP_NAME,
        "count_rust_remote_s_2874dd9a650dc244"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2874dd9a650dc244)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2874dd9a650dc244)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2874dd9a650dc244)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2874dd9a650dc244)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2874dd9a650dc244)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2874dd9a650dc244)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2874dd9a650dc244)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2874dd9a650dc244)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2874dd9a650dc244)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2874dd9a650dc244)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2874dd9a650dc244)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2874dd9a650dc244)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2874dd9a650dc244)]
    fn reference_2874dd9a650dc244(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2874dd9a650dc244"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_adf9bb449982545e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ADF9BB449982545E,
        GROUP_NAME,
        "count_rust_s_itemname_a_za_adf9bb449982545e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_adf9bb449982545e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_adf9bb449982545e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_adf9bb449982545e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_adf9bb449982545e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_adf9bb449982545e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_adf9bb449982545e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_adf9bb449982545e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_adf9bb449982545e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_adf9bb449982545e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_adf9bb449982545e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_adf9bb449982545e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_adf9bb449982545e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_adf9bb449982545e)]
    fn rust_adf9bb449982545e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_adf9bb449982545e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_adf9bb449982545e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADF9BB449982545E,
        GROUP_NAME,
        "count_rust_s_itemname_a_za_adf9bb449982545e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_adf9bb449982545e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_adf9bb449982545e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_adf9bb449982545e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_adf9bb449982545e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_adf9bb449982545e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_adf9bb449982545e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_adf9bb449982545e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_adf9bb449982545e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_adf9bb449982545e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_adf9bb449982545e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_adf9bb449982545e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_adf9bb449982545e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_adf9bb449982545e)]
    fn reference_adf9bb449982545e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_adf9bb449982545e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c017bec919529a96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C017BEC919529A96,
        GROUP_NAME,
        "count_dotnet_season_s_s_d_c017bec919529a96"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c017bec919529a96)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c017bec919529a96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c017bec919529a96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c017bec919529a96)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c017bec919529a96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c017bec919529a96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c017bec919529a96)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c017bec919529a96)]
    #[bench::space_run(args = (8usize), setup = setup_native_c017bec919529a96)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c017bec919529a96)]
    #[bench::alternating(args = (10usize), setup = setup_native_c017bec919529a96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c017bec919529a96)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c017bec919529a96)]
    fn native_c017bec919529a96(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c017bec919529a96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c017bec919529a96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C017BEC919529A96,
        GROUP_NAME,
        "count_rust_season_s_s_d_c017bec919529a96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c017bec919529a96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c017bec919529a96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c017bec919529a96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c017bec919529a96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c017bec919529a96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c017bec919529a96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c017bec919529a96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c017bec919529a96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c017bec919529a96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c017bec919529a96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c017bec919529a96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c017bec919529a96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c017bec919529a96)]
    fn rust_c017bec919529a96(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c017bec919529a96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c017bec919529a96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C017BEC919529A96,
        GROUP_NAME,
        "count_rust_season_s_s_d_c017bec919529a96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c017bec919529a96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c017bec919529a96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c017bec919529a96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c017bec919529a96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c017bec919529a96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c017bec919529a96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c017bec919529a96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c017bec919529a96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c017bec919529a96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c017bec919529a96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c017bec919529a96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c017bec919529a96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c017bec919529a96)]
    fn reference_c017bec919529a96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c017bec919529a96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be040f41fc186e98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE040F41FC186E98,
        GROUP_NAME,
        "count_rust_season_s_s_d_be040f41fc186e98"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be040f41fc186e98)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be040f41fc186e98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be040f41fc186e98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be040f41fc186e98)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be040f41fc186e98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be040f41fc186e98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be040f41fc186e98)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be040f41fc186e98)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be040f41fc186e98)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be040f41fc186e98)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be040f41fc186e98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be040f41fc186e98)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be040f41fc186e98)]
    fn rust_be040f41fc186e98(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be040f41fc186e98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be040f41fc186e98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE040F41FC186E98,
        GROUP_NAME,
        "count_rust_season_s_s_d_be040f41fc186e98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be040f41fc186e98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be040f41fc186e98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be040f41fc186e98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be040f41fc186e98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be040f41fc186e98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be040f41fc186e98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be040f41fc186e98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be040f41fc186e98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be040f41fc186e98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be040f41fc186e98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be040f41fc186e98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be040f41fc186e98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be040f41fc186e98)]
    fn reference_be040f41fc186e98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be040f41fc186e98"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e29b584aac26d918(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E29B584AAC26D918,
        GROUP_NAME,
        "count_dotnet_season_s_s_d_e29b584aac26d918"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e29b584aac26d918)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e29b584aac26d918)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e29b584aac26d918)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e29b584aac26d918)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e29b584aac26d918)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e29b584aac26d918)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e29b584aac26d918)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e29b584aac26d918)]
    #[bench::space_run(args = (8usize), setup = setup_native_e29b584aac26d918)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e29b584aac26d918)]
    #[bench::alternating(args = (10usize), setup = setup_native_e29b584aac26d918)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e29b584aac26d918)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e29b584aac26d918)]
    fn native_e29b584aac26d918(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e29b584aac26d918"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e29b584aac26d918(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E29B584AAC26D918,
        GROUP_NAME,
        "count_rust_season_s_s_d_e29b584aac26d918"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e29b584aac26d918)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e29b584aac26d918)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e29b584aac26d918)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e29b584aac26d918)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e29b584aac26d918)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e29b584aac26d918)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e29b584aac26d918)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e29b584aac26d918)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e29b584aac26d918)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e29b584aac26d918)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e29b584aac26d918)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e29b584aac26d918)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e29b584aac26d918)]
    fn rust_e29b584aac26d918(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e29b584aac26d918"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e29b584aac26d918(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E29B584AAC26D918,
        GROUP_NAME,
        "count_rust_season_s_s_d_e29b584aac26d918"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e29b584aac26d918)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e29b584aac26d918)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e29b584aac26d918)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e29b584aac26d918)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e29b584aac26d918)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e29b584aac26d918)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e29b584aac26d918)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e29b584aac26d918)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e29b584aac26d918)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e29b584aac26d918)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e29b584aac26d918)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e29b584aac26d918)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e29b584aac26d918)]
    fn reference_e29b584aac26d918(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e29b584aac26d918"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5c4abbc64919e17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5C4ABBC64919E17,
        GROUP_NAME,
        "count_rust_s_name_a_za_f5c4abbc64919e17"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5c4abbc64919e17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5c4abbc64919e17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5c4abbc64919e17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5c4abbc64919e17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5c4abbc64919e17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5c4abbc64919e17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5c4abbc64919e17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5c4abbc64919e17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5c4abbc64919e17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5c4abbc64919e17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5c4abbc64919e17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5c4abbc64919e17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5c4abbc64919e17)]
    fn rust_f5c4abbc64919e17(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5c4abbc64919e17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5c4abbc64919e17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5C4ABBC64919E17,
        GROUP_NAME,
        "count_rust_s_name_a_za_f5c4abbc64919e17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5c4abbc64919e17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5c4abbc64919e17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5c4abbc64919e17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5c4abbc64919e17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5c4abbc64919e17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5c4abbc64919e17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5c4abbc64919e17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5c4abbc64919e17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5c4abbc64919e17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5c4abbc64919e17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5c4abbc64919e17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5c4abbc64919e17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5c4abbc64919e17)]
    fn reference_f5c4abbc64919e17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5c4abbc64919e17"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0d0b1cbb4353e245(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0D0B1CBB4353E245,
        GROUP_NAME,
        "count_dotnet_cap_s_d_0d0b1cbb4353e245"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0d0b1cbb4353e245)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0d0b1cbb4353e245)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0d0b1cbb4353e245)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0d0b1cbb4353e245)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0d0b1cbb4353e245)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0d0b1cbb4353e245)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0d0b1cbb4353e245)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0d0b1cbb4353e245)]
    #[bench::space_run(args = (8usize), setup = setup_native_0d0b1cbb4353e245)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0d0b1cbb4353e245)]
    #[bench::alternating(args = (10usize), setup = setup_native_0d0b1cbb4353e245)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0d0b1cbb4353e245)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0d0b1cbb4353e245)]
    fn native_0d0b1cbb4353e245(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0d0b1cbb4353e245"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d0b1cbb4353e245(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D0B1CBB4353E245,
        GROUP_NAME,
        "count_rust_cap_s_d_0d0b1cbb4353e245"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d0b1cbb4353e245)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d0b1cbb4353e245)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d0b1cbb4353e245)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d0b1cbb4353e245)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d0b1cbb4353e245)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d0b1cbb4353e245)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d0b1cbb4353e245)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d0b1cbb4353e245)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d0b1cbb4353e245)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d0b1cbb4353e245)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d0b1cbb4353e245)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d0b1cbb4353e245)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d0b1cbb4353e245)]
    fn rust_0d0b1cbb4353e245(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d0b1cbb4353e245"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d0b1cbb4353e245(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D0B1CBB4353E245,
        GROUP_NAME,
        "count_rust_cap_s_d_0d0b1cbb4353e245"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d0b1cbb4353e245)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d0b1cbb4353e245)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d0b1cbb4353e245)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d0b1cbb4353e245)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d0b1cbb4353e245)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d0b1cbb4353e245)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d0b1cbb4353e245)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d0b1cbb4353e245)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d0b1cbb4353e245)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d0b1cbb4353e245)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d0b1cbb4353e245)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d0b1cbb4353e245)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d0b1cbb4353e245)]
    fn reference_0d0b1cbb4353e245(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d0b1cbb4353e245"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a0b92bcab295fc07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A0B92BCAB295FC07,
        GROUP_NAME,
        "count_dotnet_cap_s_d_a0b92bcab295fc07"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a0b92bcab295fc07)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a0b92bcab295fc07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a0b92bcab295fc07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a0b92bcab295fc07)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a0b92bcab295fc07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a0b92bcab295fc07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a0b92bcab295fc07)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a0b92bcab295fc07)]
    #[bench::space_run(args = (8usize), setup = setup_native_a0b92bcab295fc07)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a0b92bcab295fc07)]
    #[bench::alternating(args = (10usize), setup = setup_native_a0b92bcab295fc07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a0b92bcab295fc07)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a0b92bcab295fc07)]
    fn native_a0b92bcab295fc07(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a0b92bcab295fc07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0b92bcab295fc07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0B92BCAB295FC07,
        GROUP_NAME,
        "count_rust_cap_s_d_a0b92bcab295fc07"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0b92bcab295fc07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0b92bcab295fc07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0b92bcab295fc07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0b92bcab295fc07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0b92bcab295fc07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0b92bcab295fc07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0b92bcab295fc07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0b92bcab295fc07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0b92bcab295fc07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0b92bcab295fc07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0b92bcab295fc07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0b92bcab295fc07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0b92bcab295fc07)]
    fn rust_a0b92bcab295fc07(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0b92bcab295fc07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0b92bcab295fc07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0B92BCAB295FC07,
        GROUP_NAME,
        "count_rust_cap_s_d_a0b92bcab295fc07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0b92bcab295fc07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0b92bcab295fc07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0b92bcab295fc07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0b92bcab295fc07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0b92bcab295fc07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0b92bcab295fc07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0b92bcab295fc07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0b92bcab295fc07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0b92bcab295fc07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0b92bcab295fc07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0b92bcab295fc07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0b92bcab295fc07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0b92bcab295fc07)]
    fn reference_a0b92bcab295fc07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0b92bcab295fc07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f7fc10b89ab93083(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F7FC10B89AB93083,
        GROUP_NAME,
        "count_dotnet_s_s_d_d_f7fc10b89ab93083"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f7fc10b89ab93083)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f7fc10b89ab93083)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f7fc10b89ab93083)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f7fc10b89ab93083)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f7fc10b89ab93083)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f7fc10b89ab93083)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f7fc10b89ab93083)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f7fc10b89ab93083)]
    #[bench::space_run(args = (8usize), setup = setup_native_f7fc10b89ab93083)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f7fc10b89ab93083)]
    #[bench::alternating(args = (10usize), setup = setup_native_f7fc10b89ab93083)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f7fc10b89ab93083)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f7fc10b89ab93083)]
    fn native_f7fc10b89ab93083(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f7fc10b89ab93083"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7fc10b89ab93083(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7FC10B89AB93083,
        GROUP_NAME,
        "count_rust_s_s_d_d_f7fc10b89ab93083"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7fc10b89ab93083)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7fc10b89ab93083)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7fc10b89ab93083)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7fc10b89ab93083)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7fc10b89ab93083)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7fc10b89ab93083)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7fc10b89ab93083)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7fc10b89ab93083)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7fc10b89ab93083)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7fc10b89ab93083)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7fc10b89ab93083)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7fc10b89ab93083)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7fc10b89ab93083)]
    fn rust_f7fc10b89ab93083(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7fc10b89ab93083"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7fc10b89ab93083(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7FC10B89AB93083,
        GROUP_NAME,
        "count_rust_s_s_d_d_f7fc10b89ab93083"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7fc10b89ab93083)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7fc10b89ab93083)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7fc10b89ab93083)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7fc10b89ab93083)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7fc10b89ab93083)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7fc10b89ab93083)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7fc10b89ab93083)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7fc10b89ab93083)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7fc10b89ab93083)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7fc10b89ab93083)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7fc10b89ab93083)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7fc10b89ab93083)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7fc10b89ab93083)]
    fn reference_f7fc10b89ab93083(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7fc10b89ab93083"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_489890a0b021431d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_489890A0B021431D,
        GROUP_NAME,
        "count_rust_s_s_d_s_489890a0b021431d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_489890a0b021431d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_489890a0b021431d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_489890a0b021431d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_489890a0b021431d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_489890a0b021431d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_489890a0b021431d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_489890a0b021431d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_489890a0b021431d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_489890a0b021431d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_489890a0b021431d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_489890a0b021431d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_489890a0b021431d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_489890a0b021431d)]
    fn rust_489890a0b021431d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_489890a0b021431d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_489890a0b021431d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_489890A0B021431D,
        GROUP_NAME,
        "count_rust_s_s_d_s_489890a0b021431d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_489890a0b021431d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_489890a0b021431d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_489890a0b021431d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_489890a0b021431d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_489890a0b021431d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_489890a0b021431d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_489890a0b021431d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_489890a0b021431d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_489890a0b021431d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_489890a0b021431d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_489890a0b021431d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_489890a0b021431d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_489890a0b021431d)]
    fn reference_489890a0b021431d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_489890a0b021431d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c8d576c1ff30fe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C8D576C1FF30FE7,
        GROUP_NAME,
        "count_dotnet_s_s_d_s_8c8d576c1ff30fe7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c8d576c1ff30fe7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c8d576c1ff30fe7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c8d576c1ff30fe7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c8d576c1ff30fe7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c8d576c1ff30fe7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c8d576c1ff30fe7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c8d576c1ff30fe7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c8d576c1ff30fe7)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c8d576c1ff30fe7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c8d576c1ff30fe7)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c8d576c1ff30fe7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c8d576c1ff30fe7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c8d576c1ff30fe7)]
    fn native_8c8d576c1ff30fe7(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c8d576c1ff30fe7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c8d576c1ff30fe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C8D576C1FF30FE7,
        GROUP_NAME,
        "count_rust_s_s_d_s_8c8d576c1ff30fe7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c8d576c1ff30fe7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c8d576c1ff30fe7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c8d576c1ff30fe7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c8d576c1ff30fe7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c8d576c1ff30fe7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c8d576c1ff30fe7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c8d576c1ff30fe7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c8d576c1ff30fe7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c8d576c1ff30fe7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c8d576c1ff30fe7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c8d576c1ff30fe7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c8d576c1ff30fe7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c8d576c1ff30fe7)]
    fn rust_8c8d576c1ff30fe7(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c8d576c1ff30fe7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c8d576c1ff30fe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C8D576C1FF30FE7,
        GROUP_NAME,
        "count_rust_s_s_d_s_8c8d576c1ff30fe7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c8d576c1ff30fe7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c8d576c1ff30fe7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c8d576c1ff30fe7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c8d576c1ff30fe7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c8d576c1ff30fe7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c8d576c1ff30fe7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c8d576c1ff30fe7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c8d576c1ff30fe7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c8d576c1ff30fe7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c8d576c1ff30fe7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c8d576c1ff30fe7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c8d576c1ff30fe7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c8d576c1ff30fe7)]
    fn reference_8c8d576c1ff30fe7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c8d576c1ff30fe7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e17fc4d34930efa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E17FC4D34930EFA6,
        GROUP_NAME,
        "count_rust_s_s_d_s_e17fc4d34930efa6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e17fc4d34930efa6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e17fc4d34930efa6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e17fc4d34930efa6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e17fc4d34930efa6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e17fc4d34930efa6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e17fc4d34930efa6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e17fc4d34930efa6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e17fc4d34930efa6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e17fc4d34930efa6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e17fc4d34930efa6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e17fc4d34930efa6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e17fc4d34930efa6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e17fc4d34930efa6)]
    fn rust_e17fc4d34930efa6(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e17fc4d34930efa6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e17fc4d34930efa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E17FC4D34930EFA6,
        GROUP_NAME,
        "count_rust_s_s_d_s_e17fc4d34930efa6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e17fc4d34930efa6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e17fc4d34930efa6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e17fc4d34930efa6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e17fc4d34930efa6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e17fc4d34930efa6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e17fc4d34930efa6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e17fc4d34930efa6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e17fc4d34930efa6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e17fc4d34930efa6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e17fc4d34930efa6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e17fc4d34930efa6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e17fc4d34930efa6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e17fc4d34930efa6)]
    fn reference_e17fc4d34930efa6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e17fc4d34930efa6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_24e4f6a0f7697b32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_24E4F6A0F7697B32,
        GROUP_NAME,
        "count_dotnet_s_s_d_s_24e4f6a0f7697b32"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_24e4f6a0f7697b32)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_24e4f6a0f7697b32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_24e4f6a0f7697b32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_24e4f6a0f7697b32)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_24e4f6a0f7697b32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_24e4f6a0f7697b32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_24e4f6a0f7697b32)]
    #[bench::zero_run(args = (7usize), setup = setup_native_24e4f6a0f7697b32)]
    #[bench::space_run(args = (8usize), setup = setup_native_24e4f6a0f7697b32)]
    #[bench::newline_run(args = (9usize), setup = setup_native_24e4f6a0f7697b32)]
    #[bench::alternating(args = (10usize), setup = setup_native_24e4f6a0f7697b32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_24e4f6a0f7697b32)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_24e4f6a0f7697b32)]
    fn native_24e4f6a0f7697b32(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_24e4f6a0f7697b32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24e4f6a0f7697b32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24E4F6A0F7697B32,
        GROUP_NAME,
        "count_rust_s_s_d_s_24e4f6a0f7697b32"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24e4f6a0f7697b32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24e4f6a0f7697b32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24e4f6a0f7697b32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24e4f6a0f7697b32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24e4f6a0f7697b32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24e4f6a0f7697b32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24e4f6a0f7697b32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24e4f6a0f7697b32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24e4f6a0f7697b32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24e4f6a0f7697b32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24e4f6a0f7697b32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24e4f6a0f7697b32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24e4f6a0f7697b32)]
    fn rust_24e4f6a0f7697b32(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24e4f6a0f7697b32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24e4f6a0f7697b32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24E4F6A0F7697B32,
        GROUP_NAME,
        "count_rust_s_s_d_s_24e4f6a0f7697b32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24e4f6a0f7697b32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24e4f6a0f7697b32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24e4f6a0f7697b32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24e4f6a0f7697b32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24e4f6a0f7697b32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24e4f6a0f7697b32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24e4f6a0f7697b32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24e4f6a0f7697b32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24e4f6a0f7697b32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24e4f6a0f7697b32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24e4f6a0f7697b32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24e4f6a0f7697b32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24e4f6a0f7697b32)]
    fn reference_24e4f6a0f7697b32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24e4f6a0f7697b32"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef43159595faa6b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EF43159595FAA6B1, GROUP_NAME, "count_dotnet_w_ef43159595faa6b1")]
    #[bench::empty(args = (0usize), setup = setup_native_ef43159595faa6b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef43159595faa6b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef43159595faa6b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef43159595faa6b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef43159595faa6b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef43159595faa6b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef43159595faa6b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef43159595faa6b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef43159595faa6b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef43159595faa6b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef43159595faa6b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef43159595faa6b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef43159595faa6b1)]
    fn native_ef43159595faa6b1(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef43159595faa6b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef43159595faa6b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EF43159595FAA6B1, GROUP_NAME, "count_rust_w_ef43159595faa6b1")]
    #[bench::empty(args = (0usize), setup = setup_rust_ef43159595faa6b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef43159595faa6b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef43159595faa6b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef43159595faa6b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef43159595faa6b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef43159595faa6b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef43159595faa6b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef43159595faa6b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef43159595faa6b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef43159595faa6b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef43159595faa6b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef43159595faa6b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef43159595faa6b1)]
    fn rust_ef43159595faa6b1(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef43159595faa6b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef43159595faa6b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF43159595FAA6B1,
        GROUP_NAME,
        "count_rust_w_ef43159595faa6b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef43159595faa6b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef43159595faa6b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef43159595faa6b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef43159595faa6b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef43159595faa6b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef43159595faa6b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef43159595faa6b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef43159595faa6b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef43159595faa6b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef43159595faa6b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef43159595faa6b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef43159595faa6b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef43159595faa6b1)]
    fn reference_ef43159595faa6b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef43159595faa6b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb88eff2c39bb1a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB88EFF2C39BB1A4,
        GROUP_NAME,
        "count_dotnet_p_d_bb88eff2c39bb1a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb88eff2c39bb1a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb88eff2c39bb1a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb88eff2c39bb1a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb88eff2c39bb1a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb88eff2c39bb1a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb88eff2c39bb1a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb88eff2c39bb1a4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb88eff2c39bb1a4)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb88eff2c39bb1a4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb88eff2c39bb1a4)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb88eff2c39bb1a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb88eff2c39bb1a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb88eff2c39bb1a4)]
    fn native_bb88eff2c39bb1a4(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb88eff2c39bb1a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb88eff2c39bb1a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BB88EFF2C39BB1A4, GROUP_NAME, "count_rust_p_d_bb88eff2c39bb1a4")]
    #[bench::empty(args = (0usize), setup = setup_rust_bb88eff2c39bb1a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb88eff2c39bb1a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb88eff2c39bb1a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb88eff2c39bb1a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb88eff2c39bb1a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb88eff2c39bb1a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb88eff2c39bb1a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb88eff2c39bb1a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb88eff2c39bb1a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb88eff2c39bb1a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb88eff2c39bb1a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb88eff2c39bb1a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb88eff2c39bb1a4)]
    fn rust_bb88eff2c39bb1a4(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb88eff2c39bb1a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb88eff2c39bb1a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB88EFF2C39BB1A4,
        GROUP_NAME,
        "count_rust_p_d_bb88eff2c39bb1a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb88eff2c39bb1a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb88eff2c39bb1a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb88eff2c39bb1a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb88eff2c39bb1a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb88eff2c39bb1a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb88eff2c39bb1a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb88eff2c39bb1a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb88eff2c39bb1a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb88eff2c39bb1a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb88eff2c39bb1a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb88eff2c39bb1a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb88eff2c39bb1a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb88eff2c39bb1a4)]
    fn reference_bb88eff2c39bb1a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb88eff2c39bb1a4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d9d8f62ad547d0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D9D8F62AD547D0B,
        GROUP_NAME,
        "count_dotnet_match_colors_0_9a_4d9d8f62ad547d0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d9d8f62ad547d0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d9d8f62ad547d0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d9d8f62ad547d0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d9d8f62ad547d0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d9d8f62ad547d0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d9d8f62ad547d0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d9d8f62ad547d0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d9d8f62ad547d0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d9d8f62ad547d0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d9d8f62ad547d0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d9d8f62ad547d0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d9d8f62ad547d0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d9d8f62ad547d0b)]
    fn native_4d9d8f62ad547d0b(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d9d8f62ad547d0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d9d8f62ad547d0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D9D8F62AD547D0B,
        GROUP_NAME,
        "count_rust_match_colors_0_9a_4d9d8f62ad547d0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d9d8f62ad547d0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d9d8f62ad547d0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d9d8f62ad547d0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d9d8f62ad547d0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d9d8f62ad547d0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d9d8f62ad547d0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d9d8f62ad547d0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d9d8f62ad547d0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d9d8f62ad547d0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d9d8f62ad547d0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d9d8f62ad547d0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d9d8f62ad547d0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d9d8f62ad547d0b)]
    fn rust_4d9d8f62ad547d0b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d9d8f62ad547d0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d9d8f62ad547d0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D9D8F62AD547D0B,
        GROUP_NAME,
        "count_rust_match_colors_0_9a_4d9d8f62ad547d0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d9d8f62ad547d0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d9d8f62ad547d0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d9d8f62ad547d0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d9d8f62ad547d0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d9d8f62ad547d0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d9d8f62ad547d0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d9d8f62ad547d0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d9d8f62ad547d0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d9d8f62ad547d0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d9d8f62ad547d0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d9d8f62ad547d0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d9d8f62ad547d0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d9d8f62ad547d0b)]
    fn reference_4d9d8f62ad547d0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d9d8f62ad547d0b"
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
                criterion::BenchmarkId::new(NATIVE_69C1FA65F827F205.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69c1fa65f827f205(regime);
                    bencher.iter(|| native_69c1fa65f827f205(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69C1FA65F827F205.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69c1fa65f827f205(regime);
                    bencher.iter(|| rust_69c1fa65f827f205(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69C1FA65F827F205.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69c1fa65f827f205(regime);
                    bencher.iter(|| reference_69c1fa65f827f205(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4B3AC54A19E7794.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4b3ac54a19e7794(regime);
                    bencher.iter(|| native_e4b3ac54a19e7794(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4B3AC54A19E7794.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4b3ac54a19e7794(regime);
                    bencher.iter(|| rust_e4b3ac54a19e7794(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4B3AC54A19E7794.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4b3ac54a19e7794(regime);
                    bencher.iter(|| reference_e4b3ac54a19e7794(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFEDFAF6F4F94F08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cfedfaf6f4f94f08(regime);
                    bencher.iter(|| rust_cfedfaf6f4f94f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFEDFAF6F4F94F08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cfedfaf6f4f94f08(regime);
                    bencher.iter(|| reference_cfedfaf6f4f94f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_30F6C3E9836F0135.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_30f6c3e9836f0135(regime);
                    bencher.iter(|| native_30f6c3e9836f0135(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30F6C3E9836F0135.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30f6c3e9836f0135(regime);
                    bencher.iter(|| rust_30f6c3e9836f0135(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30F6C3E9836F0135.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30f6c3e9836f0135(regime);
                    bencher.iter(|| reference_30f6c3e9836f0135(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2338465D2BE9C741.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2338465d2be9c741(regime);
                    bencher.iter(|| native_2338465d2be9c741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2338465D2BE9C741.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2338465d2be9c741(regime);
                    bencher.iter(|| rust_2338465d2be9c741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2338465D2BE9C741.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2338465d2be9c741(regime);
                    bencher.iter(|| reference_2338465d2be9c741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F666E13ADE8FD79B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f666e13ade8fd79b(regime);
                    bencher.iter(|| native_f666e13ade8fd79b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F666E13ADE8FD79B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f666e13ade8fd79b(regime);
                    bencher.iter(|| rust_f666e13ade8fd79b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F666E13ADE8FD79B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f666e13ade8fd79b(regime);
                    bencher.iter(|| reference_f666e13ade8fd79b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8605047FC9EBD264.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8605047fc9ebd264(regime);
                    bencher.iter(|| rust_8605047fc9ebd264(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8605047FC9EBD264.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8605047fc9ebd264(regime);
                    bencher.iter(|| reference_8605047fc9ebd264(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A295859295E3E961.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a295859295e3e961(regime);
                    bencher.iter(|| native_a295859295e3e961(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A295859295E3E961.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a295859295e3e961(regime);
                    bencher.iter(|| rust_a295859295e3e961(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A295859295E3E961.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a295859295e3e961(regime);
                    bencher.iter(|| reference_a295859295e3e961(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E10ED4E0010448E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e10ed4e0010448e(regime);
                    bencher.iter(|| native_6e10ed4e0010448e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E10ED4E0010448E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e10ed4e0010448e(regime);
                    bencher.iter(|| rust_6e10ed4e0010448e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E10ED4E0010448E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e10ed4e0010448e(regime);
                    bencher.iter(|| reference_6e10ed4e0010448e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0888DBD7ACBA8CF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0888dbd7acba8cf5(regime);
                    bencher.iter(|| rust_0888dbd7acba8cf5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0888DBD7ACBA8CF5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0888dbd7acba8cf5(regime);
                    bencher.iter(|| reference_0888dbd7acba8cf5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2874DD9A650DC244.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2874dd9a650dc244(regime);
                    bencher.iter(|| rust_2874dd9a650dc244(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2874DD9A650DC244.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2874dd9a650dc244(regime);
                    bencher.iter(|| reference_2874dd9a650dc244(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADF9BB449982545E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_adf9bb449982545e(regime);
                    bencher.iter(|| rust_adf9bb449982545e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADF9BB449982545E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_adf9bb449982545e(regime);
                    bencher.iter(|| reference_adf9bb449982545e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C017BEC919529A96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c017bec919529a96(regime);
                    bencher.iter(|| native_c017bec919529a96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C017BEC919529A96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c017bec919529a96(regime);
                    bencher.iter(|| rust_c017bec919529a96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C017BEC919529A96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c017bec919529a96(regime);
                    bencher.iter(|| reference_c017bec919529a96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE040F41FC186E98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be040f41fc186e98(regime);
                    bencher.iter(|| rust_be040f41fc186e98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE040F41FC186E98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be040f41fc186e98(regime);
                    bencher.iter(|| reference_be040f41fc186e98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E29B584AAC26D918.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e29b584aac26d918(regime);
                    bencher.iter(|| native_e29b584aac26d918(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E29B584AAC26D918.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e29b584aac26d918(regime);
                    bencher.iter(|| rust_e29b584aac26d918(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E29B584AAC26D918.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e29b584aac26d918(regime);
                    bencher.iter(|| reference_e29b584aac26d918(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5C4ABBC64919E17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5c4abbc64919e17(regime);
                    bencher.iter(|| rust_f5c4abbc64919e17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5C4ABBC64919E17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5c4abbc64919e17(regime);
                    bencher.iter(|| reference_f5c4abbc64919e17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0D0B1CBB4353E245.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0d0b1cbb4353e245(regime);
                    bencher.iter(|| native_0d0b1cbb4353e245(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D0B1CBB4353E245.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d0b1cbb4353e245(regime);
                    bencher.iter(|| rust_0d0b1cbb4353e245(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D0B1CBB4353E245.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d0b1cbb4353e245(regime);
                    bencher.iter(|| reference_0d0b1cbb4353e245(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A0B92BCAB295FC07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a0b92bcab295fc07(regime);
                    bencher.iter(|| native_a0b92bcab295fc07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0B92BCAB295FC07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0b92bcab295fc07(regime);
                    bencher.iter(|| rust_a0b92bcab295fc07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0B92BCAB295FC07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0b92bcab295fc07(regime);
                    bencher.iter(|| reference_a0b92bcab295fc07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F7FC10B89AB93083.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f7fc10b89ab93083(regime);
                    bencher.iter(|| native_f7fc10b89ab93083(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7FC10B89AB93083.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7fc10b89ab93083(regime);
                    bencher.iter(|| rust_f7fc10b89ab93083(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7FC10B89AB93083.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7fc10b89ab93083(regime);
                    bencher.iter(|| reference_f7fc10b89ab93083(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_489890A0B021431D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_489890a0b021431d(regime);
                    bencher.iter(|| rust_489890a0b021431d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_489890A0B021431D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_489890a0b021431d(regime);
                    bencher.iter(|| reference_489890a0b021431d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C8D576C1FF30FE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c8d576c1ff30fe7(regime);
                    bencher.iter(|| native_8c8d576c1ff30fe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C8D576C1FF30FE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c8d576c1ff30fe7(regime);
                    bencher.iter(|| rust_8c8d576c1ff30fe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C8D576C1FF30FE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c8d576c1ff30fe7(regime);
                    bencher.iter(|| reference_8c8d576c1ff30fe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E17FC4D34930EFA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e17fc4d34930efa6(regime);
                    bencher.iter(|| rust_e17fc4d34930efa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E17FC4D34930EFA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e17fc4d34930efa6(regime);
                    bencher.iter(|| reference_e17fc4d34930efa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_24E4F6A0F7697B32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_24e4f6a0f7697b32(regime);
                    bencher.iter(|| native_24e4f6a0f7697b32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24E4F6A0F7697B32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24e4f6a0f7697b32(regime);
                    bencher.iter(|| rust_24e4f6a0f7697b32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24E4F6A0F7697B32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24e4f6a0f7697b32(regime);
                    bencher.iter(|| reference_24e4f6a0f7697b32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF43159595FAA6B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef43159595faa6b1(regime);
                    bencher.iter(|| native_ef43159595faa6b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF43159595FAA6B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef43159595faa6b1(regime);
                    bencher.iter(|| rust_ef43159595faa6b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF43159595FAA6B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef43159595faa6b1(regime);
                    bencher.iter(|| reference_ef43159595faa6b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB88EFF2C39BB1A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb88eff2c39bb1a4(regime);
                    bencher.iter(|| native_bb88eff2c39bb1a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB88EFF2C39BB1A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb88eff2c39bb1a4(regime);
                    bencher.iter(|| rust_bb88eff2c39bb1a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB88EFF2C39BB1A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb88eff2c39bb1a4(regime);
                    bencher.iter(|| reference_bb88eff2c39bb1a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D9D8F62AD547D0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d9d8f62ad547d0b(regime);
                    bencher.iter(|| native_4d9d8f62ad547d0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D9D8F62AD547D0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d9d8f62ad547d0b(regime);
                    bencher.iter(|| rust_4d9d8f62ad547d0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D9D8F62AD547D0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d9d8f62ad547d0b(regime);
                    bencher.iter(|| reference_4d9d8f62ad547d0b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_69C1FA65F827F205 , RUST_69C1FA65F827F205 , REFERENCE_69C1FA65F827F205 , NATIVE_E4B3AC54A19E7794 , RUST_E4B3AC54A19E7794 , REFERENCE_E4B3AC54A19E7794 , RUST_CFEDFAF6F4F94F08 , REFERENCE_CFEDFAF6F4F94F08 , NATIVE_30F6C3E9836F0135 , RUST_30F6C3E9836F0135 , REFERENCE_30F6C3E9836F0135 , NATIVE_2338465D2BE9C741 , RUST_2338465D2BE9C741 , REFERENCE_2338465D2BE9C741 , NATIVE_F666E13ADE8FD79B , RUST_F666E13ADE8FD79B , REFERENCE_F666E13ADE8FD79B , RUST_8605047FC9EBD264 , REFERENCE_8605047FC9EBD264 , NATIVE_A295859295E3E961 , RUST_A295859295E3E961 , REFERENCE_A295859295E3E961 , NATIVE_6E10ED4E0010448E , RUST_6E10ED4E0010448E , REFERENCE_6E10ED4E0010448E , RUST_0888DBD7ACBA8CF5 , REFERENCE_0888DBD7ACBA8CF5 , RUST_2874DD9A650DC244 , REFERENCE_2874DD9A650DC244 , RUST_ADF9BB449982545E , REFERENCE_ADF9BB449982545E , NATIVE_C017BEC919529A96 , RUST_C017BEC919529A96 , REFERENCE_C017BEC919529A96 , RUST_BE040F41FC186E98 , REFERENCE_BE040F41FC186E98 , NATIVE_E29B584AAC26D918 , RUST_E29B584AAC26D918 , REFERENCE_E29B584AAC26D918 , RUST_F5C4ABBC64919E17 , REFERENCE_F5C4ABBC64919E17 , NATIVE_0D0B1CBB4353E245 , RUST_0D0B1CBB4353E245 , REFERENCE_0D0B1CBB4353E245 , NATIVE_A0B92BCAB295FC07 , RUST_A0B92BCAB295FC07 , REFERENCE_A0B92BCAB295FC07 , NATIVE_F7FC10B89AB93083 , RUST_F7FC10B89AB93083 , REFERENCE_F7FC10B89AB93083 , RUST_489890A0B021431D , REFERENCE_489890A0B021431D , NATIVE_8C8D576C1FF30FE7 , RUST_8C8D576C1FF30FE7 , REFERENCE_8C8D576C1FF30FE7 , RUST_E17FC4D34930EFA6 , REFERENCE_E17FC4D34930EFA6 , NATIVE_24E4F6A0F7697B32 , RUST_24E4F6A0F7697B32 , REFERENCE_24E4F6A0F7697B32 , NATIVE_EF43159595FAA6B1 , RUST_EF43159595FAA6B1 , REFERENCE_EF43159595FAA6B1 , NATIVE_BB88EFF2C39BB1A4 , RUST_BB88EFF2C39BB1A4 , REFERENCE_BB88EFF2C39BB1A4 , NATIVE_4D9D8F62AD547D0B , RUST_4D9D8F62AD547D0B , REFERENCE_4D9D8F62AD547D0B] , } , } ,);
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
