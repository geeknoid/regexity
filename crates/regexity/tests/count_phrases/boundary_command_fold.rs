#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    Commands,
    r"\b(go (test|build|vet|run|mod|get|install|generate|work|clean)|brew (install|upgrade|uninstall|reinstall|tap)|golangci-lint|gofmt|pytest|python3? -m|uv (run|pip)|pip install|ruff|mypy|npm|npx|pnpm|yarn|bun |cargo |make\b|cmake|ctest|ninja|meson|bazel|buck2|gh (pr|run|release|issue|workflow|api)|git [a-z-]+|docker|kubectl|helm|terraform|psql|mysql|latexmk|mvn|gradle|dotnet|swift (build|test)|bundle exec|rails|rake|rspec|phpunit|composer (install|update|require)|tox|nox|jest|vitest|playwright|cypress|deno|tsc|sbt|stack (build|test|run|exec)|cabal|ghc|dune|zig|nix|rustc|clang\+\+|clang|g\+\+|gcc|pdm run|poetry run|deja )",
    dialect = Go
);
regex!(SlackToken, r"\bxoxb-[A-Za-z0-9\-]{20,}", dialect = Python);
regex!(
    Alert,
    r"(?i)(?:🚫|⚠️?|❗|ℹ️?)\s*(?:no\s+streams?\s+(?:found|available)|streams?\s+filtered|streams?\s+blocked|filtered)",
    dialect = Rust
);
regex!(Svg, r"(?i)<svg", dialect = Go);
regex!(Year, r"\b(((?:19[0-9]|20[0-9])[0-9]))\b", dialect = Go);
regex!(ShortFoldedWord, r"(?i)\b((KS))\b", dialect = Rust);
regex!(ShortFoldedMixed, r"(?i)\b((3Q))\b", dialect = Rust);
regex!(ShortKeywordClass, r"\b(?:ab|qy)\d{2}\b", dialect = Rust);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex<str>>(compiled: R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        assert_eq!(
            compiled.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern:?} on {haystack:?}"
        );
        assert_eq!(
            compiled.find(haystack).map(|matched| matched.as_str()),
            reference.find(haystack).map(|matched| matched.as_str()),
            "find parity for {pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn short_folded_words_preserve_unicode_variants_and_boundaries() {
    let samples = [
        String::new(),
        "KS kS Ks ks \u{212a}S \u{212a}s K\u{17f} k\u{17f} \u{212a}\u{17f}".to_owned(),
        "3Q 3q 33Q 3Qx é3Q 3Qé _3Q 3Q_".to_owned(),
        "xKS KSx x\u{212a}\u{17f} \u{212a}\u{17f}x \u{e9}KS KS\u{e9} _KS KS_".to_owned(),
        "KS! \u{212a}\u{17f}, 3q. \u{4e16}\u{754c} KS \u{4e16}\u{754c} 3Q".repeat(256),
        "xKS".repeat(4096),
        format!("{}KS{}", "x".repeat(4096), "y".repeat(4096)),
        format!("{} KS 3Q \u{212a}\u{17f} ", "é".repeat(4096)),
    ];
    let haystacks: Vec<_> = samples.iter().map(String::as_str).collect();
    assert_parity(ShortFoldedWord, ShortFoldedWord.as_str(), &haystacks);
    assert_parity(ShortFoldedMixed, ShortFoldedMixed.as_str(), &haystacks);
}

