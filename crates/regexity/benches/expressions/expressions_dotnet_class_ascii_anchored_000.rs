//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_class_ascii_anchored_000";
regexity::regex!(Native0, "^([a-zA-Z]:)", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^([a-zA-Z]:)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[fdbspFDBSP][1-9]$", dialect = DotNet);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[fdbspFDBSP][1-9]$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[a-zA-Z]:\\\\", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[a-zA-Z]:\\\\", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[A-Za-z]:$", dialect = DotNet);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[A-Za-z]:$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^abc[-_. ]xyz", dialect = DotNet);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^abc[-_. ]xyz", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(?i)\\bago", dialect = DotNet);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(?i)\\bago", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
static ENTRIES: [support::Entry; 6usize] = [
    support::Entry {
        local: 0usize,
        index: 9852usize,
        id: "93d8e4570573fcba",
        pattern: "^([a-zA-Z]:)",
        engine: ".NET Regex",
        url: "https://github.com/microsoft/PowerToys/blob/885459a2f4d63bc9548e3b015490c6e16876ad9a/src/modules/launcher/Plugins/Community.PowerToys.Run.Plugin.VSCodeWorkspaces/SystemPath.cs",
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
        index: 11671usize,
        id: "f4ac54d9ae21ada4",
        pattern: "^[fdbspFDBSP][1-9]$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Websites/Websites/Validations/ValidateServerFarmAttribute.cs",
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
        index: 11558usize,
        id: "bbed514fe8248f49",
        pattern: "^[a-zA-Z]:\\\\",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Common/Extensions/PathExtensions.cs",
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
        index: 11195usize,
        id: "f18151db4d4a6fd7",
        pattern: "^[A-Za-z]:$",
        engine: ".NET Regex",
        url: "https://github.com/fsprojects/FAKE/blob/e8e1cae79e3573167d7421c622b51adc8c536004/src/app/Fake.IO.FileSystem/Globbing.fs",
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
        index: 12371usize,
        id: "b6d51266a8ea91e0",
        pattern: "^abc[-_. ]xyz",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/Parser.cs",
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
        index: 1494usize,
        id: "84c118753ce6608d",
        pattern: "(?i)\\bago",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Utils/DateTimeUtil.cs",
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
];
mod measurements {
    use super::*;
    fn setup_rust_93d8e4570573fcba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93D8E4570573FCBA,
        GROUP_NAME,
        "count_rust_a_za_z_93d8e4570573fcba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93d8e4570573fcba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93d8e4570573fcba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93d8e4570573fcba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93d8e4570573fcba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93d8e4570573fcba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93d8e4570573fcba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93d8e4570573fcba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93d8e4570573fcba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93d8e4570573fcba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93d8e4570573fcba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93d8e4570573fcba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93d8e4570573fcba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93d8e4570573fcba)]
    fn rust_93d8e4570573fcba(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93d8e4570573fcba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93d8e4570573fcba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93D8E4570573FCBA,
        GROUP_NAME,
        "count_rust_a_za_z_93d8e4570573fcba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93d8e4570573fcba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93d8e4570573fcba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93d8e4570573fcba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93d8e4570573fcba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93d8e4570573fcba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93d8e4570573fcba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93d8e4570573fcba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93d8e4570573fcba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93d8e4570573fcba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93d8e4570573fcba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93d8e4570573fcba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93d8e4570573fcba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93d8e4570573fcba)]
    fn reference_93d8e4570573fcba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93d8e4570573fcba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4ac54d9ae21ada4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4AC54D9AE21ADA4,
        GROUP_NAME,
        "count_dotnet_fdbspfdbsp_1_9_f4ac54d9ae21ada4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4ac54d9ae21ada4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4ac54d9ae21ada4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4ac54d9ae21ada4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4ac54d9ae21ada4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4ac54d9ae21ada4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4ac54d9ae21ada4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4ac54d9ae21ada4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4ac54d9ae21ada4)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4ac54d9ae21ada4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4ac54d9ae21ada4)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4ac54d9ae21ada4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4ac54d9ae21ada4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4ac54d9ae21ada4)]
    fn native_f4ac54d9ae21ada4(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4ac54d9ae21ada4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4ac54d9ae21ada4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4AC54D9AE21ADA4,
        GROUP_NAME,
        "count_rust_fdbspfdbsp_1_9_f4ac54d9ae21ada4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4ac54d9ae21ada4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4ac54d9ae21ada4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4ac54d9ae21ada4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4ac54d9ae21ada4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4ac54d9ae21ada4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4ac54d9ae21ada4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4ac54d9ae21ada4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4ac54d9ae21ada4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4ac54d9ae21ada4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4ac54d9ae21ada4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4ac54d9ae21ada4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4ac54d9ae21ada4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4ac54d9ae21ada4)]
    fn rust_f4ac54d9ae21ada4(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4ac54d9ae21ada4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4ac54d9ae21ada4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4AC54D9AE21ADA4,
        GROUP_NAME,
        "count_rust_fdbspfdbsp_1_9_f4ac54d9ae21ada4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4ac54d9ae21ada4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4ac54d9ae21ada4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4ac54d9ae21ada4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4ac54d9ae21ada4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4ac54d9ae21ada4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4ac54d9ae21ada4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4ac54d9ae21ada4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4ac54d9ae21ada4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4ac54d9ae21ada4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4ac54d9ae21ada4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4ac54d9ae21ada4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4ac54d9ae21ada4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4ac54d9ae21ada4)]
    fn reference_f4ac54d9ae21ada4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4ac54d9ae21ada4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbed514fe8248f49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBED514FE8248F49,
        GROUP_NAME,
        "count_rust_a_za_z_bbed514fe8248f49"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bbed514fe8248f49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbed514fe8248f49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbed514fe8248f49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbed514fe8248f49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbed514fe8248f49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbed514fe8248f49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbed514fe8248f49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbed514fe8248f49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbed514fe8248f49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbed514fe8248f49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbed514fe8248f49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbed514fe8248f49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbed514fe8248f49)]
    fn rust_bbed514fe8248f49(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbed514fe8248f49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbed514fe8248f49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBED514FE8248F49,
        GROUP_NAME,
        "count_rust_a_za_z_bbed514fe8248f49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbed514fe8248f49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbed514fe8248f49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbed514fe8248f49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbed514fe8248f49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbed514fe8248f49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbed514fe8248f49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbed514fe8248f49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbed514fe8248f49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbed514fe8248f49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbed514fe8248f49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbed514fe8248f49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbed514fe8248f49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbed514fe8248f49)]
    fn reference_bbed514fe8248f49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbed514fe8248f49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f18151db4d4a6fd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F18151DB4D4A6FD7,
        GROUP_NAME,
        "count_dotnet_a_za_z_f18151db4d4a6fd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f18151db4d4a6fd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f18151db4d4a6fd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f18151db4d4a6fd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f18151db4d4a6fd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f18151db4d4a6fd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f18151db4d4a6fd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f18151db4d4a6fd7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f18151db4d4a6fd7)]
    #[bench::space_run(args = (8usize), setup = setup_native_f18151db4d4a6fd7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f18151db4d4a6fd7)]
    #[bench::alternating(args = (10usize), setup = setup_native_f18151db4d4a6fd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f18151db4d4a6fd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f18151db4d4a6fd7)]
    fn native_f18151db4d4a6fd7(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f18151db4d4a6fd7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f18151db4d4a6fd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F18151DB4D4A6FD7,
        GROUP_NAME,
        "count_rust_a_za_z_f18151db4d4a6fd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f18151db4d4a6fd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f18151db4d4a6fd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f18151db4d4a6fd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f18151db4d4a6fd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f18151db4d4a6fd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f18151db4d4a6fd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f18151db4d4a6fd7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f18151db4d4a6fd7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f18151db4d4a6fd7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f18151db4d4a6fd7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f18151db4d4a6fd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f18151db4d4a6fd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f18151db4d4a6fd7)]
    fn rust_f18151db4d4a6fd7(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f18151db4d4a6fd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f18151db4d4a6fd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F18151DB4D4A6FD7,
        GROUP_NAME,
        "count_rust_a_za_z_f18151db4d4a6fd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f18151db4d4a6fd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f18151db4d4a6fd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f18151db4d4a6fd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f18151db4d4a6fd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f18151db4d4a6fd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f18151db4d4a6fd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f18151db4d4a6fd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f18151db4d4a6fd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f18151db4d4a6fd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f18151db4d4a6fd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f18151db4d4a6fd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f18151db4d4a6fd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f18151db4d4a6fd7)]
    fn reference_f18151db4d4a6fd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f18151db4d4a6fd7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6d51266a8ea91e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6D51266A8EA91E0,
        GROUP_NAME,
        "count_rust_abc_xyz_b6d51266a8ea91e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6d51266a8ea91e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6d51266a8ea91e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6d51266a8ea91e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6d51266a8ea91e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6d51266a8ea91e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6d51266a8ea91e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6d51266a8ea91e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6d51266a8ea91e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6d51266a8ea91e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6d51266a8ea91e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6d51266a8ea91e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6d51266a8ea91e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6d51266a8ea91e0)]
    fn rust_b6d51266a8ea91e0(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6d51266a8ea91e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6d51266a8ea91e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6D51266A8EA91E0,
        GROUP_NAME,
        "count_rust_abc_xyz_b6d51266a8ea91e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6d51266a8ea91e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6d51266a8ea91e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6d51266a8ea91e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6d51266a8ea91e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6d51266a8ea91e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6d51266a8ea91e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6d51266a8ea91e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6d51266a8ea91e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6d51266a8ea91e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6d51266a8ea91e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6d51266a8ea91e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6d51266a8ea91e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6d51266a8ea91e0)]
    fn reference_b6d51266a8ea91e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6d51266a8ea91e0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84c118753ce6608d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84C118753CE6608D,
        GROUP_NAME,
        "count_dotnet_i_bago_84c118753ce6608d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84c118753ce6608d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84c118753ce6608d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84c118753ce6608d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84c118753ce6608d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84c118753ce6608d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84c118753ce6608d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84c118753ce6608d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84c118753ce6608d)]
    #[bench::space_run(args = (8usize), setup = setup_native_84c118753ce6608d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84c118753ce6608d)]
    #[bench::alternating(args = (10usize), setup = setup_native_84c118753ce6608d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84c118753ce6608d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84c118753ce6608d)]
    fn native_84c118753ce6608d(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84c118753ce6608d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84c118753ce6608d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84C118753CE6608D,
        GROUP_NAME,
        "count_rust_i_bago_84c118753ce6608d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84c118753ce6608d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84c118753ce6608d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84c118753ce6608d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84c118753ce6608d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84c118753ce6608d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84c118753ce6608d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84c118753ce6608d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84c118753ce6608d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84c118753ce6608d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84c118753ce6608d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84c118753ce6608d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84c118753ce6608d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84c118753ce6608d)]
    fn rust_84c118753ce6608d(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84c118753ce6608d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84c118753ce6608d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84C118753CE6608D,
        GROUP_NAME,
        "count_rust_i_bago_84c118753ce6608d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84c118753ce6608d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84c118753ce6608d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84c118753ce6608d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84c118753ce6608d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84c118753ce6608d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84c118753ce6608d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84c118753ce6608d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84c118753ce6608d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84c118753ce6608d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84c118753ce6608d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84c118753ce6608d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84c118753ce6608d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84c118753ce6608d)]
    fn reference_84c118753ce6608d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84c118753ce6608d"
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
                criterion::BenchmarkId::new(RUST_93D8E4570573FCBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93d8e4570573fcba(regime);
                    bencher.iter(|| rust_93d8e4570573fcba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93D8E4570573FCBA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93d8e4570573fcba(regime);
                    bencher.iter(|| reference_93d8e4570573fcba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4AC54D9AE21ADA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4ac54d9ae21ada4(regime);
                    bencher.iter(|| native_f4ac54d9ae21ada4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4AC54D9AE21ADA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4ac54d9ae21ada4(regime);
                    bencher.iter(|| rust_f4ac54d9ae21ada4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4AC54D9AE21ADA4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4ac54d9ae21ada4(regime);
                    bencher.iter(|| reference_f4ac54d9ae21ada4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBED514FE8248F49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbed514fe8248f49(regime);
                    bencher.iter(|| rust_bbed514fe8248f49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBED514FE8248F49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbed514fe8248f49(regime);
                    bencher.iter(|| reference_bbed514fe8248f49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F18151DB4D4A6FD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f18151db4d4a6fd7(regime);
                    bencher.iter(|| native_f18151db4d4a6fd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F18151DB4D4A6FD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f18151db4d4a6fd7(regime);
                    bencher.iter(|| rust_f18151db4d4a6fd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F18151DB4D4A6FD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f18151db4d4a6fd7(regime);
                    bencher.iter(|| reference_f18151db4d4a6fd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6D51266A8EA91E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6d51266a8ea91e0(regime);
                    bencher.iter(|| rust_b6d51266a8ea91e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6D51266A8EA91E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6d51266a8ea91e0(regime);
                    bencher.iter(|| reference_b6d51266a8ea91e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84C118753CE6608D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84c118753ce6608d(regime);
                    bencher.iter(|| native_84c118753ce6608d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84C118753CE6608D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84c118753ce6608d(regime);
                    bencher.iter(|| rust_84c118753ce6608d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84C118753CE6608D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84c118753ce6608d(regime);
                    bencher.iter(|| reference_84c118753ce6608d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_93D8E4570573FCBA , REFERENCE_93D8E4570573FCBA , NATIVE_F4AC54D9AE21ADA4 , RUST_F4AC54D9AE21ADA4 , REFERENCE_F4AC54D9AE21ADA4 , RUST_BBED514FE8248F49 , REFERENCE_BBED514FE8248F49 , NATIVE_F18151DB4D4A6FD7 , RUST_F18151DB4D4A6FD7 , REFERENCE_F18151DB4D4A6FD7 , RUST_B6D51266A8EA91E0 , REFERENCE_B6D51266A8EA91E0 , NATIVE_84C118753CE6608D , RUST_84C118753CE6608D , REFERENCE_84C118753CE6608D] , } , } ,);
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
