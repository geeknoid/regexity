//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_alternation_ascii_anchored_001";
regexity::regex!(
    Native0,
    "\\b(go (test|build|vet|run|mod|get|install|generate|work|clean)|brew (install|upgrade|uninstall|reinstall|tap)|golangci-lint|gofmt|pytest|python3? -m|uv (run|pip)|pip install|ruff|mypy|npm|npx|pnpm|yarn|bun |cargo |make\\b|cmake|ctest|ninja|meson|bazel|buck2|gh (pr|run|release|issue|workflow|api)|git [a-z-]+|docker|kubectl|helm|terraform|psql|mysql|latexmk|mvn|gradle|dotnet|swift (build|test)|bundle exec|rails|rake|rspec|phpunit|composer (install|update|require)|tox|nox|jest|vitest|playwright|cypress|deno|tsc|sbt|stack (build|test|run|exec)|cabal|ghc|dune|zig|nix|rustc|clang\\+\\+|clang|g\\+\\+|gcc|pdm run|poetry run|deja )",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\b(go (test|build|vet|run|mod|get|install|generate|work|clean)|brew (install|upgrade|uninstall|reinstall|tap)|golangci-lint|gofmt|pytest|python3? -m|uv (run|pip)|pip install|ruff|mypy|npm|npx|pnpm|yarn|bun |cargo |make\\b|cmake|ctest|ninja|meson|bazel|buck2|gh (pr|run|release|issue|workflow|api)|git [a-z-]+|docker|kubectl|helm|terraform|psql|mysql|latexmk|mvn|gradle|dotnet|swift (build|test)|bundle exec|rails|rake|rspec|phpunit|composer (install|update|require)|tox|nox|jest|vitest|playwright|cypress|deno|tsc|sbt|stack (build|test|run|exec)|cabal|ghc|dune|zig|nix|rustc|clang\\+\\+|clang|g\\+\\+|gcc|pdm run|poetry run|deja )",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\b[A-Z][A-Z0-9_]*(?:API[_-]?KEY|ACCESS[_-]?KEY|PRIVATE[_-]?KEY|SECRET|TOKEN|PASSWORD|PASSWD|PWD)[A-Z0-9_]*\\b",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\b[A-Z][A-Z0-9_]*(?:API[_-]?KEY|ACCESS[_-]?KEY|PRIVATE[_-]?KEY|SECRET|TOKEN|PASSWORD|PASSWD|PWD)[A-Z0-9_]*\\b",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\bfmt\\.(Fprint|Fprintln|Fprintf)\\b",
    dialect = Go
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\bfmt\\.(Fprint|Fprintln|Fprintf)\\b",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\bhttps://pkgs\\.tailscale\\.com/(stable|unstable|release-candidate)/",
    dialect = Go
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\bhttps://pkgs\\.tailscale\\.com/(stable|unstable|release-candidate)/",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\b(?:AKIA|ASIA)[0-9A-Z]{16}\\b", dialect = Go);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\b(?:AKIA|ASIA)[0-9A-Z]{16}\\b", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\b(?:new|New)PersistBatch\\(", dialect = Go);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\b(?:new|New)PersistBatch\\(", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\b(?:sk|rk)-(?:proj-)?[A-Za-z0-9_-]{16,}\\b",
    dialect = Go
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\b(?:sk|rk)-(?:proj-)?[A-Za-z0-9_-]{16,}\\b",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\b(?:testServer|testBaseURL|testSSHAddr)\\b",
    dialect = Go
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\b(?:testServer|testBaseURL|testSSHAddr)\\b",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\b(?:ERR|ERROR|ERRCODE)[_-][A-Z0-9_]{2,}\\b",
    dialect = Go
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\b(?:ERR|ERROR|ERRCODE)[_-][A-Z0-9_]{2,}\\b",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\b(?:wrk|ses|run)_[A-Za-z0-9_-]+\\b",
    dialect = Go
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\b(?:wrk|ses|run)_[A-Za-z0-9_-]+\\b",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[/+]json($|;)", dialect = Go);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[/+]json($|;)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[/+]json(;|$)", dialect = Go);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[/+]json(;|$)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    " ([A-Z0-9]+-form|Byte|Word|Doubleword|Halfword)($| \\[)",
    dialect = Go
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    " ([A-Z0-9]+-form|Byte|Word|Doubleword|Halfword)($| \\[)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "_(128N?|256N?|512)$", dialect = Go);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "_(128N?|256N?|512)$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?s)\\.(ain?\\.net|blomp\\.com|praetector\\.com|signmy\\.name|rackfactory\\.com)($|/)",
    dialect = Go
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?s)\\.(ain?\\.net|blomp\\.com|praetector\\.com|signmy\\.name|rackfactory\\.com)($|/)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(?:^| )line ([0-9]+)(?::|$)", dialect = Go);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(?:^| )line ([0-9]+)(?::|$)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^if | if ", dialect = Go);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^if | if ", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "_errors$|_read$|_read_req$|_write$|_write_req$",
    dialect = Go
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "_errors$|_read$|_read_req$|_write$|_write_req$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "_rx$|_rx_drop$|_rx_errors$|_rx_packets$|_tx$|_tx_drop$|_tx_errors$|_tx_packets$",
    dialect = Go
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "_rx$|_rx_drop$|_rx_errors$|_rx_packets$|_tx$|_tx_drop$|_tx_errors$|_tx_packets$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(?:^|, )", dialect = Go);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(?:^|, )", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(?m)(?:[ @(\"`]|^)", dialect = Go);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(?m)(?:[ @(\"`]|^)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(?m)(?:[ \t(\"`]|^)", dialect = Go);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(?m)(?:[ \t(\"`]|^)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[-._]{2,}|[-._]$", dialect = Go);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[-._]{2,}|[-._]$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
static ENTRIES: [support::Entry; 23usize] = [
    support::Entry {
        local: 0usize,
        index: 16558usize,
        id: "9d2b9d5fe029d5e2",
        pattern: "\\b(go (test|build|vet|run|mod|get|install|generate|work|clean)|brew (install|upgrade|uninstall|reinstall|tap)|golangci-lint|gofmt|pytest|python3? -m|uv (run|pip)|pip install|ruff|mypy|npm|npx|pnpm|yarn|bun |cargo |make\\b|cmake|ctest|ninja|meson|bazel|buck2|gh (pr|run|release|issue|workflow|api)|git [a-z-]+|docker|kubectl|helm|terraform|psql|mysql|latexmk|mvn|gradle|dotnet|swift (build|test)|bundle exec|rails|rake|rspec|phpunit|composer (install|update|require)|tox|nox|jest|vitest|playwright|cypress|deno|tsc|sbt|stack (build|test|run|exec)|cabal|ghc|dune|zig|nix|rustc|clang\\+\\+|clang|g\\+\\+|gcc|pdm run|poetry run|deja )",
        engine: "Go regexp (RE2)",
        url: "https://github.com/vshulcz/deja-vu/blob/78f6d639e6caf4d722a77806cd5cff13b535dc5b/internal/sources/claude_decode.go#L484",
        dialect: "go",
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
        index: 16389usize,
        id: "d78c5c30e10e2eeb",
        pattern: "\\b[A-Z][A-Z0-9_]*(?:API[_-]?KEY|ACCESS[_-]?KEY|PRIVATE[_-]?KEY|SECRET|TOKEN|PASSWORD|PASSWD|PWD)[A-Z0-9_]*\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/esengine/DeepSeek-Reasonix/blob/eac151f2c04bfe4b6dbec86401652c4a74b61731/desktop/crash_app.go#L36",
        dialect: "go",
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
        index: 16714usize,
        id: "58ee91d6741386a6",
        pattern: "\\bfmt\\.(Fprint|Fprintln|Fprintf)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/troglodytto/prizm/blob/af020cbbdced8d669d9fbede5c20f981676c018e/internal/cli/output_test.go#L23",
        dialect: "go",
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
        index: 7916usize,
        id: "118f52ec8d57d0ef",
        pattern: "\\bhttps://pkgs\\.tailscale\\.com/(stable|unstable|release-candidate)/",
        engine: "Go regexp (RE2)",
        url: "https://github.com/tailscale/tailscale/blob/af4b7b03633a5fe06e6fc274e27fc369007a0e66/clientupdate/clientupdate.go",
        dialect: "go",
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
        index: 16140usize,
        id: "ae6268fe2a91643a",
        pattern: "\\b(?:AKIA|ASIA)[0-9A-Z]{16}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/issacnitin/RealDiff/blob/64b7bc2946ce61536f6b7baf9d938c7baf632013/src/RealDiff.Go/internal/runtime/canonical/canonical.go#L39",
        dialect: "go",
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
        index: 15987usize,
        id: "bcfd59dce0108e43",
        pattern: "\\b(?:new|New)PersistBatch\\(",
        engine: "Go regexp (RE2)",
        url: "https://github.com/e6qu/bleephub/blob/ce6308b198fd0b38c7bbf728487b2946fc611ca6/internal/server/reliability_architecture_contract_test.go#L15",
        dialect: "go",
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
        index: 16388usize,
        id: "90516998153e509d",
        pattern: "\\b(?:sk|rk)-(?:proj-)?[A-Za-z0-9_-]{16,}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/esengine/DeepSeek-Reasonix/blob/eac151f2c04bfe4b6dbec86401652c4a74b61731/desktop/crash_app.go#L35",
        dialect: "go",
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
        index: 15988usize,
        id: "c8fe873d046e04c5",
        pattern: "\\b(?:testServer|testBaseURL|testSSHAddr)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/e6qu/bleephub/blob/ce6308b198fd0b38c7bbf728487b2946fc611ca6/internal/server/reliability_architecture_contract_test.go#L16",
        dialect: "go",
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
        index: 16693usize,
        id: "14596387b2624af9",
        pattern: "\\b(?:ERR|ERROR|ERRCODE)[_-][A-Z0-9_]{2,}\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/faridzy09/doc-analyzer/blob/fb0a7812101348915724e4da171cbeb438d0126b/prd-analyzer/internal/syncgap/contract.go#L72",
        dialect: "go",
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
        index: 16102usize,
        id: "41806fbb524a677d",
        pattern: "\\b(?:wrk|ses|run)_[A-Za-z0-9_-]+\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/kdlbs/kandev/blob/4d8763e4de852701f22345c7ac115ffdfac30664/apps/backend/internal/agent/runtime/routingerr/sanitize.go#L23",
        dialect: "go",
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
        index: 5465usize,
        id: "6c39f183c31fc573",
        pattern: "[/+]json($|;)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/search/searcher.go",
        dialect: "go",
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
        index: 5466usize,
        id: "06ccbe830215d39b",
        pattern: "[/+]json(;|$)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/api/api.go",
        dialect: "go",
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
        index: 16151usize,
        id: "56d09446773d5924",
        pattern: " ([A-Z0-9]+-form|Byte|Word|Doubleword|Halfword)($| \\[)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/Pavanmm1762/Task-management/blob/ccaa032d5c40f7afda8e6726237f2a6c0a16bc93/pkg/mod/golang.org/x/arch@v0.3.0/ppc64/ppc64spec/spec.go#L153",
        dialect: "go",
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
        index: 15709usize,
        id: "a94a81a7052e9aa3",
        pattern: "_(128N?|256N?|512)$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/simd/archsimd/_gen/simdgen/xed.go#L849",
        dialect: "go",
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
        index: 1723usize,
        id: "5d492d771adf8b84",
        pattern: "(?s)\\.(ain?\\.net|blomp\\.com|praetector\\.com|signmy\\.name|rackfactory\\.com)($|/)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/rclone/rclone/blob/8869a848f2290681a44f681ce57e3754876a4a8f/backend/swift/swift.go",
        dialect: "go",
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
        index: 16677usize,
        id: "2ea5cfe464b58e21",
        pattern: "(?:^| )line ([0-9]+)(?::|$)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/chaoscondensate/cli/blob/5898c29fafae9e65863df12439562fc28cc94aee/internal/document/yaml.go#L17",
        dialect: "go",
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
        index: 12671usize,
        id: "ef2d7e7e46dce06f",
        pattern: "^if | if ",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-delve/delve/blob/3b77598674c20a03bdfa41a5d0e3f42943d532ac/pkg/terminal/command.go",
        dialect: "go",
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
        index: 13023usize,
        id: "d1f1210c0cc965e9",
        pattern: "_errors$|_read$|_read_req$|_write$|_write_req$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/openstack/openstack.go",
        dialect: "go",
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
        index: 13026usize,
        id: "70bf9ed335f6319b",
        pattern: "_rx$|_rx_drop$|_rx_errors$|_rx_packets$|_tx$|_tx_drop$|_tx_errors$|_tx_packets$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/inputs/openstack/openstack.go",
        dialect: "go",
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
        index: 16383usize,
        id: "683cb6a9614e59bb",
        pattern: "(?:^|, )",
        engine: "Go regexp (RE2)",
        url: "https://github.com/OneB1ank/ConcordRoute/blob/5831ac4a64687ff16d4717dbd332c142ccc36219/backend/internal/repository/server_timing_sql_test.go#L140",
        dialect: "go",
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
        index: 15689usize,
        id: "b7f90570c6866fd2",
        pattern: "(?m)(?:[ @(\"`]|^)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/cmd/go/internal/modget/query.go#L304",
        dialect: "go",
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
        index: 15688usize,
        id: "c7e6d604d2e06687",
        pattern: "(?m)(?:[ \t(\"`]|^)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/golang/go/blob/603439a1c6f2d37c7f02e246342847056ed04c21/src/cmd/go/internal/modget/query.go#L297",
        dialect: "go",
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
        index: 5428usize,
        id: "5bc9eff5165f2edb",
        pattern: "[-._]{2,}|[-._]$",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/validation/helpers.go",
        dialect: "go",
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
];
mod measurements {
    use super::*;
    fn setup_rust_9d2b9d5fe029d5e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D2B9D5FE029D5E2,
        GROUP_NAME,
        "count_rust_b_go_test_build_9d2b9d5fe029d5e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d2b9d5fe029d5e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d2b9d5fe029d5e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d2b9d5fe029d5e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d2b9d5fe029d5e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d2b9d5fe029d5e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d2b9d5fe029d5e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d2b9d5fe029d5e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d2b9d5fe029d5e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d2b9d5fe029d5e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d2b9d5fe029d5e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d2b9d5fe029d5e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d2b9d5fe029d5e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d2b9d5fe029d5e2)]
    fn rust_9d2b9d5fe029d5e2(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d2b9d5fe029d5e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d2b9d5fe029d5e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D2B9D5FE029D5E2,
        GROUP_NAME,
        "count_rust_b_go_test_build_9d2b9d5fe029d5e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d2b9d5fe029d5e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d2b9d5fe029d5e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d2b9d5fe029d5e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d2b9d5fe029d5e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d2b9d5fe029d5e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d2b9d5fe029d5e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d2b9d5fe029d5e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d2b9d5fe029d5e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d2b9d5fe029d5e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d2b9d5fe029d5e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d2b9d5fe029d5e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d2b9d5fe029d5e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d2b9d5fe029d5e2)]
    fn reference_9d2b9d5fe029d5e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d2b9d5fe029d5e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d78c5c30e10e2eeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D78C5C30E10E2EEB,
        GROUP_NAME,
        "count_rust_b_a_z_a_d78c5c30e10e2eeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d78c5c30e10e2eeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d78c5c30e10e2eeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d78c5c30e10e2eeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d78c5c30e10e2eeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d78c5c30e10e2eeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d78c5c30e10e2eeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d78c5c30e10e2eeb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d78c5c30e10e2eeb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d78c5c30e10e2eeb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d78c5c30e10e2eeb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d78c5c30e10e2eeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d78c5c30e10e2eeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d78c5c30e10e2eeb)]
    fn rust_d78c5c30e10e2eeb(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d78c5c30e10e2eeb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d78c5c30e10e2eeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D78C5C30E10E2EEB,
        GROUP_NAME,
        "count_rust_b_a_z_a_d78c5c30e10e2eeb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d78c5c30e10e2eeb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d78c5c30e10e2eeb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d78c5c30e10e2eeb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d78c5c30e10e2eeb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d78c5c30e10e2eeb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d78c5c30e10e2eeb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d78c5c30e10e2eeb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d78c5c30e10e2eeb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d78c5c30e10e2eeb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d78c5c30e10e2eeb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d78c5c30e10e2eeb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d78c5c30e10e2eeb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d78c5c30e10e2eeb)]
    fn reference_d78c5c30e10e2eeb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d78c5c30e10e2eeb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58ee91d6741386a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58EE91D6741386A6,
        GROUP_NAME,
        "count_rust_bfmt_fprint_fprintln_fprintf_58ee91d6741386a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58ee91d6741386a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58ee91d6741386a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58ee91d6741386a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58ee91d6741386a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58ee91d6741386a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58ee91d6741386a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58ee91d6741386a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58ee91d6741386a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58ee91d6741386a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58ee91d6741386a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58ee91d6741386a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58ee91d6741386a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58ee91d6741386a6)]
    fn rust_58ee91d6741386a6(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58ee91d6741386a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58ee91d6741386a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58EE91D6741386A6,
        GROUP_NAME,
        "count_rust_bfmt_fprint_fprintln_fprintf_58ee91d6741386a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58ee91d6741386a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58ee91d6741386a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58ee91d6741386a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58ee91d6741386a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58ee91d6741386a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58ee91d6741386a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58ee91d6741386a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58ee91d6741386a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58ee91d6741386a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58ee91d6741386a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58ee91d6741386a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58ee91d6741386a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58ee91d6741386a6)]
    fn reference_58ee91d6741386a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58ee91d6741386a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_118f52ec8d57d0ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_118F52EC8D57D0EF,
        GROUP_NAME,
        "count_rust_bhttps_pkgs_tailscale_com_118f52ec8d57d0ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_118f52ec8d57d0ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_118f52ec8d57d0ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_118f52ec8d57d0ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_118f52ec8d57d0ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_118f52ec8d57d0ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_118f52ec8d57d0ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_118f52ec8d57d0ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_118f52ec8d57d0ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_118f52ec8d57d0ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_118f52ec8d57d0ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_118f52ec8d57d0ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_118f52ec8d57d0ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_118f52ec8d57d0ef)]
    fn rust_118f52ec8d57d0ef(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_118f52ec8d57d0ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_118f52ec8d57d0ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_118F52EC8D57D0EF,
        GROUP_NAME,
        "count_rust_bhttps_pkgs_tailscale_com_118f52ec8d57d0ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_118f52ec8d57d0ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_118f52ec8d57d0ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_118f52ec8d57d0ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_118f52ec8d57d0ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_118f52ec8d57d0ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_118f52ec8d57d0ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_118f52ec8d57d0ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_118f52ec8d57d0ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_118f52ec8d57d0ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_118f52ec8d57d0ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_118f52ec8d57d0ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_118f52ec8d57d0ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_118f52ec8d57d0ef)]
    fn reference_118f52ec8d57d0ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_118f52ec8d57d0ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae6268fe2a91643a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE6268FE2A91643A,
        GROUP_NAME,
        "count_rust_b_akia_asia_0_ae6268fe2a91643a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae6268fe2a91643a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae6268fe2a91643a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae6268fe2a91643a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae6268fe2a91643a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae6268fe2a91643a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae6268fe2a91643a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae6268fe2a91643a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae6268fe2a91643a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae6268fe2a91643a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae6268fe2a91643a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae6268fe2a91643a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae6268fe2a91643a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae6268fe2a91643a)]
    fn rust_ae6268fe2a91643a(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae6268fe2a91643a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae6268fe2a91643a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE6268FE2A91643A,
        GROUP_NAME,
        "count_rust_b_akia_asia_0_ae6268fe2a91643a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae6268fe2a91643a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae6268fe2a91643a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae6268fe2a91643a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae6268fe2a91643a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae6268fe2a91643a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae6268fe2a91643a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae6268fe2a91643a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae6268fe2a91643a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae6268fe2a91643a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae6268fe2a91643a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae6268fe2a91643a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae6268fe2a91643a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae6268fe2a91643a)]
    fn reference_ae6268fe2a91643a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae6268fe2a91643a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcfd59dce0108e43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BCFD59DCE0108E43,
        GROUP_NAME,
        "count_rust_b_new_new_persistbatch_bcfd59dce0108e43"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bcfd59dce0108e43)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcfd59dce0108e43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcfd59dce0108e43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcfd59dce0108e43)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcfd59dce0108e43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcfd59dce0108e43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcfd59dce0108e43)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcfd59dce0108e43)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcfd59dce0108e43)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcfd59dce0108e43)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcfd59dce0108e43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcfd59dce0108e43)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcfd59dce0108e43)]
    fn rust_bcfd59dce0108e43(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcfd59dce0108e43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcfd59dce0108e43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCFD59DCE0108E43,
        GROUP_NAME,
        "count_rust_b_new_new_persistbatch_bcfd59dce0108e43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcfd59dce0108e43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcfd59dce0108e43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcfd59dce0108e43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcfd59dce0108e43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcfd59dce0108e43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcfd59dce0108e43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcfd59dce0108e43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcfd59dce0108e43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcfd59dce0108e43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcfd59dce0108e43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcfd59dce0108e43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcfd59dce0108e43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcfd59dce0108e43)]
    fn reference_bcfd59dce0108e43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcfd59dce0108e43"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90516998153e509d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_90516998153E509D,
        GROUP_NAME,
        "count_rust_b_sk_rk_proj_90516998153e509d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_90516998153e509d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90516998153e509d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90516998153e509d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90516998153e509d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90516998153e509d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90516998153e509d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90516998153e509d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90516998153e509d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90516998153e509d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90516998153e509d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90516998153e509d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90516998153e509d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90516998153e509d)]
    fn rust_90516998153e509d(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90516998153e509d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90516998153e509d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90516998153E509D,
        GROUP_NAME,
        "count_rust_b_sk_rk_proj_90516998153e509d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90516998153e509d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90516998153e509d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90516998153e509d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90516998153e509d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90516998153e509d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90516998153e509d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90516998153e509d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90516998153e509d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90516998153e509d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90516998153e509d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90516998153e509d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90516998153e509d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90516998153e509d)]
    fn reference_90516998153e509d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90516998153e509d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8fe873d046e04c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8FE873D046E04C5,
        GROUP_NAME,
        "count_rust_b_testserver_testbaseurl_tes_c8fe873d046e04c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8fe873d046e04c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8fe873d046e04c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8fe873d046e04c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8fe873d046e04c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8fe873d046e04c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8fe873d046e04c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8fe873d046e04c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8fe873d046e04c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8fe873d046e04c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8fe873d046e04c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8fe873d046e04c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8fe873d046e04c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8fe873d046e04c5)]
    fn rust_c8fe873d046e04c5(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8fe873d046e04c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8fe873d046e04c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8FE873D046E04C5,
        GROUP_NAME,
        "count_rust_b_testserver_testbaseurl_tes_c8fe873d046e04c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8fe873d046e04c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8fe873d046e04c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8fe873d046e04c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8fe873d046e04c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8fe873d046e04c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8fe873d046e04c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8fe873d046e04c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8fe873d046e04c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8fe873d046e04c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8fe873d046e04c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8fe873d046e04c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8fe873d046e04c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8fe873d046e04c5)]
    fn reference_c8fe873d046e04c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8fe873d046e04c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14596387b2624af9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14596387B2624AF9,
        GROUP_NAME,
        "count_rust_b_err_error_errcode_14596387b2624af9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14596387b2624af9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14596387b2624af9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14596387b2624af9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14596387b2624af9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14596387b2624af9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14596387b2624af9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14596387b2624af9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14596387b2624af9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14596387b2624af9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14596387b2624af9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14596387b2624af9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14596387b2624af9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14596387b2624af9)]
    fn rust_14596387b2624af9(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14596387b2624af9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14596387b2624af9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14596387B2624AF9,
        GROUP_NAME,
        "count_rust_b_err_error_errcode_14596387b2624af9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14596387b2624af9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14596387b2624af9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14596387b2624af9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14596387b2624af9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14596387b2624af9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14596387b2624af9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14596387b2624af9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14596387b2624af9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14596387b2624af9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14596387b2624af9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14596387b2624af9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14596387b2624af9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14596387b2624af9)]
    fn reference_14596387b2624af9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14596387b2624af9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41806fbb524a677d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41806FBB524A677D,
        GROUP_NAME,
        "count_rust_b_wrk_ses_run_41806fbb524a677d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41806fbb524a677d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41806fbb524a677d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41806fbb524a677d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41806fbb524a677d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41806fbb524a677d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41806fbb524a677d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41806fbb524a677d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41806fbb524a677d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41806fbb524a677d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41806fbb524a677d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41806fbb524a677d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41806fbb524a677d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41806fbb524a677d)]
    fn rust_41806fbb524a677d(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41806fbb524a677d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41806fbb524a677d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41806FBB524A677D,
        GROUP_NAME,
        "count_rust_b_wrk_ses_run_41806fbb524a677d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41806fbb524a677d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41806fbb524a677d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41806fbb524a677d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41806fbb524a677d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41806fbb524a677d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41806fbb524a677d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41806fbb524a677d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41806fbb524a677d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41806fbb524a677d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41806fbb524a677d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41806fbb524a677d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41806fbb524a677d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41806fbb524a677d)]
    fn reference_41806fbb524a677d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41806fbb524a677d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c39f183c31fc573(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6C39F183C31FC573, GROUP_NAME, "count_rust_json_6c39f183c31fc573")]
    #[bench::empty(args = (0usize), setup = setup_rust_6c39f183c31fc573)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c39f183c31fc573)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c39f183c31fc573)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c39f183c31fc573)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c39f183c31fc573)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c39f183c31fc573)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c39f183c31fc573)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c39f183c31fc573)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c39f183c31fc573)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c39f183c31fc573)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c39f183c31fc573)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c39f183c31fc573)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c39f183c31fc573)]
    fn rust_6c39f183c31fc573(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c39f183c31fc573"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c39f183c31fc573(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C39F183C31FC573,
        GROUP_NAME,
        "count_rust_json_6c39f183c31fc573"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c39f183c31fc573)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c39f183c31fc573)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c39f183c31fc573)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c39f183c31fc573)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c39f183c31fc573)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c39f183c31fc573)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c39f183c31fc573)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c39f183c31fc573)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c39f183c31fc573)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c39f183c31fc573)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c39f183c31fc573)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c39f183c31fc573)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c39f183c31fc573)]
    fn reference_6c39f183c31fc573(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c39f183c31fc573"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06ccbe830215d39b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_06CCBE830215D39B, GROUP_NAME, "count_rust_json_06ccbe830215d39b")]
    #[bench::empty(args = (0usize), setup = setup_rust_06ccbe830215d39b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06ccbe830215d39b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06ccbe830215d39b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06ccbe830215d39b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06ccbe830215d39b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06ccbe830215d39b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06ccbe830215d39b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06ccbe830215d39b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06ccbe830215d39b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06ccbe830215d39b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06ccbe830215d39b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06ccbe830215d39b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06ccbe830215d39b)]
    fn rust_06ccbe830215d39b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06ccbe830215d39b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06ccbe830215d39b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06CCBE830215D39B,
        GROUP_NAME,
        "count_rust_json_06ccbe830215d39b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06ccbe830215d39b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06ccbe830215d39b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06ccbe830215d39b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06ccbe830215d39b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06ccbe830215d39b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06ccbe830215d39b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06ccbe830215d39b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06ccbe830215d39b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06ccbe830215d39b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06ccbe830215d39b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06ccbe830215d39b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06ccbe830215d39b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06ccbe830215d39b)]
    fn reference_06ccbe830215d39b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06ccbe830215d39b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56d09446773d5924(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56D09446773D5924,
        GROUP_NAME,
        "count_rust_a_z0_9_form_56d09446773d5924"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56d09446773d5924)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56d09446773d5924)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56d09446773d5924)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56d09446773d5924)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56d09446773d5924)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56d09446773d5924)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56d09446773d5924)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56d09446773d5924)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56d09446773d5924)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56d09446773d5924)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56d09446773d5924)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56d09446773d5924)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56d09446773d5924)]
    fn rust_56d09446773d5924(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56d09446773d5924"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56d09446773d5924(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56D09446773D5924,
        GROUP_NAME,
        "count_rust_a_z0_9_form_56d09446773d5924"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56d09446773d5924)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56d09446773d5924)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56d09446773d5924)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56d09446773d5924)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56d09446773d5924)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56d09446773d5924)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56d09446773d5924)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56d09446773d5924)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56d09446773d5924)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56d09446773d5924)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56d09446773d5924)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56d09446773d5924)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56d09446773d5924)]
    fn reference_56d09446773d5924(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56d09446773d5924"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a94a81a7052e9aa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A94A81A7052E9AA3,
        GROUP_NAME,
        "count_rust_128n_256n_512_a94a81a7052e9aa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a94a81a7052e9aa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a94a81a7052e9aa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a94a81a7052e9aa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a94a81a7052e9aa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a94a81a7052e9aa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a94a81a7052e9aa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a94a81a7052e9aa3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a94a81a7052e9aa3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a94a81a7052e9aa3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a94a81a7052e9aa3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a94a81a7052e9aa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a94a81a7052e9aa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a94a81a7052e9aa3)]
    fn rust_a94a81a7052e9aa3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a94a81a7052e9aa3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a94a81a7052e9aa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A94A81A7052E9AA3,
        GROUP_NAME,
        "count_rust_128n_256n_512_a94a81a7052e9aa3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a94a81a7052e9aa3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a94a81a7052e9aa3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a94a81a7052e9aa3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a94a81a7052e9aa3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a94a81a7052e9aa3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a94a81a7052e9aa3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a94a81a7052e9aa3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a94a81a7052e9aa3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a94a81a7052e9aa3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a94a81a7052e9aa3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a94a81a7052e9aa3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a94a81a7052e9aa3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a94a81a7052e9aa3)]
    fn reference_a94a81a7052e9aa3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a94a81a7052e9aa3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5d492d771adf8b84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5D492D771ADF8B84,
        GROUP_NAME,
        "count_rust_s_ain_net_blomp_5d492d771adf8b84"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5d492d771adf8b84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5d492d771adf8b84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5d492d771adf8b84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5d492d771adf8b84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5d492d771adf8b84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5d492d771adf8b84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5d492d771adf8b84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5d492d771adf8b84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5d492d771adf8b84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5d492d771adf8b84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5d492d771adf8b84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5d492d771adf8b84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5d492d771adf8b84)]
    fn rust_5d492d771adf8b84(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5d492d771adf8b84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5d492d771adf8b84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5D492D771ADF8B84,
        GROUP_NAME,
        "count_rust_s_ain_net_blomp_5d492d771adf8b84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5d492d771adf8b84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5d492d771adf8b84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5d492d771adf8b84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5d492d771adf8b84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5d492d771adf8b84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5d492d771adf8b84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5d492d771adf8b84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5d492d771adf8b84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5d492d771adf8b84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5d492d771adf8b84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5d492d771adf8b84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5d492d771adf8b84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5d492d771adf8b84)]
    fn reference_5d492d771adf8b84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5d492d771adf8b84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ea5cfe464b58e21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2EA5CFE464B58E21,
        GROUP_NAME,
        "count_rust_line_0_9_2ea5cfe464b58e21"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2ea5cfe464b58e21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ea5cfe464b58e21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ea5cfe464b58e21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ea5cfe464b58e21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ea5cfe464b58e21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ea5cfe464b58e21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ea5cfe464b58e21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ea5cfe464b58e21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ea5cfe464b58e21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ea5cfe464b58e21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ea5cfe464b58e21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ea5cfe464b58e21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ea5cfe464b58e21)]
    fn rust_2ea5cfe464b58e21(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ea5cfe464b58e21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ea5cfe464b58e21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2EA5CFE464B58E21,
        GROUP_NAME,
        "count_rust_line_0_9_2ea5cfe464b58e21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ea5cfe464b58e21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ea5cfe464b58e21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ea5cfe464b58e21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ea5cfe464b58e21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ea5cfe464b58e21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ea5cfe464b58e21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ea5cfe464b58e21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ea5cfe464b58e21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ea5cfe464b58e21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ea5cfe464b58e21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ea5cfe464b58e21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ea5cfe464b58e21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ea5cfe464b58e21)]
    fn reference_2ea5cfe464b58e21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ea5cfe464b58e21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef2d7e7e46dce06f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EF2D7E7E46DCE06F, GROUP_NAME, "count_rust_if_if_ef2d7e7e46dce06f")]
    #[bench::empty(args = (0usize), setup = setup_rust_ef2d7e7e46dce06f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef2d7e7e46dce06f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef2d7e7e46dce06f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef2d7e7e46dce06f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef2d7e7e46dce06f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef2d7e7e46dce06f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef2d7e7e46dce06f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef2d7e7e46dce06f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef2d7e7e46dce06f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef2d7e7e46dce06f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef2d7e7e46dce06f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef2d7e7e46dce06f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef2d7e7e46dce06f)]
    fn rust_ef2d7e7e46dce06f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef2d7e7e46dce06f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef2d7e7e46dce06f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF2D7E7E46DCE06F,
        GROUP_NAME,
        "count_rust_if_if_ef2d7e7e46dce06f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef2d7e7e46dce06f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef2d7e7e46dce06f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef2d7e7e46dce06f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef2d7e7e46dce06f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef2d7e7e46dce06f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef2d7e7e46dce06f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef2d7e7e46dce06f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef2d7e7e46dce06f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef2d7e7e46dce06f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef2d7e7e46dce06f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef2d7e7e46dce06f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef2d7e7e46dce06f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef2d7e7e46dce06f)]
    fn reference_ef2d7e7e46dce06f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef2d7e7e46dce06f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1f1210c0cc965e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1F1210C0CC965E9,
        GROUP_NAME,
        "count_rust_errors_read_read_req_d1f1210c0cc965e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1f1210c0cc965e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1f1210c0cc965e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1f1210c0cc965e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1f1210c0cc965e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1f1210c0cc965e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1f1210c0cc965e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1f1210c0cc965e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1f1210c0cc965e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1f1210c0cc965e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1f1210c0cc965e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1f1210c0cc965e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1f1210c0cc965e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1f1210c0cc965e9)]
    fn rust_d1f1210c0cc965e9(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1f1210c0cc965e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1f1210c0cc965e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1F1210C0CC965E9,
        GROUP_NAME,
        "count_rust_errors_read_read_req_d1f1210c0cc965e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1f1210c0cc965e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1f1210c0cc965e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1f1210c0cc965e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1f1210c0cc965e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1f1210c0cc965e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1f1210c0cc965e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1f1210c0cc965e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1f1210c0cc965e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1f1210c0cc965e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1f1210c0cc965e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1f1210c0cc965e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1f1210c0cc965e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1f1210c0cc965e9)]
    fn reference_d1f1210c0cc965e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1f1210c0cc965e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70bf9ed335f6319b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70BF9ED335F6319B,
        GROUP_NAME,
        "count_rust_rx_rx_drop_rx_70bf9ed335f6319b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70bf9ed335f6319b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70bf9ed335f6319b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70bf9ed335f6319b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70bf9ed335f6319b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70bf9ed335f6319b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70bf9ed335f6319b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70bf9ed335f6319b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70bf9ed335f6319b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70bf9ed335f6319b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70bf9ed335f6319b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70bf9ed335f6319b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70bf9ed335f6319b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70bf9ed335f6319b)]
    fn rust_70bf9ed335f6319b(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70bf9ed335f6319b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70bf9ed335f6319b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70BF9ED335F6319B,
        GROUP_NAME,
        "count_rust_rx_rx_drop_rx_70bf9ed335f6319b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70bf9ed335f6319b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70bf9ed335f6319b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70bf9ed335f6319b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70bf9ed335f6319b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70bf9ed335f6319b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70bf9ed335f6319b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70bf9ed335f6319b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70bf9ed335f6319b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70bf9ed335f6319b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70bf9ed335f6319b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70bf9ed335f6319b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70bf9ed335f6319b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70bf9ed335f6319b)]
    fn reference_70bf9ed335f6319b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70bf9ed335f6319b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_683cb6a9614e59bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_683CB6A9614E59BB,
        GROUP_NAME,
        "count_rust_pattern_683cb6a9614e59bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_683cb6a9614e59bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_683cb6a9614e59bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_683cb6a9614e59bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_683cb6a9614e59bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_683cb6a9614e59bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_683cb6a9614e59bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_683cb6a9614e59bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_683cb6a9614e59bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_683cb6a9614e59bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_683cb6a9614e59bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_683cb6a9614e59bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_683cb6a9614e59bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_683cb6a9614e59bb)]
    fn rust_683cb6a9614e59bb(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_683cb6a9614e59bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_683cb6a9614e59bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_683CB6A9614E59BB,
        GROUP_NAME,
        "count_rust_pattern_683cb6a9614e59bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_683cb6a9614e59bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_683cb6a9614e59bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_683cb6a9614e59bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_683cb6a9614e59bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_683cb6a9614e59bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_683cb6a9614e59bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_683cb6a9614e59bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_683cb6a9614e59bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_683cb6a9614e59bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_683cb6a9614e59bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_683cb6a9614e59bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_683cb6a9614e59bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_683cb6a9614e59bb)]
    fn reference_683cb6a9614e59bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_683cb6a9614e59bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7f90570c6866fd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B7F90570C6866FD2, GROUP_NAME, "count_rust_m_b7f90570c6866fd2")]
    #[bench::empty(args = (0usize), setup = setup_rust_b7f90570c6866fd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7f90570c6866fd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7f90570c6866fd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7f90570c6866fd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7f90570c6866fd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7f90570c6866fd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7f90570c6866fd2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7f90570c6866fd2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7f90570c6866fd2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7f90570c6866fd2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7f90570c6866fd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7f90570c6866fd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7f90570c6866fd2)]
    fn rust_b7f90570c6866fd2(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7f90570c6866fd2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7f90570c6866fd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7F90570C6866FD2,
        GROUP_NAME,
        "count_rust_m_b7f90570c6866fd2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7f90570c6866fd2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7f90570c6866fd2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7f90570c6866fd2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7f90570c6866fd2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7f90570c6866fd2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7f90570c6866fd2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7f90570c6866fd2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7f90570c6866fd2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7f90570c6866fd2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7f90570c6866fd2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7f90570c6866fd2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7f90570c6866fd2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7f90570c6866fd2)]
    fn reference_b7f90570c6866fd2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7f90570c6866fd2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7e6d604d2e06687(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C7E6D604D2E06687, GROUP_NAME, "count_rust_m_c7e6d604d2e06687")]
    #[bench::empty(args = (0usize), setup = setup_rust_c7e6d604d2e06687)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7e6d604d2e06687)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7e6d604d2e06687)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7e6d604d2e06687)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7e6d604d2e06687)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7e6d604d2e06687)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7e6d604d2e06687)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7e6d604d2e06687)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7e6d604d2e06687)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7e6d604d2e06687)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7e6d604d2e06687)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7e6d604d2e06687)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7e6d604d2e06687)]
    fn rust_c7e6d604d2e06687(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7e6d604d2e06687"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7e6d604d2e06687(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7E6D604D2E06687,
        GROUP_NAME,
        "count_rust_m_c7e6d604d2e06687"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7e6d604d2e06687)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7e6d604d2e06687)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7e6d604d2e06687)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7e6d604d2e06687)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7e6d604d2e06687)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7e6d604d2e06687)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7e6d604d2e06687)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7e6d604d2e06687)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7e6d604d2e06687)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7e6d604d2e06687)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7e6d604d2e06687)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7e6d604d2e06687)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7e6d604d2e06687)]
    fn reference_c7e6d604d2e06687(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7e6d604d2e06687"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5bc9eff5165f2edb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5BC9EFF5165F2EDB, GROUP_NAME, "count_rust_2_5bc9eff5165f2edb")]
    #[bench::empty(args = (0usize), setup = setup_rust_5bc9eff5165f2edb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bc9eff5165f2edb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bc9eff5165f2edb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bc9eff5165f2edb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bc9eff5165f2edb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bc9eff5165f2edb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bc9eff5165f2edb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bc9eff5165f2edb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bc9eff5165f2edb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bc9eff5165f2edb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bc9eff5165f2edb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bc9eff5165f2edb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bc9eff5165f2edb)]
    fn rust_5bc9eff5165f2edb(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bc9eff5165f2edb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bc9eff5165f2edb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BC9EFF5165F2EDB,
        GROUP_NAME,
        "count_rust_2_5bc9eff5165f2edb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bc9eff5165f2edb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bc9eff5165f2edb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bc9eff5165f2edb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bc9eff5165f2edb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bc9eff5165f2edb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bc9eff5165f2edb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bc9eff5165f2edb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bc9eff5165f2edb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bc9eff5165f2edb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bc9eff5165f2edb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bc9eff5165f2edb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bc9eff5165f2edb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bc9eff5165f2edb)]
    fn reference_5bc9eff5165f2edb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bc9eff5165f2edb"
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
                criterion::BenchmarkId::new(RUST_9D2B9D5FE029D5E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d2b9d5fe029d5e2(regime);
                    bencher.iter(|| rust_9d2b9d5fe029d5e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D2B9D5FE029D5E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d2b9d5fe029d5e2(regime);
                    bencher.iter(|| reference_9d2b9d5fe029d5e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D78C5C30E10E2EEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d78c5c30e10e2eeb(regime);
                    bencher.iter(|| rust_d78c5c30e10e2eeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D78C5C30E10E2EEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d78c5c30e10e2eeb(regime);
                    bencher.iter(|| reference_d78c5c30e10e2eeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58EE91D6741386A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58ee91d6741386a6(regime);
                    bencher.iter(|| rust_58ee91d6741386a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58EE91D6741386A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58ee91d6741386a6(regime);
                    bencher.iter(|| reference_58ee91d6741386a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_118F52EC8D57D0EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_118f52ec8d57d0ef(regime);
                    bencher.iter(|| rust_118f52ec8d57d0ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_118F52EC8D57D0EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_118f52ec8d57d0ef(regime);
                    bencher.iter(|| reference_118f52ec8d57d0ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE6268FE2A91643A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae6268fe2a91643a(regime);
                    bencher.iter(|| rust_ae6268fe2a91643a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE6268FE2A91643A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae6268fe2a91643a(regime);
                    bencher.iter(|| reference_ae6268fe2a91643a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCFD59DCE0108E43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcfd59dce0108e43(regime);
                    bencher.iter(|| rust_bcfd59dce0108e43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCFD59DCE0108E43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcfd59dce0108e43(regime);
                    bencher.iter(|| reference_bcfd59dce0108e43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90516998153E509D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90516998153e509d(regime);
                    bencher.iter(|| rust_90516998153e509d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90516998153E509D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90516998153e509d(regime);
                    bencher.iter(|| reference_90516998153e509d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8FE873D046E04C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8fe873d046e04c5(regime);
                    bencher.iter(|| rust_c8fe873d046e04c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8FE873D046E04C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8fe873d046e04c5(regime);
                    bencher.iter(|| reference_c8fe873d046e04c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14596387B2624AF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14596387b2624af9(regime);
                    bencher.iter(|| rust_14596387b2624af9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14596387B2624AF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14596387b2624af9(regime);
                    bencher.iter(|| reference_14596387b2624af9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41806FBB524A677D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41806fbb524a677d(regime);
                    bencher.iter(|| rust_41806fbb524a677d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41806FBB524A677D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41806fbb524a677d(regime);
                    bencher.iter(|| reference_41806fbb524a677d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C39F183C31FC573.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c39f183c31fc573(regime);
                    bencher.iter(|| rust_6c39f183c31fc573(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C39F183C31FC573.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c39f183c31fc573(regime);
                    bencher.iter(|| reference_6c39f183c31fc573(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06CCBE830215D39B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06ccbe830215d39b(regime);
                    bencher.iter(|| rust_06ccbe830215d39b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06CCBE830215D39B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06ccbe830215d39b(regime);
                    bencher.iter(|| reference_06ccbe830215d39b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56D09446773D5924.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56d09446773d5924(regime);
                    bencher.iter(|| rust_56d09446773d5924(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56D09446773D5924.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56d09446773d5924(regime);
                    bencher.iter(|| reference_56d09446773d5924(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A94A81A7052E9AA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a94a81a7052e9aa3(regime);
                    bencher.iter(|| rust_a94a81a7052e9aa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A94A81A7052E9AA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a94a81a7052e9aa3(regime);
                    bencher.iter(|| reference_a94a81a7052e9aa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5D492D771ADF8B84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5d492d771adf8b84(regime);
                    bencher.iter(|| rust_5d492d771adf8b84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5D492D771ADF8B84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5d492d771adf8b84(regime);
                    bencher.iter(|| reference_5d492d771adf8b84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2EA5CFE464B58E21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ea5cfe464b58e21(regime);
                    bencher.iter(|| rust_2ea5cfe464b58e21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2EA5CFE464B58E21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ea5cfe464b58e21(regime);
                    bencher.iter(|| reference_2ea5cfe464b58e21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF2D7E7E46DCE06F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef2d7e7e46dce06f(regime);
                    bencher.iter(|| rust_ef2d7e7e46dce06f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF2D7E7E46DCE06F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef2d7e7e46dce06f(regime);
                    bencher.iter(|| reference_ef2d7e7e46dce06f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1F1210C0CC965E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1f1210c0cc965e9(regime);
                    bencher.iter(|| rust_d1f1210c0cc965e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1F1210C0CC965E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1f1210c0cc965e9(regime);
                    bencher.iter(|| reference_d1f1210c0cc965e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70BF9ED335F6319B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70bf9ed335f6319b(regime);
                    bencher.iter(|| rust_70bf9ed335f6319b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70BF9ED335F6319B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70bf9ed335f6319b(regime);
                    bencher.iter(|| reference_70bf9ed335f6319b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_683CB6A9614E59BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_683cb6a9614e59bb(regime);
                    bencher.iter(|| rust_683cb6a9614e59bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_683CB6A9614E59BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_683cb6a9614e59bb(regime);
                    bencher.iter(|| reference_683cb6a9614e59bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7F90570C6866FD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7f90570c6866fd2(regime);
                    bencher.iter(|| rust_b7f90570c6866fd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7F90570C6866FD2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7f90570c6866fd2(regime);
                    bencher.iter(|| reference_b7f90570c6866fd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7E6D604D2E06687.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7e6d604d2e06687(regime);
                    bencher.iter(|| rust_c7e6d604d2e06687(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7E6D604D2E06687.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7e6d604d2e06687(regime);
                    bencher.iter(|| reference_c7e6d604d2e06687(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BC9EFF5165F2EDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bc9eff5165f2edb(regime);
                    bencher.iter(|| rust_5bc9eff5165f2edb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BC9EFF5165F2EDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bc9eff5165f2edb(regime);
                    bencher.iter(|| reference_5bc9eff5165f2edb(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_9D2B9D5FE029D5E2 , REFERENCE_9D2B9D5FE029D5E2 , RUST_D78C5C30E10E2EEB , REFERENCE_D78C5C30E10E2EEB , RUST_58EE91D6741386A6 , REFERENCE_58EE91D6741386A6 , RUST_118F52EC8D57D0EF , REFERENCE_118F52EC8D57D0EF , RUST_AE6268FE2A91643A , REFERENCE_AE6268FE2A91643A , RUST_BCFD59DCE0108E43 , REFERENCE_BCFD59DCE0108E43 , RUST_90516998153E509D , REFERENCE_90516998153E509D , RUST_C8FE873D046E04C5 , REFERENCE_C8FE873D046E04C5 , RUST_14596387B2624AF9 , REFERENCE_14596387B2624AF9 , RUST_41806FBB524A677D , REFERENCE_41806FBB524A677D , RUST_6C39F183C31FC573 , REFERENCE_6C39F183C31FC573 , RUST_06CCBE830215D39B , REFERENCE_06CCBE830215D39B , RUST_56D09446773D5924 , REFERENCE_56D09446773D5924 , RUST_A94A81A7052E9AA3 , REFERENCE_A94A81A7052E9AA3 , RUST_5D492D771ADF8B84 , REFERENCE_5D492D771ADF8B84 , RUST_2EA5CFE464B58E21 , REFERENCE_2EA5CFE464B58E21 , RUST_EF2D7E7E46DCE06F , REFERENCE_EF2D7E7E46DCE06F , RUST_D1F1210C0CC965E9 , REFERENCE_D1F1210C0CC965E9 , RUST_70BF9ED335F6319B , REFERENCE_70BF9ED335F6319B , RUST_683CB6A9614E59BB , REFERENCE_683CB6A9614E59BB , RUST_B7F90570C6866FD2 , REFERENCE_B7F90570C6866FD2 , RUST_C7E6D604D2E06687 , REFERENCE_C7E6D604D2E06687 , RUST_5BC9EFF5165F2EDB , REFERENCE_5BC9EFF5165F2EDB] , } , } ,);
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
