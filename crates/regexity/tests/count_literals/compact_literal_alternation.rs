#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"\b(go (test|build|vet|run|mod|get|install|generate|work|clean)|brew (install|upgrade|uninstall|reinstall|tap)|golangci-lint|gofmt|pytest|python3? -m|uv (run|pip)|pip install|ruff|mypy|npm|npx|pnpm|yarn|bun |cargo |make\b|cmake|ctest|ninja|meson|bazel|buck2|gh (pr|run|release|issue|workflow|api)|git [a-z-]+|docker|kubectl|helm|terraform|psql|mysql|latexmk|mvn|gradle|dotnet|swift (build|test)|bundle exec|rails|rake|rspec|phpunit|composer (install|update|require)|tox|nox|jest|vitest|playwright|cypress|deno|tsc|sbt|stack (build|test|run|exec)|cabal|ghc|dune|zig|nix|rustc|clang\+\+|clang|g\+\+|gcc|pdm run|poetry run|deja )";

regex!(
    LargeCommands,
    r"\b(go (test|build|vet|run|mod|get|install|generate|work|clean)|brew (install|upgrade|uninstall|reinstall|tap)|golangci-lint|gofmt|pytest|python3? -m|uv (run|pip)|pip install|ruff|mypy|npm|npx|pnpm|yarn|bun |cargo |make\b|cmake|ctest|ninja|meson|bazel|buck2|gh (pr|run|release|issue|workflow|api)|git [a-z-]+|docker|kubectl|helm|terraform|psql|mysql|latexmk|mvn|gradle|dotnet|swift (build|test)|bundle exec|rails|rake|rspec|phpunit|composer (install|update|require)|tox|nox|jest|vitest|playwright|cypress|deno|tsc|sbt|stack (build|test|run|exec)|cabal|ghc|dune|zig|nix|rustc|clang\+\+|clang|g\+\+|gcc|pdm run|poetry run|deja )",
    dialect = Go
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        LargeCommands.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        LargeCommands
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        "{haystack:?}"
    );
}

#[test]
fn large_command_set_preserves_priority_prefixes_and_adjacency() {
    for haystack in [
        "",
        "go test",
        "brew install",
        "python -m module",
        "python3 -m module",
        "make target",
        "makefile",
        "git status",
        "git feature-branch",
        "git 123",
        "clang++ clang g++ gcc",
        "cargo build npm test go vet",
        "prefixdocker",
        "é docker 世界",
        "deja ",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn captures_and_find_paths_remain_generic_and_exact() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    for haystack in ["go build", "brew upgrade", "gh workflow", "stack exec"] {
        let ours = LargeCommands
            .captures(haystack)
            .expect("test fixture must compile or produce the expected match");
        let theirs = reference
            .captures(haystack)
            .expect("test fixture must compile or produce the expected match");
        for group in 0..LargeCommands.captures_len() {
            assert_eq!(
                ours.get(group).map(|matched| matched.as_str()),
                theirs.get(group).map(|matched| matched.as_str()),
                "{haystack:?}, group {group}"
            );
        }
    }
}

#[test]
fn dense_near_misses_and_long_prose_remain_linear() {
    let near_misses = "clangx g+x gox brewx dockerx kubectlx ".repeat(4096);
    assert_parity(&near_misses);

    let prose =
        "ordinary prose discusses compilers containers deployment and testing without commands. "
            .repeat(2048);
    assert_parity(&prose);

    for haystack in [
        "a".repeat(65_536),
        "\0".repeat(65_536),
        " ".repeat(65_536),
        "\n".repeat(65_536),
        "ab01 \n".repeat(8192),
    ] {
        assert_parity(&haystack);
    }
}
