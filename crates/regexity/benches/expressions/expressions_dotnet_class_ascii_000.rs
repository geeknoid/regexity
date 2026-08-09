//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_class_ascii_000";
regexity::regex!(Native0, "(%[0-9a-f][0-9a-f])", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(%[0-9a-f][0-9a-f])", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([()])", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([()])", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([A-Z]{1})", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([A-Z]{1})", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[a-z]\\:\\\\", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[a-z]\\:\\\\", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[\\\\/]bin[\\\\/]Debug[\\\\/]", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[\\\\/]bin[\\\\/]Debug[\\\\/]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "E[0-9+]", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "E[0-9+]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "hr[-_. ]ws", dialect = DotNet);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "hr[-_. ]ws", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[\"$`\\\\!]", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[\"$`\\\\!]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "[\\+\\{\\\\\\[\\|\\(\\)\\.\\^\\$]",
    dialect = DotNet
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[\\+\\{\\\\\\[\\|\\(\\)\\.\\^\\$]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\\\|\\+|\\||\\{|\\[|\\(|\\)|\\]|\\}|\\^|\\$|\\#|\\.",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\\\|\\+|\\||\\{|\\[|\\(|\\)|\\]|\\}|\\^|\\$|\\#|\\.",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[-._\\(\\)@/\\\\\\[\\]\\+\\%]", dialect = DotNet);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[-._\\(\\)@/\\\\\\[\\]\\+\\%]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[-._:]", dialect = DotNet);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[-._:]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
static ENTRIES: [support::Entry; 12usize] = [
    support::Entry {
        local: 0usize,
        index: 520usize,
        id: "e45c095328096c29",
        pattern: "(%[0-9a-f][0-9a-f])",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Common/Extensions/StringExtensions.cs",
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
        index: 2289usize,
        id: "02409d3745a3bdd5",
        pattern: "([()])",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/DonTorrent.cs",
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
        index: 2370usize,
        id: "083d2f8b1f50d7e9",
        pattern: "([A-Z]{1})",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/kiota/blob/02a60a87c7c9742bdf2be9fb39f71d37f0b0a464/src/Kiota.Builder/Writers/Php/CodeEnumWriter.cs",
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
        index: 6202usize,
        id: "739e3704c8b3b013",
        pattern: "[a-z]\\:\\\\",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Validation/Paths/MappedNetworkDriveValidator.cs",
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
        index: 5662usize,
        id: "eced5ecaa7110e4c",
        pattern: "[\\\\/]bin[\\\\/]Debug[\\\\/]",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/ReleaseBuilder/Build/Command.Compile.cs",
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
        index: 4818usize,
        id: "d4036c6db0a51ce1",
        pattern: "E[0-9+]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/DonTorrent.cs",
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
        index: 13356usize,
        id: "5f78a4b65c43a5ff",
        pattern: "hr[-_. ]ws",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/TvCategoryParser.cs",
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
        index: 5326usize,
        id: "3501ca187a0a49e6",
        pattern: "[\"$`\\\\!]",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Utility/Utility.cs",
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
        index: 5623usize,
        id: "431dc96f9e1e3e37",
        pattern: "[\\+\\{\\\\\\[\\|\\(\\)\\.\\^\\$]",
        engine: ".NET Regex",
        url: "https://github.com/mono/mono/blob/0f53e9e151d92944cacab3e24ac359410c606df6/mcs/class/referencesource/System.Web/Util/Wildcard.cs",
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
        index: 7555usize,
        id: "47835977c149a0c6",
        pattern: "\\\\|\\+|\\||\\{|\\[|\\(|\\)|\\]|\\}|\\^|\\$|\\#|\\.",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Utility/Utility.cs",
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
        index: 5427usize,
        id: "9b8ba31b1413cf37",
        pattern: "[-._\\(\\)@/\\\\\\[\\]\\+\\%]",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/DivxTotal.cs",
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
        index: 5426usize,
        id: "de2e05a81b8ddd27",
        pattern: "[-._:]",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/MetadataSource/SearchSeriesComparer.cs",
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
];
mod measurements {
    use super::*;
    fn setup_rust_e45c095328096c29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E45C095328096C29,
        GROUP_NAME,
        "count_rust_0_9a_f_0_e45c095328096c29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e45c095328096c29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e45c095328096c29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e45c095328096c29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e45c095328096c29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e45c095328096c29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e45c095328096c29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e45c095328096c29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e45c095328096c29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e45c095328096c29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e45c095328096c29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e45c095328096c29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e45c095328096c29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e45c095328096c29)]
    fn rust_e45c095328096c29(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e45c095328096c29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e45c095328096c29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E45C095328096C29,
        GROUP_NAME,
        "count_rust_0_9a_f_0_e45c095328096c29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e45c095328096c29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e45c095328096c29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e45c095328096c29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e45c095328096c29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e45c095328096c29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e45c095328096c29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e45c095328096c29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e45c095328096c29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e45c095328096c29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e45c095328096c29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e45c095328096c29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e45c095328096c29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e45c095328096c29)]
    fn reference_e45c095328096c29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e45c095328096c29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02409d3745a3bdd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02409D3745A3BDD5,
        GROUP_NAME,
        "count_rust_pattern_02409d3745a3bdd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02409d3745a3bdd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02409d3745a3bdd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02409d3745a3bdd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02409d3745a3bdd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02409d3745a3bdd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02409d3745a3bdd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02409d3745a3bdd5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02409d3745a3bdd5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02409d3745a3bdd5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02409d3745a3bdd5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02409d3745a3bdd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02409d3745a3bdd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02409d3745a3bdd5)]
    fn rust_02409d3745a3bdd5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02409d3745a3bdd5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02409d3745a3bdd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02409D3745A3BDD5,
        GROUP_NAME,
        "count_rust_pattern_02409d3745a3bdd5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02409d3745a3bdd5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02409d3745a3bdd5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02409d3745a3bdd5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02409d3745a3bdd5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02409d3745a3bdd5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02409d3745a3bdd5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02409d3745a3bdd5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02409d3745a3bdd5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02409d3745a3bdd5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02409d3745a3bdd5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02409d3745a3bdd5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02409d3745a3bdd5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02409d3745a3bdd5)]
    fn reference_02409d3745a3bdd5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02409d3745a3bdd5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_083d2f8b1f50d7e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_083D2F8B1F50D7E9, GROUP_NAME, "count_rust_a_z_1_083d2f8b1f50d7e9")]
    #[bench::empty(args = (0usize), setup = setup_rust_083d2f8b1f50d7e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_083d2f8b1f50d7e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_083d2f8b1f50d7e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_083d2f8b1f50d7e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_083d2f8b1f50d7e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_083d2f8b1f50d7e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_083d2f8b1f50d7e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_083d2f8b1f50d7e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_083d2f8b1f50d7e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_083d2f8b1f50d7e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_083d2f8b1f50d7e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_083d2f8b1f50d7e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_083d2f8b1f50d7e9)]
    fn rust_083d2f8b1f50d7e9(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_083d2f8b1f50d7e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_083d2f8b1f50d7e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_083D2F8B1F50D7E9,
        GROUP_NAME,
        "count_rust_a_z_1_083d2f8b1f50d7e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_083d2f8b1f50d7e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_083d2f8b1f50d7e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_083d2f8b1f50d7e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_083d2f8b1f50d7e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_083d2f8b1f50d7e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_083d2f8b1f50d7e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_083d2f8b1f50d7e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_083d2f8b1f50d7e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_083d2f8b1f50d7e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_083d2f8b1f50d7e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_083d2f8b1f50d7e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_083d2f8b1f50d7e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_083d2f8b1f50d7e9)]
    fn reference_083d2f8b1f50d7e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_083d2f8b1f50d7e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_739e3704c8b3b013(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_739E3704C8B3B013, GROUP_NAME, "count_rust_a_z_739e3704c8b3b013")]
    #[bench::empty(args = (0usize), setup = setup_rust_739e3704c8b3b013)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_739e3704c8b3b013)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_739e3704c8b3b013)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_739e3704c8b3b013)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_739e3704c8b3b013)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_739e3704c8b3b013)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_739e3704c8b3b013)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_739e3704c8b3b013)]
    #[bench::space_run(args = (8usize), setup = setup_rust_739e3704c8b3b013)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_739e3704c8b3b013)]
    #[bench::alternating(args = (10usize), setup = setup_rust_739e3704c8b3b013)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_739e3704c8b3b013)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_739e3704c8b3b013)]
    fn rust_739e3704c8b3b013(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_739e3704c8b3b013"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_739e3704c8b3b013(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_739E3704C8B3B013,
        GROUP_NAME,
        "count_rust_a_z_739e3704c8b3b013"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_739e3704c8b3b013)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_739e3704c8b3b013)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_739e3704c8b3b013)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_739e3704c8b3b013)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_739e3704c8b3b013)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_739e3704c8b3b013)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_739e3704c8b3b013)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_739e3704c8b3b013)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_739e3704c8b3b013)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_739e3704c8b3b013)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_739e3704c8b3b013)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_739e3704c8b3b013)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_739e3704c8b3b013)]
    fn reference_739e3704c8b3b013(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_739e3704c8b3b013"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eced5ecaa7110e4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECED5ECAA7110E4C,
        GROUP_NAME,
        "count_rust_bin_debug_eced5ecaa7110e4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eced5ecaa7110e4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eced5ecaa7110e4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eced5ecaa7110e4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eced5ecaa7110e4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eced5ecaa7110e4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eced5ecaa7110e4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eced5ecaa7110e4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eced5ecaa7110e4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eced5ecaa7110e4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eced5ecaa7110e4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eced5ecaa7110e4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eced5ecaa7110e4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eced5ecaa7110e4c)]
    fn rust_eced5ecaa7110e4c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eced5ecaa7110e4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eced5ecaa7110e4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECED5ECAA7110E4C,
        GROUP_NAME,
        "count_rust_bin_debug_eced5ecaa7110e4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eced5ecaa7110e4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eced5ecaa7110e4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eced5ecaa7110e4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eced5ecaa7110e4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eced5ecaa7110e4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eced5ecaa7110e4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eced5ecaa7110e4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eced5ecaa7110e4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eced5ecaa7110e4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eced5ecaa7110e4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eced5ecaa7110e4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eced5ecaa7110e4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eced5ecaa7110e4c)]
    fn reference_eced5ecaa7110e4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eced5ecaa7110e4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4036c6db0a51ce1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D4036C6DB0A51CE1, GROUP_NAME, "count_rust_e_0_9_d4036c6db0a51ce1")]
    #[bench::empty(args = (0usize), setup = setup_rust_d4036c6db0a51ce1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4036c6db0a51ce1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4036c6db0a51ce1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4036c6db0a51ce1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4036c6db0a51ce1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4036c6db0a51ce1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4036c6db0a51ce1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4036c6db0a51ce1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4036c6db0a51ce1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4036c6db0a51ce1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4036c6db0a51ce1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4036c6db0a51ce1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4036c6db0a51ce1)]
    fn rust_d4036c6db0a51ce1(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4036c6db0a51ce1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4036c6db0a51ce1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4036C6DB0A51CE1,
        GROUP_NAME,
        "count_rust_e_0_9_d4036c6db0a51ce1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4036c6db0a51ce1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4036c6db0a51ce1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4036c6db0a51ce1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4036c6db0a51ce1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4036c6db0a51ce1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4036c6db0a51ce1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4036c6db0a51ce1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4036c6db0a51ce1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4036c6db0a51ce1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4036c6db0a51ce1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4036c6db0a51ce1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4036c6db0a51ce1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4036c6db0a51ce1)]
    fn reference_d4036c6db0a51ce1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4036c6db0a51ce1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f78a4b65c43a5ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5F78A4B65C43A5FF, GROUP_NAME, "count_rust_hr_ws_5f78a4b65c43a5ff")]
    #[bench::empty(args = (0usize), setup = setup_rust_5f78a4b65c43a5ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f78a4b65c43a5ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f78a4b65c43a5ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f78a4b65c43a5ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f78a4b65c43a5ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f78a4b65c43a5ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f78a4b65c43a5ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f78a4b65c43a5ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f78a4b65c43a5ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f78a4b65c43a5ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f78a4b65c43a5ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f78a4b65c43a5ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f78a4b65c43a5ff)]
    fn rust_5f78a4b65c43a5ff(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f78a4b65c43a5ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f78a4b65c43a5ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F78A4B65C43A5FF,
        GROUP_NAME,
        "count_rust_hr_ws_5f78a4b65c43a5ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f78a4b65c43a5ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f78a4b65c43a5ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f78a4b65c43a5ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f78a4b65c43a5ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f78a4b65c43a5ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f78a4b65c43a5ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f78a4b65c43a5ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f78a4b65c43a5ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f78a4b65c43a5ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f78a4b65c43a5ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f78a4b65c43a5ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f78a4b65c43a5ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f78a4b65c43a5ff)]
    fn reference_5f78a4b65c43a5ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f78a4b65c43a5ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3501ca187a0a49e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3501CA187A0A49E6,
        GROUP_NAME,
        "count_rust_pattern_3501ca187a0a49e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3501ca187a0a49e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3501ca187a0a49e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3501ca187a0a49e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3501ca187a0a49e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3501ca187a0a49e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3501ca187a0a49e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3501ca187a0a49e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3501ca187a0a49e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3501ca187a0a49e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3501ca187a0a49e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3501ca187a0a49e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3501ca187a0a49e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3501ca187a0a49e6)]
    fn rust_3501ca187a0a49e6(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3501ca187a0a49e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3501ca187a0a49e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3501CA187A0A49E6,
        GROUP_NAME,
        "count_rust_pattern_3501ca187a0a49e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3501ca187a0a49e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3501ca187a0a49e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3501ca187a0a49e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3501ca187a0a49e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3501ca187a0a49e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3501ca187a0a49e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3501ca187a0a49e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3501ca187a0a49e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3501ca187a0a49e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3501ca187a0a49e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3501ca187a0a49e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3501ca187a0a49e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3501ca187a0a49e6)]
    fn reference_3501ca187a0a49e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3501ca187a0a49e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_431dc96f9e1e3e37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_431DC96F9E1E3E37,
        GROUP_NAME,
        "count_rust_pattern_431dc96f9e1e3e37"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_431dc96f9e1e3e37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_431dc96f9e1e3e37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_431dc96f9e1e3e37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_431dc96f9e1e3e37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_431dc96f9e1e3e37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_431dc96f9e1e3e37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_431dc96f9e1e3e37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_431dc96f9e1e3e37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_431dc96f9e1e3e37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_431dc96f9e1e3e37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_431dc96f9e1e3e37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_431dc96f9e1e3e37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_431dc96f9e1e3e37)]
    fn rust_431dc96f9e1e3e37(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_431dc96f9e1e3e37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_431dc96f9e1e3e37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_431DC96F9E1E3E37,
        GROUP_NAME,
        "count_rust_pattern_431dc96f9e1e3e37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_431dc96f9e1e3e37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_431dc96f9e1e3e37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_431dc96f9e1e3e37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_431dc96f9e1e3e37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_431dc96f9e1e3e37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_431dc96f9e1e3e37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_431dc96f9e1e3e37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_431dc96f9e1e3e37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_431dc96f9e1e3e37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_431dc96f9e1e3e37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_431dc96f9e1e3e37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_431dc96f9e1e3e37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_431dc96f9e1e3e37)]
    fn reference_431dc96f9e1e3e37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_431dc96f9e1e3e37"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47835977c149a0c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47835977C149A0C6,
        GROUP_NAME,
        "count_rust_pattern_47835977c149a0c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47835977c149a0c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47835977c149a0c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47835977c149a0c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47835977c149a0c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47835977c149a0c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47835977c149a0c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47835977c149a0c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47835977c149a0c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47835977c149a0c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47835977c149a0c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47835977c149a0c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47835977c149a0c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47835977c149a0c6)]
    fn rust_47835977c149a0c6(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47835977c149a0c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47835977c149a0c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47835977C149A0C6,
        GROUP_NAME,
        "count_rust_pattern_47835977c149a0c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47835977c149a0c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47835977c149a0c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47835977c149a0c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47835977c149a0c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47835977c149a0c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47835977c149a0c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47835977c149a0c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47835977c149a0c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47835977c149a0c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47835977c149a0c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47835977c149a0c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47835977c149a0c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47835977c149a0c6)]
    fn reference_47835977c149a0c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47835977c149a0c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9b8ba31b1413cf37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9B8BA31B1413CF37,
        GROUP_NAME,
        "count_rust_pattern_9b8ba31b1413cf37"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9b8ba31b1413cf37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9b8ba31b1413cf37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9b8ba31b1413cf37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9b8ba31b1413cf37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9b8ba31b1413cf37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9b8ba31b1413cf37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9b8ba31b1413cf37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9b8ba31b1413cf37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9b8ba31b1413cf37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9b8ba31b1413cf37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9b8ba31b1413cf37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9b8ba31b1413cf37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9b8ba31b1413cf37)]
    fn rust_9b8ba31b1413cf37(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9b8ba31b1413cf37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b8ba31b1413cf37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B8BA31B1413CF37,
        GROUP_NAME,
        "count_rust_pattern_9b8ba31b1413cf37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b8ba31b1413cf37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b8ba31b1413cf37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b8ba31b1413cf37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b8ba31b1413cf37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b8ba31b1413cf37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b8ba31b1413cf37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b8ba31b1413cf37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b8ba31b1413cf37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b8ba31b1413cf37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b8ba31b1413cf37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b8ba31b1413cf37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b8ba31b1413cf37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b8ba31b1413cf37)]
    fn reference_9b8ba31b1413cf37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b8ba31b1413cf37"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de2e05a81b8ddd27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE2E05A81B8DDD27,
        GROUP_NAME,
        "count_rust_pattern_de2e05a81b8ddd27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de2e05a81b8ddd27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de2e05a81b8ddd27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de2e05a81b8ddd27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de2e05a81b8ddd27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de2e05a81b8ddd27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de2e05a81b8ddd27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de2e05a81b8ddd27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de2e05a81b8ddd27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de2e05a81b8ddd27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de2e05a81b8ddd27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de2e05a81b8ddd27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de2e05a81b8ddd27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de2e05a81b8ddd27)]
    fn rust_de2e05a81b8ddd27(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de2e05a81b8ddd27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de2e05a81b8ddd27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE2E05A81B8DDD27,
        GROUP_NAME,
        "count_rust_pattern_de2e05a81b8ddd27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de2e05a81b8ddd27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de2e05a81b8ddd27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de2e05a81b8ddd27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de2e05a81b8ddd27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de2e05a81b8ddd27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de2e05a81b8ddd27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de2e05a81b8ddd27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de2e05a81b8ddd27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de2e05a81b8ddd27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de2e05a81b8ddd27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de2e05a81b8ddd27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de2e05a81b8ddd27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de2e05a81b8ddd27)]
    fn reference_de2e05a81b8ddd27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de2e05a81b8ddd27"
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
                criterion::BenchmarkId::new(RUST_E45C095328096C29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e45c095328096c29(regime);
                    bencher.iter(|| rust_e45c095328096c29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E45C095328096C29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e45c095328096c29(regime);
                    bencher.iter(|| reference_e45c095328096c29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02409D3745A3BDD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02409d3745a3bdd5(regime);
                    bencher.iter(|| rust_02409d3745a3bdd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02409D3745A3BDD5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02409d3745a3bdd5(regime);
                    bencher.iter(|| reference_02409d3745a3bdd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_083D2F8B1F50D7E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_083d2f8b1f50d7e9(regime);
                    bencher.iter(|| rust_083d2f8b1f50d7e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_083D2F8B1F50D7E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_083d2f8b1f50d7e9(regime);
                    bencher.iter(|| reference_083d2f8b1f50d7e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_739E3704C8B3B013.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_739e3704c8b3b013(regime);
                    bencher.iter(|| rust_739e3704c8b3b013(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_739E3704C8B3B013.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_739e3704c8b3b013(regime);
                    bencher.iter(|| reference_739e3704c8b3b013(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECED5ECAA7110E4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eced5ecaa7110e4c(regime);
                    bencher.iter(|| rust_eced5ecaa7110e4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECED5ECAA7110E4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eced5ecaa7110e4c(regime);
                    bencher.iter(|| reference_eced5ecaa7110e4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4036C6DB0A51CE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4036c6db0a51ce1(regime);
                    bencher.iter(|| rust_d4036c6db0a51ce1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4036C6DB0A51CE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4036c6db0a51ce1(regime);
                    bencher.iter(|| reference_d4036c6db0a51ce1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F78A4B65C43A5FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f78a4b65c43a5ff(regime);
                    bencher.iter(|| rust_5f78a4b65c43a5ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F78A4B65C43A5FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f78a4b65c43a5ff(regime);
                    bencher.iter(|| reference_5f78a4b65c43a5ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3501CA187A0A49E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3501ca187a0a49e6(regime);
                    bencher.iter(|| rust_3501ca187a0a49e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3501CA187A0A49E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3501ca187a0a49e6(regime);
                    bencher.iter(|| reference_3501ca187a0a49e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_431DC96F9E1E3E37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_431dc96f9e1e3e37(regime);
                    bencher.iter(|| rust_431dc96f9e1e3e37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_431DC96F9E1E3E37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_431dc96f9e1e3e37(regime);
                    bencher.iter(|| reference_431dc96f9e1e3e37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47835977C149A0C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47835977c149a0c6(regime);
                    bencher.iter(|| rust_47835977c149a0c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47835977C149A0C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47835977c149a0c6(regime);
                    bencher.iter(|| reference_47835977c149a0c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9B8BA31B1413CF37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9b8ba31b1413cf37(regime);
                    bencher.iter(|| rust_9b8ba31b1413cf37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B8BA31B1413CF37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b8ba31b1413cf37(regime);
                    bencher.iter(|| reference_9b8ba31b1413cf37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE2E05A81B8DDD27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de2e05a81b8ddd27(regime);
                    bencher.iter(|| rust_de2e05a81b8ddd27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE2E05A81B8DDD27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de2e05a81b8ddd27(regime);
                    bencher.iter(|| reference_de2e05a81b8ddd27(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_E45C095328096C29 , REFERENCE_E45C095328096C29 , RUST_02409D3745A3BDD5 , REFERENCE_02409D3745A3BDD5 , RUST_083D2F8B1F50D7E9 , REFERENCE_083D2F8B1F50D7E9 , RUST_739E3704C8B3B013 , REFERENCE_739E3704C8B3B013 , RUST_ECED5ECAA7110E4C , REFERENCE_ECED5ECAA7110E4C , RUST_D4036C6DB0A51CE1 , REFERENCE_D4036C6DB0A51CE1 , RUST_5F78A4B65C43A5FF , REFERENCE_5F78A4B65C43A5FF , RUST_3501CA187A0A49E6 , REFERENCE_3501CA187A0A49E6 , RUST_431DC96F9E1E3E37 , REFERENCE_431DC96F9E1E3E37 , RUST_47835977C149A0C6 , REFERENCE_47835977C149A0C6 , RUST_9B8BA31B1413CF37 , REFERENCE_9B8BA31B1413CF37 , RUST_DE2E05A81B8DDD27 , REFERENCE_DE2E05A81B8DDD27] , } , } ,);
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
