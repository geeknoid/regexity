#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const BABEL_PATTERN: &str = r"(^|/)@?babel[-/]loader($|/|\.)";
const MAHL_PATTERN: &str =
    r"[/\\](?:mahl\.Server\.Tests|mahl\.Shared\.Test|mahl\.Tests\.Shared)[/\\]";
const SKILL_PATTERN: &str = r"/[^)\n]*/skills/\.system/([^/\n]+)/SKILL\.md";
const NEXT_PATTERN: &str = r"(?x)
    [/\\]next[/\\]dist[/\\]compiled[/\\](?:react|react-dom|react-server-dom-webpack|react-server-dom-turbopack|scheduler)[/\\]
    | node_modules[/\\](?:react|react-dom|scheduler)[/\\]
    | node_modules[/\\]next[/\\]
    | [/\\]\.next[/\\]static[/\\]chunks[/\\]webpack\.js$
    | edge-runtime-webpack\.js$
    | webpack-runtime\.js$";

regex!(
    BabelLoader,
    r"(^|/)@?babel[-/]loader($|/|\.)",
    dialect = Rust
);
regex!(
    MahlProjects,
    r"[/\\](?:mahl\.Server\.Tests|mahl\.Shared\.Test|mahl\.Tests\.Shared)[/\\]",
    dialect = Python
);
regex!(
    SkillPath,
    r"/[^)\n]*/skills/\.system/([^/\n]+)/SKILL\.md",
    dialect = Rust
);
regex!(
    SeparatedComponents,
    r"[A-Za-z0-9_-]+(?:~[A-Za-z0-9_-]+)+",
    dialect = Rust
);
regex!(
    NextInternals,
    r"(?x)
        [/\\]next[/\\]dist[/\\]compiled[/\\](?:react|react-dom|react-server-dom-webpack|react-server-dom-turbopack|scheduler)[/\\]
        | node_modules[/\\](?:react|react-dom|scheduler)[/\\]
        | node_modules[/\\]next[/\\]
        | [/\\]\.next[/\\]static[/\\]chunks[/\\]webpack\.js$
        | edge-runtime-webpack\.js$
        | webpack-runtime\.js$",
    dialect = Rust
);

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
            compiled
                .find_iter(haystack)
                .map(|matched| matched.as_str())
                .collect::<Vec<_>>(),
            reference
                .find_iter(haystack)
                .map(|matched| matched.as_str())
                .collect::<Vec<_>>(),
            "{pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn required_component_pairs_preserve_cached_scans_and_nonoverlap() {
    let misses = "word~[界 ".repeat(1_024);
    let later_match = format!("{misses}one~two");
    assert_parity(
        SeparatedComponents,
        SeparatedComponents.as_str(),
        &[
            "",
            SeparatedComponents.as_str(),
            "~",
            "one~",
            "~one~two",
            "one~two~three four~five",
            "one~two界three~four",
            "界one~two",
            "one~界",
            "one~~two",
            "a~b c~d e~f",
            &"~".repeat(1_024),
            &misses,
            &later_match,
        ],
    );
}

#[test]
fn edge_and_delimited_segments_match_reference() {
    let dense_babel_misses = "xbabel-loaderx/babelxloader/".repeat(4_096);
    assert_parity(
        BabelLoader,
        BABEL_PATTERN,
        &[
            "",
            "babel-loader",
            "@babel/loader",
            "/babel-loader/",
            "/@babel/loader.",
            "x/@babel-loader/y",
            "xbabel-loader",
            "/babel_loader/",
            "/babel-loaderx",
            "/babel-loader//babel-loader/",
            dense_babel_misses.as_str(),
        ],
    );

    let dense_mahl_misses = r"\mahl.Server.Test/\mahl.Shared.Tests/".repeat(4_096);
    assert_parity(
        MahlProjects,
        MAHL_PATTERN,
        &[
            "",
            "/mahl.Server.Tests/",
            r"\mahl.Server.Tests/",
            r"/mahl.Shared.Test\",
            r"\mahl.Tests.Shared\",
            "/mahl.server.tests/",
            "/mahl.Server.Tests",
            "x/mahl.Server.Tests/y",
            "/mahl.Server.Tests//mahl.Shared.Test/",
            dense_mahl_misses.as_str(),
        ],
    );
}

#[test]
fn skill_paths_preserve_excluded_runs_and_captures() {
    let dense_skill_misses = "/prefix/skills/.system//SKILL.md".repeat(2_048);
    assert_parity(
        SkillPath,
        SKILL_PATTERN,
        &[
            "",
            "/root/skills/.system/name/SKILL.md",
            "//skills/.system/名字/SKILL.md",
            "/a/b/c/skills/.system/x-y/SKILL.md",
            "/a)/skills/.system/x/SKILL.md",
            "/a\n/skills/.system/x/SKILL.md",
            "/a/skills/.system//SKILL.md",
            "/a/skills/.system/x/y/SKILL.md",
            "/a/skills/.system/x/SKILL.md/a/skills/.system/y/SKILL.md",
            dense_skill_misses.as_str(),
        ],
    );
    assert_eq!(
        SkillPath
            .captures("/root/skills/.system/name/SKILL.md")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("name")
    );
}

#[test]
fn next_internal_branches_match_reference() {
    let dense_next_misses =
        "node_modules/reactx/webpack-runtime.jsx/next/dist/compiled/reactx/".repeat(2_048);
    assert_parity(
        NextInternals,
        NEXT_PATTERN,
        &[
            "",
            "/next/dist/compiled/react/",
            r"\next\dist\compiled\react-dom\",
            "/next/dist/compiled/react-server-dom-webpack/",
            r"\next/dist\compiled/react-server-dom-turbopack/",
            "/next/dist/compiled/scheduler/",
            "node_modules/react/",
            r"node_modules\react-dom\",
            "node_modules/scheduler/",
            "node_modules/next/",
            "/.next/static/chunks/webpack.js",
            r"\.next\static\chunks\webpack.js",
            "prefix/.next/static/chunks/webpack.js",
            "edge-runtime-webpack.js",
            "prefix edge-runtime-webpack.js",
            "webpack-runtime.js",
            "webpack-runtime.jsx",
            "/next/dist/compiled/reactx/",
            dense_next_misses.as_str(),
        ],
    );
}
