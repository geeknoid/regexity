//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_foreign_syntax_001";
regexity::regex!(
    Native0,
    "\\b(?:(?<season>\\d+)(?:st|nd|rd|th) Season|Season (?<season>\\d+))\\b",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "\\b(?:Season|S|Series)\\s*(?<season_number>\\d+)|\\b(?<season_number>\\d+)(?:st|nd|rd|th)?\\s*Season\\b|\\b(?<roman_number>M{0,4}(CM|CD|D?C{0,3})(XC|XL|L?X{0,3})(IX|IV|V?I{0,3}))\\b|\\b(?<season_number>\\d+)\\b",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "^(?:(?<title>.+?) \\((?<title>.+?)\\)|(?<title>.+?) \\| (?<title>.+?)|(?<title>.+?) AKA (?<title>.+?))$",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "^(?<query>.+)\\s+(?:\\((?<year>\\d{4})\\)|(?<year>\\d{4}))$",
    dialect = DotNet
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "^(?<func>rgba|argb|rgb|hsla|hsl|hsva|hsv)\\(((?<v>\\d%?),){2}((?<v>\\d%?)|(?<v>\\d%?),(?<v>\\d%?))\\);?$",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "^[^_\\W]([\\w-.]{0,78}[\\w])?$", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "data-ray=\"(?<Ray>[\\w-_]+)\".*?data-sitekey=\"(?<SiteKey>[\\w-_]+)\".*?data-stoken=\"(?<SecretToken>[\\w-_]+)\"",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "ShadowID\\s*=\\s*\"({[0-9A-F\\-]+})\"",
    dialect = DotNet
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "{[^}]+}", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "{[0-9]+}", dialect = DotNet);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "{\\s*\\w+\\s*\\(", dialect = DotNet);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "{{\\s*!\\s*body\\s*}}\\s*\\n?", dialect = DotNet);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "{{\\s*(\\..+?)\\s*}}", dialect = DotNet);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "{{\\s*range\\s*(((?<index>\\$.+?),)((\\s*(?<element>.+?)\\s*(:=)\\s*)))?(?<variable>.+?)\\s*}}(?<prefix>.*?){{\\.}}(?<postfix>.*?){{end}}",
    dialect = DotNet
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "{{\\s*if\\s*(.+?)\\s*}}(.*?){{\\s*else\\s*}}(.*?){{\\s*end\\s*}}",
    dialect = DotNet
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "{{\\s*join\\s+(\\..+?)\\s+\"(.*?)\"\\s*}}",
    dialect = DotNet
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "{{\\s*re_replace\\s+(\\..+?)\\s+\"(.*?)\"\\s+\"(.*?)\"\\s*}}",
    dialect = DotNet
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
static ENTRIES: [support::Entry; 17usize] = [
    support::Entry {
        local: 0usize,
        index: 7583usize,
        id: "883c1f472c2b451a",
        pattern: "\\b(?:(?<season>\\d+)(?:st|nd|rd|th) Season|Season (?<season>\\d+))\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/AnimeBytes.cs",
        dialect: "dotnet",
        native: Some(native_count_0),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\b(?:(?<season>\\d+)(?:st|nd|rd|th) Season|Season (?<season>\\d+))\\b\n            ^^^^^^                                      ^^^^^^\nerror: duplicate capture group name",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 7600usize,
        id: "05971eec1ca033fa",
        pattern: "\\b(?:Season|S|Series)\\s*(?<season_number>\\d+)|\\b(?<season_number>\\d+)(?:st|nd|rd|th)?\\s*Season\\b|\\b(?<roman_number>M{0,4}(CM|CD|D?C{0,3})(XC|XL|L?X{0,3})(IX|IV|V?I{0,3}))\\b|\\b(?<season_number>\\d+)\\b",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Anilibria.cs",
        dialect: "dotnet",
        native: Some(native_count_1),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\b(?:Season|S|Series)\\s*(?<season_number>\\d+)|\\b(?<season_number>\\d+)(?:st|nd|rd|th)?\\s*Season\\b|\\b(?<roman_number>M{0,4}(CM|CD|D?C{0,3})(XC|XL|L?X{0,3})(IX|IV|V?I{0,3}))\\b|\\b(?<season_number>\\d+)\\b\n                               ^^^^^^^^^^^^^           ^^^^^^^^^^^^^\nerror: duplicate capture group name",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 9030usize,
        id: "c06ff0371703b1c9",
        pattern: "^(?:(?<title>.+?) \\((?<title>.+?)\\)|(?<title>.+?) \\| (?<title>.+?)|(?<title>.+?) AKA (?<title>.+?))$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
        dialect: "dotnet",
        native: Some(native_count_2),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(?:(?<title>.+?) \\((?<title>.+?)\\)|(?<title>.+?) \\| (?<title>.+?)|(?<title>.+?) AKA (?<title>.+?))$\n           ^^^^^           ^^^^^\nerror: duplicate capture group name",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 9372usize,
        id: "6be4e4644c0fd0f7",
        pattern: "^(?<query>.+)\\s+(?:\\((?<year>\\d{4})\\)|(?<year>\\d{4}))$",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/MetadataSource/SearchSeriesComparer.cs",
        dialect: "dotnet",
        native: Some(native_count_3),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(?<query>.+)\\s+(?:\\((?<year>\\d{4})\\)|(?<year>\\d{4}))$\n                            ^^^^             ^^^^\nerror: duplicate capture group name",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 9344usize,
        id: "ae228b0bf7ca6581",
        pattern: "^(?<func>rgba|argb|rgb|hsla|hsl|hsva|hsv)\\(((?<v>\\d%?),){2}((?<v>\\d%?)|(?<v>\\d%?),(?<v>\\d%?))\\);?$",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/maui/blob/90afade36f072e82f5918ebaf91427fb42310caa/src/Controls/src/Core.Design/ColorDesignTypeConverter.cs",
        dialect: "dotnet",
        native: Some(native_count_4),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(?<func>rgba|argb|rgb|hsla|hsl|hsva|hsv)\\(((?<v>\\d%?),){2}((?<v>\\d%?)|(?<v>\\d%?),(?<v>\\d%?))\\);?$\n                                                   ^               ^\nerror: duplicate capture group name",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 11398usize,
        id: "f719763978b9f0b3",
        pattern: "^[^_\\W]([\\w-.]{0,78}[\\w])?$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Network/Network/IpGroup/NewIpGroupCommand.cs",
        dialect: "dotnet",
        native: Some(native_count_5),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^[^_\\W]([\\w-.]{0,78}[\\w])?$\n             ^^\nerror: invalid range boundary, must be a literal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 13181usize,
        id: "f8aa0468651cd37e",
        pattern: "data-ray=\"(?<Ray>[\\w-_]+)\".*?data-sitekey=\"(?<SiteKey>[\\w-_]+)\".*?data-stoken=\"(?<SecretToken>[\\w-_]+)\"",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Http/CloudFlare/CloudFlareHttpInterceptor.cs",
        dialect: "dotnet",
        native: Some(native_count_6),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    data-ray=\"(?<Ray>[\\w-_]+)\".*?data-sitekey=\"(?<SiteKey>[\\w-_]+)\".*?data-stoken=\"(?<SecretToken>[\\w-_]+)\"\n                      ^^\nerror: invalid range boundary, must be a literal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 5159usize,
        id: "4eeecdfba711d75c",
        pattern: "ShadowID\\s*=\\s*\"({[0-9A-F\\-]+})\"",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/WindowsModules/WmicShadowCopyManager.cs",
        dialect: "dotnet",
        native: Some(native_count_7),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ShadowID\\s*=\\s*\"({[0-9A-F\\-]+})\"\n                     ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 13945usize,
        id: "a9195ab9940bbd71",
        pattern: "{[^}]+}",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Extensions/OpenApiUrlTreeNodeExtensions.cs",
        dialect: "dotnet",
        native: Some(native_count_8),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {[^}]+}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 13944usize,
        id: "63238188f7e50dfe",
        pattern: "{[0-9]+}",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/Cli/dotnet/Extensions/ParseResultExtensions.cs",
        dialect: "dotnet",
        native: Some(native_count_9),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {[0-9]+}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 13947usize,
        id: "d7dee2fcc3596bd0",
        pattern: "{\\s*\\w+\\s*\\(",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/maui/blob/90afade36f072e82f5918ebaf91427fb42310caa/src/Controls/src/SourceGen/CSharpExpressionHelpers.cs",
        dialect: "dotnet",
        native: Some(native_count_10),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {\\s*\\w+\\s*\\(\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 13965usize,
        id: "c9ebbb852bc24fa3",
        pattern: "{{\\s*!\\s*body\\s*}}\\s*\\n?",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Build/TemplateProcessors/ViewRenderers/MustacheTemplateRenderer.cs",
        dialect: "dotnet",
        native: Some(native_count_11),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{\\s*!\\s*body\\s*}}\\s*\\n?\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 13966usize,
        id: "efaeb125e29d8da0",
        pattern: "{{\\s*(\\..+?)\\s*}}",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/CardigannIndexer.cs",
        dialect: "dotnet",
        native: Some(native_count_12),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{\\s*(\\..+?)\\s*}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 13970usize,
        id: "8baabd0a20d183cf",
        pattern: "{{\\s*range\\s*(((?<index>\\$.+?),)((\\s*(?<element>.+?)\\s*(:=)\\s*)))?(?<variable>.+?)\\s*}}(?<prefix>.*?){{\\.}}(?<postfix>.*?){{end}}",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/CardigannIndexer.cs",
        dialect: "dotnet",
        native: Some(native_count_13),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{\\s*range\\s*(((?<index>\\$.+?),)((\\s*(?<element>.+?)\\s*(:=)\\s*)))?(?<variable>.+?)\\s*}}(?<prefix>.*?){{\\.}}(?<postfix>.*?){{end}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 13968usize,
        id: "52b1828d21fb4780",
        pattern: "{{\\s*if\\s*(.+?)\\s*}}(.*?){{\\s*else\\s*}}(.*?){{\\s*end\\s*}}",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/CardigannIndexer.cs",
        dialect: "dotnet",
        native: Some(native_count_14),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{\\s*if\\s*(.+?)\\s*}}(.*?){{\\s*else\\s*}}(.*?){{\\s*end\\s*}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 13969usize,
        id: "16a1a9ef7173e050",
        pattern: "{{\\s*join\\s+(\\..+?)\\s+\"(.*?)\"\\s*}}",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/CardigannIndexer.cs",
        dialect: "dotnet",
        native: Some(native_count_15),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{\\s*join\\s+(\\..+?)\\s+\"(.*?)\"\\s*}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 13971usize,
        id: "c34172bfffec822c",
        pattern: "{{\\s*re_replace\\s+(\\..+?)\\s+\"(.*?)\"\\s+\"(.*?)\"\\s*}}",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/CardigannIndexer.cs",
        dialect: "dotnet",
        native: Some(native_count_16),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {{\\s*re_replace\\s+(\\..+?)\\s+\"(.*?)\"\\s+\"(.*?)\"\\s*}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_883c1f472c2b451a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_883C1F472C2B451A,
        GROUP_NAME,
        "count_dotnet_b_season_d_st_883c1f472c2b451a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_883c1f472c2b451a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_883c1f472c2b451a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_883c1f472c2b451a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_883c1f472c2b451a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_883c1f472c2b451a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_883c1f472c2b451a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_883c1f472c2b451a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_883c1f472c2b451a)]
    #[bench::space_run(args = (8usize), setup = setup_native_883c1f472c2b451a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_883c1f472c2b451a)]
    #[bench::alternating(args = (10usize), setup = setup_native_883c1f472c2b451a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_883c1f472c2b451a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_883c1f472c2b451a)]
    fn native_883c1f472c2b451a(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_883c1f472c2b451a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05971eec1ca033fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05971EEC1CA033FA,
        GROUP_NAME,
        "count_dotnet_b_season_s_series_05971eec1ca033fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05971eec1ca033fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05971eec1ca033fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05971eec1ca033fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05971eec1ca033fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05971eec1ca033fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05971eec1ca033fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05971eec1ca033fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05971eec1ca033fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_05971eec1ca033fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05971eec1ca033fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_05971eec1ca033fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05971eec1ca033fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05971eec1ca033fa)]
    fn native_05971eec1ca033fa(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05971eec1ca033fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c06ff0371703b1c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C06FF0371703B1C9,
        GROUP_NAME,
        "count_dotnet_title_title_title_title_c06ff0371703b1c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c06ff0371703b1c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c06ff0371703b1c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c06ff0371703b1c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c06ff0371703b1c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c06ff0371703b1c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c06ff0371703b1c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c06ff0371703b1c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c06ff0371703b1c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_c06ff0371703b1c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c06ff0371703b1c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_c06ff0371703b1c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c06ff0371703b1c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c06ff0371703b1c9)]
    fn native_c06ff0371703b1c9(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c06ff0371703b1c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6be4e4644c0fd0f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BE4E4644C0FD0F7,
        GROUP_NAME,
        "count_dotnet_query_s_year_d_6be4e4644c0fd0f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6be4e4644c0fd0f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6be4e4644c0fd0f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6be4e4644c0fd0f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6be4e4644c0fd0f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6be4e4644c0fd0f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6be4e4644c0fd0f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6be4e4644c0fd0f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6be4e4644c0fd0f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_6be4e4644c0fd0f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6be4e4644c0fd0f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_6be4e4644c0fd0f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6be4e4644c0fd0f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6be4e4644c0fd0f7)]
    fn native_6be4e4644c0fd0f7(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6be4e4644c0fd0f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae228b0bf7ca6581(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE228B0BF7CA6581,
        GROUP_NAME,
        "count_dotnet_func_rgba_argb_rgb_ae228b0bf7ca6581"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae228b0bf7ca6581)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae228b0bf7ca6581)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae228b0bf7ca6581)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae228b0bf7ca6581)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae228b0bf7ca6581)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae228b0bf7ca6581)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae228b0bf7ca6581)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae228b0bf7ca6581)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae228b0bf7ca6581)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae228b0bf7ca6581)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae228b0bf7ca6581)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae228b0bf7ca6581)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae228b0bf7ca6581)]
    fn native_ae228b0bf7ca6581(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae228b0bf7ca6581"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f719763978b9f0b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F719763978B9F0B3,
        GROUP_NAME,
        "count_dotnet_w_w_0_78_f719763978b9f0b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f719763978b9f0b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f719763978b9f0b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f719763978b9f0b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f719763978b9f0b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f719763978b9f0b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f719763978b9f0b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f719763978b9f0b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f719763978b9f0b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_f719763978b9f0b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f719763978b9f0b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_f719763978b9f0b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f719763978b9f0b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f719763978b9f0b3)]
    fn native_f719763978b9f0b3(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f719763978b9f0b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8aa0468651cd37e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F8AA0468651CD37E,
        GROUP_NAME,
        "count_dotnet_data_ray_ray_w_f8aa0468651cd37e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f8aa0468651cd37e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8aa0468651cd37e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8aa0468651cd37e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8aa0468651cd37e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8aa0468651cd37e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8aa0468651cd37e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8aa0468651cd37e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8aa0468651cd37e)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8aa0468651cd37e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8aa0468651cd37e)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8aa0468651cd37e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8aa0468651cd37e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8aa0468651cd37e)]
    fn native_f8aa0468651cd37e(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8aa0468651cd37e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4eeecdfba711d75c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4EEECDFBA711D75C,
        GROUP_NAME,
        "count_dotnet_shadowid_s_s_0_4eeecdfba711d75c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4eeecdfba711d75c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4eeecdfba711d75c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4eeecdfba711d75c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4eeecdfba711d75c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4eeecdfba711d75c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4eeecdfba711d75c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4eeecdfba711d75c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4eeecdfba711d75c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4eeecdfba711d75c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4eeecdfba711d75c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4eeecdfba711d75c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4eeecdfba711d75c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4eeecdfba711d75c)]
    fn native_4eeecdfba711d75c(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4eeecdfba711d75c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a9195ab9940bbd71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A9195AB9940BBD71,
        GROUP_NAME,
        "count_dotnet_pattern_a9195ab9940bbd71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a9195ab9940bbd71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a9195ab9940bbd71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a9195ab9940bbd71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a9195ab9940bbd71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a9195ab9940bbd71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a9195ab9940bbd71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a9195ab9940bbd71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a9195ab9940bbd71)]
    #[bench::space_run(args = (8usize), setup = setup_native_a9195ab9940bbd71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a9195ab9940bbd71)]
    #[bench::alternating(args = (10usize), setup = setup_native_a9195ab9940bbd71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a9195ab9940bbd71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a9195ab9940bbd71)]
    fn native_a9195ab9940bbd71(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a9195ab9940bbd71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63238188f7e50dfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_63238188F7E50DFE,
        GROUP_NAME,
        "count_dotnet_0_9_63238188f7e50dfe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_63238188f7e50dfe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63238188f7e50dfe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63238188f7e50dfe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63238188f7e50dfe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63238188f7e50dfe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63238188f7e50dfe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63238188f7e50dfe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63238188f7e50dfe)]
    #[bench::space_run(args = (8usize), setup = setup_native_63238188f7e50dfe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63238188f7e50dfe)]
    #[bench::alternating(args = (10usize), setup = setup_native_63238188f7e50dfe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63238188f7e50dfe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63238188f7e50dfe)]
    fn native_63238188f7e50dfe(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63238188f7e50dfe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d7dee2fcc3596bd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D7DEE2FCC3596BD0,
        GROUP_NAME,
        "count_dotnet_s_w_s_d7dee2fcc3596bd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d7dee2fcc3596bd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d7dee2fcc3596bd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d7dee2fcc3596bd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d7dee2fcc3596bd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d7dee2fcc3596bd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d7dee2fcc3596bd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d7dee2fcc3596bd0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d7dee2fcc3596bd0)]
    #[bench::space_run(args = (8usize), setup = setup_native_d7dee2fcc3596bd0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d7dee2fcc3596bd0)]
    #[bench::alternating(args = (10usize), setup = setup_native_d7dee2fcc3596bd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d7dee2fcc3596bd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d7dee2fcc3596bd0)]
    fn native_d7dee2fcc3596bd0(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d7dee2fcc3596bd0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c9ebbb852bc24fa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C9EBBB852BC24FA3,
        GROUP_NAME,
        "count_dotnet_s_s_body_s_c9ebbb852bc24fa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c9ebbb852bc24fa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c9ebbb852bc24fa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c9ebbb852bc24fa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c9ebbb852bc24fa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c9ebbb852bc24fa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c9ebbb852bc24fa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c9ebbb852bc24fa3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c9ebbb852bc24fa3)]
    #[bench::space_run(args = (8usize), setup = setup_native_c9ebbb852bc24fa3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c9ebbb852bc24fa3)]
    #[bench::alternating(args = (10usize), setup = setup_native_c9ebbb852bc24fa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c9ebbb852bc24fa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c9ebbb852bc24fa3)]
    fn native_c9ebbb852bc24fa3(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c9ebbb852bc24fa3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_efaeb125e29d8da0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EFAEB125E29D8DA0,
        GROUP_NAME,
        "count_dotnet_s_s_efaeb125e29d8da0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_efaeb125e29d8da0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_efaeb125e29d8da0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_efaeb125e29d8da0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_efaeb125e29d8da0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_efaeb125e29d8da0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_efaeb125e29d8da0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_efaeb125e29d8da0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_efaeb125e29d8da0)]
    #[bench::space_run(args = (8usize), setup = setup_native_efaeb125e29d8da0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_efaeb125e29d8da0)]
    #[bench::alternating(args = (10usize), setup = setup_native_efaeb125e29d8da0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_efaeb125e29d8da0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_efaeb125e29d8da0)]
    fn native_efaeb125e29d8da0(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_efaeb125e29d8da0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8baabd0a20d183cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8BAABD0A20D183CF,
        GROUP_NAME,
        "count_dotnet_s_range_s_index_8baabd0a20d183cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8baabd0a20d183cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8baabd0a20d183cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8baabd0a20d183cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8baabd0a20d183cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8baabd0a20d183cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8baabd0a20d183cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8baabd0a20d183cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8baabd0a20d183cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_8baabd0a20d183cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8baabd0a20d183cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_8baabd0a20d183cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8baabd0a20d183cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8baabd0a20d183cf)]
    fn native_8baabd0a20d183cf(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8baabd0a20d183cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52b1828d21fb4780(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52B1828D21FB4780,
        GROUP_NAME,
        "count_dotnet_s_if_s_s_52b1828d21fb4780"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52b1828d21fb4780)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52b1828d21fb4780)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52b1828d21fb4780)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52b1828d21fb4780)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52b1828d21fb4780)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52b1828d21fb4780)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52b1828d21fb4780)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52b1828d21fb4780)]
    #[bench::space_run(args = (8usize), setup = setup_native_52b1828d21fb4780)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52b1828d21fb4780)]
    #[bench::alternating(args = (10usize), setup = setup_native_52b1828d21fb4780)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52b1828d21fb4780)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52b1828d21fb4780)]
    fn native_52b1828d21fb4780(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52b1828d21fb4780"
        );
        std::hint::black_box(result)
    }
    fn setup_native_16a1a9ef7173e050(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_16A1A9EF7173E050,
        GROUP_NAME,
        "count_dotnet_s_join_s_s_16a1a9ef7173e050"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_16a1a9ef7173e050)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_16a1a9ef7173e050)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_16a1a9ef7173e050)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_16a1a9ef7173e050)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_16a1a9ef7173e050)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_16a1a9ef7173e050)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_16a1a9ef7173e050)]
    #[bench::zero_run(args = (7usize), setup = setup_native_16a1a9ef7173e050)]
    #[bench::space_run(args = (8usize), setup = setup_native_16a1a9ef7173e050)]
    #[bench::newline_run(args = (9usize), setup = setup_native_16a1a9ef7173e050)]
    #[bench::alternating(args = (10usize), setup = setup_native_16a1a9ef7173e050)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_16a1a9ef7173e050)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_16a1a9ef7173e050)]
    fn native_16a1a9ef7173e050(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_16a1a9ef7173e050"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c34172bfffec822c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C34172BFFFEC822C,
        GROUP_NAME,
        "count_dotnet_s_re_replace_s_c34172bfffec822c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c34172bfffec822c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c34172bfffec822c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c34172bfffec822c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c34172bfffec822c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c34172bfffec822c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c34172bfffec822c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c34172bfffec822c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c34172bfffec822c)]
    #[bench::space_run(args = (8usize), setup = setup_native_c34172bfffec822c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c34172bfffec822c)]
    #[bench::alternating(args = (10usize), setup = setup_native_c34172bfffec822c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c34172bfffec822c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c34172bfffec822c)]
    fn native_c34172bfffec822c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c34172bfffec822c"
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
                criterion::BenchmarkId::new(NATIVE_883C1F472C2B451A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_883c1f472c2b451a(regime);
                    bencher.iter(|| native_883c1f472c2b451a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05971EEC1CA033FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05971eec1ca033fa(regime);
                    bencher.iter(|| native_05971eec1ca033fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C06FF0371703B1C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c06ff0371703b1c9(regime);
                    bencher.iter(|| native_c06ff0371703b1c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BE4E4644C0FD0F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6be4e4644c0fd0f7(regime);
                    bencher.iter(|| native_6be4e4644c0fd0f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE228B0BF7CA6581.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae228b0bf7ca6581(regime);
                    bencher.iter(|| native_ae228b0bf7ca6581(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F719763978B9F0B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f719763978b9f0b3(regime);
                    bencher.iter(|| native_f719763978b9f0b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8AA0468651CD37E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8aa0468651cd37e(regime);
                    bencher.iter(|| native_f8aa0468651cd37e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4EEECDFBA711D75C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4eeecdfba711d75c(regime);
                    bencher.iter(|| native_4eeecdfba711d75c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A9195AB9940BBD71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a9195ab9940bbd71(regime);
                    bencher.iter(|| native_a9195ab9940bbd71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63238188F7E50DFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63238188f7e50dfe(regime);
                    bencher.iter(|| native_63238188f7e50dfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D7DEE2FCC3596BD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d7dee2fcc3596bd0(regime);
                    bencher.iter(|| native_d7dee2fcc3596bd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C9EBBB852BC24FA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c9ebbb852bc24fa3(regime);
                    bencher.iter(|| native_c9ebbb852bc24fa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EFAEB125E29D8DA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_efaeb125e29d8da0(regime);
                    bencher.iter(|| native_efaeb125e29d8da0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8BAABD0A20D183CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8baabd0a20d183cf(regime);
                    bencher.iter(|| native_8baabd0a20d183cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52B1828D21FB4780.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52b1828d21fb4780(regime);
                    bencher.iter(|| native_52b1828d21fb4780(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_16A1A9EF7173E050.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_16a1a9ef7173e050(regime);
                    bencher.iter(|| native_16a1a9ef7173e050(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C34172BFFFEC822C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c34172bfffec822c(regime);
                    bencher.iter(|| native_c34172bfffec822c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_883C1F472C2B451A , NATIVE_05971EEC1CA033FA , NATIVE_C06FF0371703B1C9 , NATIVE_6BE4E4644C0FD0F7 , NATIVE_AE228B0BF7CA6581 , NATIVE_F719763978B9F0B3 , NATIVE_F8AA0468651CD37E , NATIVE_4EEECDFBA711D75C , NATIVE_A9195AB9940BBD71 , NATIVE_63238188F7E50DFE , NATIVE_D7DEE2FCC3596BD0 , NATIVE_C9EBBB852BC24FA3 , NATIVE_EFAEB125E29D8DA0 , NATIVE_8BAABD0A20D183CF , NATIVE_52B1828D21FB4780 , NATIVE_16A1A9EF7173E050 , NATIVE_C34172BFFFEC822C] , } , } ,);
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