#[test]
fn command_alternation_preserves_priority_boundaries_and_captures() {
    let pattern = r"\b(go (test|build|vet|run|mod|get|install|generate|work|clean)|brew (install|upgrade|uninstall|reinstall|tap)|golangci-lint|gofmt|pytest|python3? -m|uv (run|pip)|pip install|ruff|mypy|npm|npx|pnpm|yarn|bun |cargo |make\b|cmake|ctest|ninja|meson|bazel|buck2|gh (pr|run|release|issue|workflow|api)|git [a-z-]+|docker|kubectl|helm|terraform|psql|mysql|latexmk|mvn|gradle|dotnet|swift (build|test)|bundle exec|rails|rake|rspec|phpunit|composer (install|update|require)|tox|nox|jest|vitest|playwright|cypress|deno|tsc|sbt|stack (build|test|run|exec)|cabal|ghc|dune|zig|nix|rustc|clang\+\+|clang|g\+\+|gcc|pdm run|poetry run|deja )";
    assert_parity(
        Commands,
        pattern,
        &[
            "",
            "go test; cargo build; git status; make",
            "xgo test golangci-lint docker",
            "git feature-branch git --invalid",
            "deja vu deja ",
            "Шерлок cargo 世界 go build",
            &"ab01_- ".repeat(8_192),
            &"golangci".repeat(8_192),
        ],
    );
    assert_eq!(
        Commands
            .captures("go test")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("go test")
    );
}

#[test]
fn fixed_token_tail_preserves_python_boundary_and_minimum() {
    let pattern = r"\bxoxb-[A-Za-z0-9\-]{20,}";
    assert_parity(
        SlackToken,
        pattern,
        &[
            "",
            "xoxb-12345678901234567890",
            "_xoxb-12345678901234567890",
            "éxoxb-abcdefghijklmnopqrst!",
            "xoxb-1234567890123456789",
            &format!("xoxb-{}", "a-0Z".repeat(16_384)),
        ],
    );
}

#[test]
fn folded_alerts_preserve_unicode_icons_whitespace_and_phrases() {
    let pattern = r"(?i)(?:🚫|⚠️?|❗|ℹ️?)\s*(?:no\s+streams?\s+(?:found|available)|streams?\s+filtered|streams?\s+blocked|filtered)";
    assert_parity(
        Alert,
        pattern,
        &[
            "",
            "🚫 no streams found",
            "⚠️\u{2003}STREAM BLOCKED",
            "⚠streams filtered",
            "ℹ️filtered",
            "❗ no stream available",
            "— ordinary Unicode prose —",
            "⚠️ no streams missing",
            &"🚫filtered ⚠️ streams blocked ".repeat(2_048),
        ],
    );
}

#[test]
fn folded_svg_literal_preserves_unicode_simple_fold() {
    assert_parity(
        Svg,
        r"(?i)<svg",
        &[
            "",
            "<svg",
            "<SVG>",
            "<ſvg",
            "x<svg<ſVG",
            "<sv",
            &"aaaaaaaa".repeat(8_192),
        ],
    );
}

#[test]
fn short_keyword_class_tails_preserve_unicode_boundaries_and_word_skips() {
    let samples = [
        String::new(),
        ShortKeywordClass.as_str().to_owned(),
        "ab12 qy٣٤ ab９８ qy12 ab1 qy123".to_owned(),
        "xab12 ab12x éab12 ab12界 _ab12 ab12_".to_owned(),
        "ab1 ab12 qy0 qy٣٤ ab界 ab９８".repeat(256),
        "ab12".repeat(4_096),
        format!("{} qy٥٦", "ab12".repeat(4_096)),
    ];
    let haystacks: Vec<_> = samples.iter().map(String::as_str).collect();
    assert_parity(ShortKeywordClass, ShortKeywordClass.as_str(), &haystacks);
}

#[test]
fn boundary_year_preserves_fixed_range_and_nested_captures() {
    let pattern = r"\b(((?:19[0-9]|20[0-9])[0-9]))\b";
    assert_parity(
        Year,
        pattern,
        &[
            "",
            "1999 2000 2099",
            "1899 2100",
            "x1999 2000x",
            "é1999—۲۰۰۰",
            "19191919",
            &"19".repeat(32_768),
        ],
    );
    let captures = Year
        .captures("year 2026")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures.get(1).map(|matched| matched.as_str()),
        Some("2026")
    );
    assert_eq!(
        captures.get(2).map(|matched| matched.as_str()),
        Some("2026")
    );
}
