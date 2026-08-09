//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_alternation_unicode_001";
regexity::regex!(Native0, "(homepage.txt)|(download.txt)", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(homepage.txt)|(download.txt)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(,?)\\s*\\\\+\"[^\\\\+\"]*\\\\+\":null,?|,(})",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(,?)\\s*\\\\+\"[^\\\\+\"]*\\\\+\":null,?|,(})",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(,?)\\s*\\\"[^\\\"]*\\\":null,?|,(})",
    dialect = DotNet
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(,?)\\s*\\\"[^\\\"]*\\\":null,?|,(})",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[\\\"'].+?[\\\"']|[^ ]+", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[\\\"'].+?[\\\"']|[^ ]+", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "[\\\\/,|~_-]+\\s*|\\s*[\\\\/,|~_-]+",
    dialect = DotNet
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[\\\\/,|~_-]+\\s*|\\s*[\\\\/,|~_-]+", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\$\\{(?<braced>[^}]+)\\}|\\$(?<bare>\\w+)",
    dialect = DotNet
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\$\\{(?<braced>[^}]+)\\}|\\$(?<bare>\\w+)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\%(?<win>\\w+)\\%|\\$\\{(?<braced>[^}]+)\\}|\\$(?<bare>\\w+)",
    dialect = DotNet
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\%(?<win>\\w+)\\%|\\$\\{(?<braced>[^}]+)\\}|\\$(?<bare>\\w+)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\[(?:.*?)\\]|\\((?:.*?)\\)", dialect = DotNet);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\[(?:.*?)\\]|\\((?:.*?)\\)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\s|_|\\W", dialect = DotNet);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\s|_|\\W", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "시즌|シーズン|сезон|season|sæson|saison|staffel|series|stagione|säsong|seizoen|seasong|sezon|sezona|sezóna|sezonul|série|séria|serie|seria|temporada|kausi",
    dialect = DotNet
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "시즌|シーズン|сезон|season|sæson|saison|staffel|series|stagione|säsong|seizoen|seasong|sezon|sezona|sezóna|sezonul|série|séria|serie|seria|temporada|kausi",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
static ENTRIES: [support::Entry; 10usize] = [
    support::Entry {
        local: 0usize,
        index: 3071usize,
        id: "92d7fbb76878e921",
        pattern: "(homepage.txt)|(download.txt)",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/License/LicenseReader.cs",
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
        index: 612usize,
        id: "f43699a2d67e1789",
        pattern: "(,?)\\s*\\\\+\"[^\\\\+\"]*\\\\+\":null,?|,(})",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-sdk-for-net/blob/7e3ea53d6440b00c236e568a6398be0ecbd9b932/common/ManagementTestShared/Redesign/ResponseNullFilterPolicy.cs",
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
        index: 611usize,
        id: "55053e89b8ca98c6",
        pattern: "(,?)\\s*\\\"[^\\\"]*\\\":null,?|,(})",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-sdk-for-net/blob/7e3ea53d6440b00c236e568a6398be0ecbd9b932/common/ManagementTestShared/Redesign/ResponseNullFilterPolicy.cs",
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
        index: 5616usize,
        id: "dc20cccc976d0500",
        pattern: "[\\\"'].+?[\\\"']|[^ ]+",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/sdk/blob/dc0c776d17d3d00a98381d32c2ed3b7f8c749823/src/TemplateEngine/Tools/Microsoft.TemplateEngine.Authoring.CLI/Commands/Verify/VerifyCommandArgs.cs",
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
        index: 5653usize,
        id: "5de7d8b4be4e7e8f",
        pattern: "[\\\\/,|~_-]+\\s*|\\s*[\\\\/,|~_-]+",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Abstract/PublicBrazilianIndexerBase.cs",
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
        index: 6306usize,
        id: "855804d349e7955e",
        pattern: "\\$\\{(?<braced>[^}]+)\\}|\\$(?<bare>\\w+)",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Utility/Utility.cs",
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
        index: 6355usize,
        id: "f0209fb36e46221a",
        pattern: "\\%(?<win>\\w+)\\%|\\$\\{(?<braced>[^}]+)\\}|\\$(?<bare>\\w+)",
        engine: ".NET Regex",
        url: "https://github.com/duplicati/duplicati/blob/19b7cbe239ab1e054d6701b63d6da318bc4f9c36/Duplicati/Library/Utility/Utility.cs",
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
        index: 7326usize,
        id: "449a021586d1a194",
        pattern: "\\[(?:.*?)\\]|\\((?:.*?)\\)",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/Abstract/PublicBrazilianIndexerBase.cs",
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
        index: 8372usize,
        id: "2d43f418fb936bfa",
        pattern: "\\s|_|\\W",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Organizer/FileNameBuilderTokenEqualityComparer.cs",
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
        index: 13996usize,
        id: "824a74fda3209d03",
        pattern: "시즌|シーズン|сезон|season|sæson|saison|staffel|series|stagione|säsong|seizoen|seasong|sezon|sezona|sezóna|sezonul|série|séria|serie|seria|temporada|kausi",
        engine: ".NET Regex",
        url: "https://github.com/jellyfin/jellyfin/blob/904699ba21be3479f6133f3903f87f8adfe81c53/Emby.Naming/TV/SeasonPathParser.cs",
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
];
mod measurements {
    use super::*;
    fn setup_native_92d7fbb76878e921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92D7FBB76878E921,
        GROUP_NAME,
        "count_dotnet_homepage_txt_download_txt_92d7fbb76878e921"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92d7fbb76878e921)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92d7fbb76878e921)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92d7fbb76878e921)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92d7fbb76878e921)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92d7fbb76878e921)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92d7fbb76878e921)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92d7fbb76878e921)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92d7fbb76878e921)]
    #[bench::space_run(args = (8usize), setup = setup_native_92d7fbb76878e921)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92d7fbb76878e921)]
    #[bench::alternating(args = (10usize), setup = setup_native_92d7fbb76878e921)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92d7fbb76878e921)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92d7fbb76878e921)]
    fn native_92d7fbb76878e921(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92d7fbb76878e921"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92d7fbb76878e921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92D7FBB76878E921,
        GROUP_NAME,
        "count_rust_homepage_txt_download_txt_92d7fbb76878e921"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92d7fbb76878e921)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92d7fbb76878e921)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92d7fbb76878e921)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92d7fbb76878e921)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92d7fbb76878e921)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92d7fbb76878e921)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92d7fbb76878e921)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92d7fbb76878e921)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92d7fbb76878e921)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92d7fbb76878e921)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92d7fbb76878e921)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92d7fbb76878e921)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92d7fbb76878e921)]
    fn rust_92d7fbb76878e921(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92d7fbb76878e921"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92d7fbb76878e921(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92D7FBB76878E921,
        GROUP_NAME,
        "count_rust_homepage_txt_download_txt_92d7fbb76878e921"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92d7fbb76878e921)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92d7fbb76878e921)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92d7fbb76878e921)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92d7fbb76878e921)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92d7fbb76878e921)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92d7fbb76878e921)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92d7fbb76878e921)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92d7fbb76878e921)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92d7fbb76878e921)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92d7fbb76878e921)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92d7fbb76878e921)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92d7fbb76878e921)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92d7fbb76878e921)]
    fn reference_92d7fbb76878e921(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92d7fbb76878e921"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f43699a2d67e1789(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F43699A2D67E1789,
        GROUP_NAME,
        "count_dotnet_s_null_f43699a2d67e1789"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f43699a2d67e1789)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f43699a2d67e1789)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f43699a2d67e1789)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f43699a2d67e1789)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f43699a2d67e1789)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f43699a2d67e1789)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f43699a2d67e1789)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f43699a2d67e1789)]
    #[bench::space_run(args = (8usize), setup = setup_native_f43699a2d67e1789)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f43699a2d67e1789)]
    #[bench::alternating(args = (10usize), setup = setup_native_f43699a2d67e1789)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f43699a2d67e1789)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f43699a2d67e1789)]
    fn native_f43699a2d67e1789(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f43699a2d67e1789"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f43699a2d67e1789(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F43699A2D67E1789,
        GROUP_NAME,
        "count_rust_s_null_f43699a2d67e1789"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f43699a2d67e1789)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f43699a2d67e1789)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f43699a2d67e1789)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f43699a2d67e1789)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f43699a2d67e1789)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f43699a2d67e1789)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f43699a2d67e1789)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f43699a2d67e1789)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f43699a2d67e1789)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f43699a2d67e1789)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f43699a2d67e1789)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f43699a2d67e1789)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f43699a2d67e1789)]
    fn rust_f43699a2d67e1789(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f43699a2d67e1789"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f43699a2d67e1789(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F43699A2D67E1789,
        GROUP_NAME,
        "count_rust_s_null_f43699a2d67e1789"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f43699a2d67e1789)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f43699a2d67e1789)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f43699a2d67e1789)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f43699a2d67e1789)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f43699a2d67e1789)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f43699a2d67e1789)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f43699a2d67e1789)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f43699a2d67e1789)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f43699a2d67e1789)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f43699a2d67e1789)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f43699a2d67e1789)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f43699a2d67e1789)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f43699a2d67e1789)]
    fn reference_f43699a2d67e1789(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f43699a2d67e1789"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55053e89b8ca98c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55053E89B8CA98C6,
        GROUP_NAME,
        "count_dotnet_s_null_55053e89b8ca98c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55053e89b8ca98c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55053e89b8ca98c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55053e89b8ca98c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55053e89b8ca98c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55053e89b8ca98c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55053e89b8ca98c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55053e89b8ca98c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55053e89b8ca98c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_55053e89b8ca98c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55053e89b8ca98c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_55053e89b8ca98c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55053e89b8ca98c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55053e89b8ca98c6)]
    fn native_55053e89b8ca98c6(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55053e89b8ca98c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55053e89b8ca98c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55053E89B8CA98C6,
        GROUP_NAME,
        "count_rust_s_null_55053e89b8ca98c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55053e89b8ca98c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55053e89b8ca98c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55053e89b8ca98c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55053e89b8ca98c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55053e89b8ca98c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55053e89b8ca98c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55053e89b8ca98c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55053e89b8ca98c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55053e89b8ca98c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55053e89b8ca98c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55053e89b8ca98c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55053e89b8ca98c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55053e89b8ca98c6)]
    fn rust_55053e89b8ca98c6(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55053e89b8ca98c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55053e89b8ca98c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55053E89B8CA98C6,
        GROUP_NAME,
        "count_rust_s_null_55053e89b8ca98c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55053e89b8ca98c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55053e89b8ca98c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55053e89b8ca98c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55053e89b8ca98c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55053e89b8ca98c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55053e89b8ca98c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55053e89b8ca98c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55053e89b8ca98c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55053e89b8ca98c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55053e89b8ca98c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55053e89b8ca98c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55053e89b8ca98c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55053e89b8ca98c6)]
    fn reference_55053e89b8ca98c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55053e89b8ca98c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc20cccc976d0500(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC20CCCC976D0500,
        GROUP_NAME,
        "count_rust_pattern_dc20cccc976d0500"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc20cccc976d0500)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc20cccc976d0500)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc20cccc976d0500)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc20cccc976d0500)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc20cccc976d0500)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc20cccc976d0500)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc20cccc976d0500)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc20cccc976d0500)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc20cccc976d0500)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc20cccc976d0500)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc20cccc976d0500)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc20cccc976d0500)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc20cccc976d0500)]
    fn rust_dc20cccc976d0500(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc20cccc976d0500"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc20cccc976d0500(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC20CCCC976D0500,
        GROUP_NAME,
        "count_rust_pattern_dc20cccc976d0500"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc20cccc976d0500)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc20cccc976d0500)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc20cccc976d0500)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc20cccc976d0500)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc20cccc976d0500)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc20cccc976d0500)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc20cccc976d0500)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc20cccc976d0500)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc20cccc976d0500)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc20cccc976d0500)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc20cccc976d0500)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc20cccc976d0500)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc20cccc976d0500)]
    fn reference_dc20cccc976d0500(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc20cccc976d0500"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5de7d8b4be4e7e8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5DE7D8B4BE4E7E8F, GROUP_NAME, "count_rust_s_s_5de7d8b4be4e7e8f")]
    #[bench::empty(args = (0usize), setup = setup_rust_5de7d8b4be4e7e8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5de7d8b4be4e7e8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5de7d8b4be4e7e8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5de7d8b4be4e7e8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5de7d8b4be4e7e8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5de7d8b4be4e7e8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5de7d8b4be4e7e8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5de7d8b4be4e7e8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5de7d8b4be4e7e8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5de7d8b4be4e7e8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5de7d8b4be4e7e8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5de7d8b4be4e7e8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5de7d8b4be4e7e8f)]
    fn rust_5de7d8b4be4e7e8f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5de7d8b4be4e7e8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5de7d8b4be4e7e8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DE7D8B4BE4E7E8F,
        GROUP_NAME,
        "count_rust_s_s_5de7d8b4be4e7e8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5de7d8b4be4e7e8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5de7d8b4be4e7e8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5de7d8b4be4e7e8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5de7d8b4be4e7e8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5de7d8b4be4e7e8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5de7d8b4be4e7e8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5de7d8b4be4e7e8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5de7d8b4be4e7e8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5de7d8b4be4e7e8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5de7d8b4be4e7e8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5de7d8b4be4e7e8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5de7d8b4be4e7e8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5de7d8b4be4e7e8f)]
    fn reference_5de7d8b4be4e7e8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5de7d8b4be4e7e8f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_855804d349e7955e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_855804D349E7955E,
        GROUP_NAME,
        "count_dotnet_braced_bare_w_855804d349e7955e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_855804d349e7955e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_855804d349e7955e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_855804d349e7955e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_855804d349e7955e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_855804d349e7955e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_855804d349e7955e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_855804d349e7955e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_855804d349e7955e)]
    #[bench::space_run(args = (8usize), setup = setup_native_855804d349e7955e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_855804d349e7955e)]
    #[bench::alternating(args = (10usize), setup = setup_native_855804d349e7955e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_855804d349e7955e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_855804d349e7955e)]
    fn native_855804d349e7955e(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_855804d349e7955e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_855804d349e7955e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_855804D349E7955E,
        GROUP_NAME,
        "count_rust_braced_bare_w_855804d349e7955e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_855804d349e7955e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_855804d349e7955e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_855804d349e7955e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_855804d349e7955e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_855804d349e7955e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_855804d349e7955e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_855804d349e7955e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_855804d349e7955e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_855804d349e7955e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_855804d349e7955e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_855804d349e7955e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_855804d349e7955e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_855804d349e7955e)]
    fn rust_855804d349e7955e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_855804d349e7955e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_855804d349e7955e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_855804D349E7955E,
        GROUP_NAME,
        "count_rust_braced_bare_w_855804d349e7955e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_855804d349e7955e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_855804d349e7955e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_855804d349e7955e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_855804d349e7955e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_855804d349e7955e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_855804d349e7955e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_855804d349e7955e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_855804d349e7955e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_855804d349e7955e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_855804d349e7955e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_855804d349e7955e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_855804d349e7955e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_855804d349e7955e)]
    fn reference_855804d349e7955e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_855804d349e7955e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0209fb36e46221a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0209FB36E46221A,
        GROUP_NAME,
        "count_dotnet_win_w_braced_bare_f0209fb36e46221a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0209fb36e46221a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0209fb36e46221a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0209fb36e46221a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0209fb36e46221a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0209fb36e46221a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0209fb36e46221a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0209fb36e46221a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0209fb36e46221a)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0209fb36e46221a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0209fb36e46221a)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0209fb36e46221a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0209fb36e46221a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0209fb36e46221a)]
    fn native_f0209fb36e46221a(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0209fb36e46221a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0209fb36e46221a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0209FB36E46221A,
        GROUP_NAME,
        "count_rust_win_w_braced_bare_f0209fb36e46221a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0209fb36e46221a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0209fb36e46221a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0209fb36e46221a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0209fb36e46221a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0209fb36e46221a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0209fb36e46221a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0209fb36e46221a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0209fb36e46221a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0209fb36e46221a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0209fb36e46221a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0209fb36e46221a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0209fb36e46221a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0209fb36e46221a)]
    fn rust_f0209fb36e46221a(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0209fb36e46221a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0209fb36e46221a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0209FB36E46221A,
        GROUP_NAME,
        "count_rust_win_w_braced_bare_f0209fb36e46221a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0209fb36e46221a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0209fb36e46221a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0209fb36e46221a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0209fb36e46221a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0209fb36e46221a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0209fb36e46221a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0209fb36e46221a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0209fb36e46221a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0209fb36e46221a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0209fb36e46221a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0209fb36e46221a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0209fb36e46221a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0209fb36e46221a)]
    fn reference_f0209fb36e46221a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0209fb36e46221a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_449a021586d1a194(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_449A021586D1A194,
        GROUP_NAME,
        "count_rust_pattern_449a021586d1a194"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_449a021586d1a194)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_449a021586d1a194)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_449a021586d1a194)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_449a021586d1a194)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_449a021586d1a194)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_449a021586d1a194)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_449a021586d1a194)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_449a021586d1a194)]
    #[bench::space_run(args = (8usize), setup = setup_rust_449a021586d1a194)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_449a021586d1a194)]
    #[bench::alternating(args = (10usize), setup = setup_rust_449a021586d1a194)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_449a021586d1a194)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_449a021586d1a194)]
    fn rust_449a021586d1a194(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_449a021586d1a194"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_449a021586d1a194(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_449A021586D1A194,
        GROUP_NAME,
        "count_rust_pattern_449a021586d1a194"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_449a021586d1a194)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_449a021586d1a194)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_449a021586d1a194)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_449a021586d1a194)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_449a021586d1a194)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_449a021586d1a194)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_449a021586d1a194)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_449a021586d1a194)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_449a021586d1a194)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_449a021586d1a194)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_449a021586d1a194)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_449a021586d1a194)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_449a021586d1a194)]
    fn reference_449a021586d1a194(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_449a021586d1a194"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d43f418fb936bfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2D43F418FB936BFA,
        GROUP_NAME,
        "count_dotnet_s_w_2d43f418fb936bfa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2d43f418fb936bfa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d43f418fb936bfa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d43f418fb936bfa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d43f418fb936bfa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d43f418fb936bfa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d43f418fb936bfa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d43f418fb936bfa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d43f418fb936bfa)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d43f418fb936bfa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d43f418fb936bfa)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d43f418fb936bfa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d43f418fb936bfa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d43f418fb936bfa)]
    fn native_2d43f418fb936bfa(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d43f418fb936bfa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d43f418fb936bfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2D43F418FB936BFA, GROUP_NAME, "count_rust_s_w_2d43f418fb936bfa")]
    #[bench::empty(args = (0usize), setup = setup_rust_2d43f418fb936bfa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d43f418fb936bfa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d43f418fb936bfa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d43f418fb936bfa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d43f418fb936bfa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d43f418fb936bfa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d43f418fb936bfa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d43f418fb936bfa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d43f418fb936bfa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d43f418fb936bfa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d43f418fb936bfa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d43f418fb936bfa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d43f418fb936bfa)]
    fn rust_2d43f418fb936bfa(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d43f418fb936bfa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d43f418fb936bfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D43F418FB936BFA,
        GROUP_NAME,
        "count_rust_s_w_2d43f418fb936bfa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d43f418fb936bfa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d43f418fb936bfa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d43f418fb936bfa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d43f418fb936bfa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d43f418fb936bfa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d43f418fb936bfa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d43f418fb936bfa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d43f418fb936bfa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d43f418fb936bfa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d43f418fb936bfa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d43f418fb936bfa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d43f418fb936bfa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d43f418fb936bfa)]
    fn reference_2d43f418fb936bfa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d43f418fb936bfa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_824a74fda3209d03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_824A74FDA3209D03,
        GROUP_NAME,
        "count_rust_season_s_son_saison_824a74fda3209d03"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_824a74fda3209d03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_824a74fda3209d03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_824a74fda3209d03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_824a74fda3209d03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_824a74fda3209d03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_824a74fda3209d03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_824a74fda3209d03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_824a74fda3209d03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_824a74fda3209d03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_824a74fda3209d03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_824a74fda3209d03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_824a74fda3209d03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_824a74fda3209d03)]
    fn rust_824a74fda3209d03(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_824a74fda3209d03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_824a74fda3209d03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_824A74FDA3209D03,
        GROUP_NAME,
        "count_rust_season_s_son_saison_824a74fda3209d03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_824a74fda3209d03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_824a74fda3209d03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_824a74fda3209d03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_824a74fda3209d03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_824a74fda3209d03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_824a74fda3209d03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_824a74fda3209d03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_824a74fda3209d03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_824a74fda3209d03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_824a74fda3209d03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_824a74fda3209d03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_824a74fda3209d03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_824a74fda3209d03)]
    fn reference_824a74fda3209d03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_824a74fda3209d03"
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
                criterion::BenchmarkId::new(NATIVE_92D7FBB76878E921.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92d7fbb76878e921(regime);
                    bencher.iter(|| native_92d7fbb76878e921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92D7FBB76878E921.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92d7fbb76878e921(regime);
                    bencher.iter(|| rust_92d7fbb76878e921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92D7FBB76878E921.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92d7fbb76878e921(regime);
                    bencher.iter(|| reference_92d7fbb76878e921(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F43699A2D67E1789.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f43699a2d67e1789(regime);
                    bencher.iter(|| native_f43699a2d67e1789(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F43699A2D67E1789.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f43699a2d67e1789(regime);
                    bencher.iter(|| rust_f43699a2d67e1789(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F43699A2D67E1789.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f43699a2d67e1789(regime);
                    bencher.iter(|| reference_f43699a2d67e1789(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55053E89B8CA98C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55053e89b8ca98c6(regime);
                    bencher.iter(|| native_55053e89b8ca98c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55053E89B8CA98C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55053e89b8ca98c6(regime);
                    bencher.iter(|| rust_55053e89b8ca98c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55053E89B8CA98C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55053e89b8ca98c6(regime);
                    bencher.iter(|| reference_55053e89b8ca98c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC20CCCC976D0500.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc20cccc976d0500(regime);
                    bencher.iter(|| rust_dc20cccc976d0500(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC20CCCC976D0500.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc20cccc976d0500(regime);
                    bencher.iter(|| reference_dc20cccc976d0500(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DE7D8B4BE4E7E8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5de7d8b4be4e7e8f(regime);
                    bencher.iter(|| rust_5de7d8b4be4e7e8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DE7D8B4BE4E7E8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5de7d8b4be4e7e8f(regime);
                    bencher.iter(|| reference_5de7d8b4be4e7e8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_855804D349E7955E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_855804d349e7955e(regime);
                    bencher.iter(|| native_855804d349e7955e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_855804D349E7955E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_855804d349e7955e(regime);
                    bencher.iter(|| rust_855804d349e7955e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_855804D349E7955E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_855804d349e7955e(regime);
                    bencher.iter(|| reference_855804d349e7955e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0209FB36E46221A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0209fb36e46221a(regime);
                    bencher.iter(|| native_f0209fb36e46221a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0209FB36E46221A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0209fb36e46221a(regime);
                    bencher.iter(|| rust_f0209fb36e46221a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0209FB36E46221A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0209fb36e46221a(regime);
                    bencher.iter(|| reference_f0209fb36e46221a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_449A021586D1A194.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_449a021586d1a194(regime);
                    bencher.iter(|| rust_449a021586d1a194(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_449A021586D1A194.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_449a021586d1a194(regime);
                    bencher.iter(|| reference_449a021586d1a194(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D43F418FB936BFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d43f418fb936bfa(regime);
                    bencher.iter(|| native_2d43f418fb936bfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D43F418FB936BFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d43f418fb936bfa(regime);
                    bencher.iter(|| rust_2d43f418fb936bfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D43F418FB936BFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d43f418fb936bfa(regime);
                    bencher.iter(|| reference_2d43f418fb936bfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_824A74FDA3209D03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_824a74fda3209d03(regime);
                    bencher.iter(|| rust_824a74fda3209d03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_824A74FDA3209D03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_824a74fda3209d03(regime);
                    bencher.iter(|| reference_824a74fda3209d03(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_92D7FBB76878E921 , RUST_92D7FBB76878E921 , REFERENCE_92D7FBB76878E921 , NATIVE_F43699A2D67E1789 , RUST_F43699A2D67E1789 , REFERENCE_F43699A2D67E1789 , NATIVE_55053E89B8CA98C6 , RUST_55053E89B8CA98C6 , REFERENCE_55053E89B8CA98C6 , RUST_DC20CCCC976D0500 , REFERENCE_DC20CCCC976D0500 , RUST_5DE7D8B4BE4E7E8F , REFERENCE_5DE7D8B4BE4E7E8F , NATIVE_855804D349E7955E , RUST_855804D349E7955E , REFERENCE_855804D349E7955E , NATIVE_F0209FB36E46221A , RUST_F0209FB36E46221A , REFERENCE_F0209FB36E46221A , RUST_449A021586D1A194 , REFERENCE_449A021586D1A194 , NATIVE_2D43F418FB936BFA , RUST_2D43F418FB936BFA , REFERENCE_2D43F418FB936BFA , RUST_824A74FDA3209D03 , REFERENCE_824A74FDA3209D03] , } , } ,);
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
