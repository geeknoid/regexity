//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_lookahead_002";
regexity::regex!(
    Native0,
    "^(?:Error: )?([\\S\\s]*?(?=\\n\\s*at\\s.*:\\d*:\\d*)|\\s*.*)([\\S\\s]*)$",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "^(?:github:|https:\\/\\/github\\.com\\/)?(?!\\.{1,2}\\/)([a-zA-Z._0-9-]+)\\/(?!\\.{1,2}(?:#|$))([a-zA-Z._0-9-]+?)(?:\\.git)?(?:#.*)?$",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "^(?:github:|https:\\/\\/github\\.com\\/|git:\\/\\/github\\.com\\/)?(?!\\.{1,2}\\/)([a-zA-Z0-9._-]+)\\/(?!\\.{1,2}(?:#|$))([a-zA-Z0-9._-]+?)(?:\\.git)?(#.*)?$",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "^(?=.+$)", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "^([+-]?[\\d.]+e)(?:\\+|(-))?0*(?=\\d)",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "^([^#:]*:)?((?:(?!::)[^#])*)(?:#((?:(?!::).)*))?(?:::(.*))?$",
    dialect = JavaScript
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "^(\\s*import(?:\\s+type)?\\s+)([A-Za-z_$][\\w$]*)AstroComponent(?=\\s*,|\\s+from\\b)",
    dialect = JavaScript
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "^(pre|post)(?!(install|pack)$)",
    dialect = JavaScript
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "^=(?=\\{)", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "^=\\s*([^>\\'\\\"\\s]*(?:[^>\\'\\\"\\s\\/]|\\/(?=\\s)))",
    dialect = JavaScript
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "^[ \\t]*\\/\\*\\*(?:[^*]|\\*(?!\\/))*\\*\\/[ \\t]*\\r?\\n",
    dialect = JavaScript
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "^\\[(\\\\*[\\w:]+\\\\*)\\](\\.)|(\\.)\\[(\\\\*[\\w:]+\\\\*)\\](?=\\.|$)|\\[(\\\\*[\\w:]+\\\\*)\\]",
    dialect = JavaScript
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "^\\s+(?!-)[^:]+\\s+\\S+", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "^diff --git a\\/.*\\.DS_Store b\\/.*\\.DS_Store[\\s\\S]+?(?=^diff --git)",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "^pre(?!release)", dialect = JavaScript);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "^0+(?=.)", dialect = JavaScript);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "^0+(?=\\d)", dialect = JavaScript);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "^patch:[^@]+@(?!npm(:|%3A))",
    dialect = JavaScript
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "^https:\\/\\/github\\.com\\/(?!\\.{1,2}\\/)([a-zA-Z0-9._-]+)\\/(?!\\.{1,2}(?:#|$))([a-zA-Z0-9._-]+?)\\/tarball\\/(.+)?$",
    dialect = JavaScript
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "^https?:(?!\\/\\/)", dialect = JavaScript);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "^next[/\\\\]dist[/\\\\]shared[/\\\\](?!lib[/\\\\]router[/\\\\]router)",
    dialect = JavaScript
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "^next[/\\\\]dist[/\\\\]esm[/\\\\]shared[/\\\\](?!lib[/\\\\]router[/\\\\]router)",
    dialect = JavaScript
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "a(?!b)", dialect = JavaScript);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "node_modules(?!(\\\\{2}|\\/)\\.cache)",
    dialect = JavaScript
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "hasOwnProperty|(function).*?(?=\\\\\\()| for .+?(?=\\\\\\])",
    dialect = JavaScript
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
static ENTRIES: [support::Entry; 25usize] = [
    support::Entry {
        local: 0usize,
        index: 9104usize,
        id: "5ec629c2bcd6d490",
        pattern: "^(?:Error: )?([\\S\\s]*?(?=\\n\\s*at\\s.*:\\d*:\\d*)|\\s*.*)([\\S\\s]*)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-message-util/src/index.ts",
        dialect: "javascript",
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
            "regex parse error:\n    ^(?:Error: )?([\\S\\s]*?(?=\\n\\s*at\\s.*:\\d*:\\d*)|\\s*.*)([\\S\\s]*)$\n                          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 9269usize,
        id: "373805e68018bbe2",
        pattern: "^(?:github:|https:\\/\\/github\\.com\\/)?(?!\\.{1,2}\\/)([a-zA-Z._0-9-]+)\\/(?!\\.{1,2}(?:#|$))([a-zA-Z._0-9-]+?)(?:\\.git)?(?:#.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-git/sources/gitUtils.ts",
        dialect: "javascript",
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
            "regex parse error:\n    ^(?:github:|https:\\/\\/github\\.com\\/)?(?!\\.{1,2}\\/)([a-zA-Z._0-9-]+)\\/(?!\\.{1,2}(?:#|$))([a-zA-Z._0-9-]+?)(?:\\.git)?(?:#.*)?$\n                                         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 9270usize,
        id: "dfea5d821b080f78",
        pattern: "^(?:github:|https:\\/\\/github\\.com\\/|git:\\/\\/github\\.com\\/)?(?!\\.{1,2}\\/)([a-zA-Z0-9._-]+)\\/(?!\\.{1,2}(?:#|$))([a-zA-Z0-9._-]+?)(?:\\.git)?(#.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-git/sources/utils/normalizeRepoUrl.ts",
        dialect: "javascript",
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
            "regex parse error:\n    ^(?:github:|https:\\/\\/github\\.com\\/|git:\\/\\/github\\.com\\/)?(?!\\.{1,2}\\/)([a-zA-Z0-9._-]+)\\/(?!\\.{1,2}(?:#|$))([a-zA-Z0-9._-]+?)(?:\\.git)?(#.*)?$\n                                                               ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 9464usize,
        id: "a96bd6c3a8ca0acb",
        pattern: "^(?=.+$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/playwright/blob/1b44f5a441f391538c42c7ce36dd8ce779a5d6a1/packages/playwright/src/matchers/toMatchSnapshot.ts",
        dialect: "javascript",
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
            "regex parse error:\n    ^(?=.+$)\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 9628usize,
        id: "48f19d0ba7490312",
        pattern: "^([+-]?[\\d.]+e)(?:\\+|(-))?0*(?=\\d)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/prettier/prettier/blob/f61f2ba430be52aabc3059fe649046c332c6588f/src/utilities/print-number.js",
        dialect: "javascript",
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
            "regex parse error:\n    ^([+-]?[\\d.]+e)(?:\\+|(-))?0*(?=\\d)\n                                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 9764usize,
        id: "3d1189ec5264d5b7",
        pattern: "^([^#:]*:)?((?:(?!::)[^#])*)(?:#((?:(?!::).)*))?(?:::(.*))?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/structUtils.ts",
        dialect: "javascript",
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
            "regex parse error:\n    ^([^#:]*:)?((?:(?!::)[^#])*)(?:#((?:(?!::).)*))?(?:::(.*))?$\n                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 10061usize,
        id: "616ad8e61c089db8",
        pattern: "^(\\s*import(?:\\s+type)?\\s+)([A-Za-z_$][\\w$]*)AstroComponent(?=\\s*,|\\s+from\\b)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/language-tools/language-server/src/plugins/typescript/utils.ts",
        dialect: "javascript",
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
            "regex parse error:\n    ^(\\s*import(?:\\s+type)?\\s+)([A-Za-z_$][\\w$]*)AstroComponent(?=\\s*,|\\s+from\\b)\n                                                               ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 10245usize,
        id: "911e687e3077fd13",
        pattern: "^(pre|post)(?!(install|pack)$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-doctor/sources/cli.ts",
        dialect: "javascript",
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
            "regex parse error:\n    ^(pre|post)(?!(install|pack)$)\n               ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 10607usize,
        id: "b91e4c0a58c5d2c0",
        pattern: "^=(?=\\{)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/astro-prism/src/plugin.ts",
        dialect: "javascript",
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
            "regex parse error:\n    ^=(?=\\{)\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 10610usize,
        id: "621e7db3ffdd34ee",
        pattern: "^=\\s*([^>\\'\\\"\\s]*(?:[^>\\'\\\"\\s\\/]|\\/(?=\\s)))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
        dialect: "javascript",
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
            "regex parse error:\n    ^=\\s*([^>\\'\\\"\\s]*(?:[^>\\'\\\"\\s\\/]|\\/(?=\\s)))\n                                       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 10922usize,
        id: "e49e6bc39a1fac96",
        pattern: "^[ \\t]*\\/\\*\\*(?:[^*]|\\*(?!\\/))*\\*\\/[ \\t]*\\r?\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/Template.js",
        dialect: "javascript",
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
            "regex parse error:\n    ^[ \\t]*\\/\\*\\*(?:[^*]|\\*(?!\\/))*\\*\\/[ \\t]*\\r?\\n\n                           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 11904usize,
        id: "3661e4c7179c5c2d",
        pattern: "^\\[(\\\\*[\\w:]+\\\\*)\\](\\.)|(\\.)\\[(\\\\*[\\w:]+\\\\*)\\](?=\\.|$)|\\[(\\\\*[\\w:]+\\\\*)\\]",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/config/defaults.js",
        dialect: "javascript",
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
            "regex parse error:\n    ^\\[(\\\\*[\\w:]+\\\\*)\\](\\.)|(\\.)\\[(\\\\*[\\w:]+\\\\*)\\](?=\\.|$)|\\[(\\\\*[\\w:]+\\\\*)\\]\n                                                  ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 12256usize,
        id: "bb8021b368a2d9ee",
        pattern: "^\\s+(?!-)[^:]+\\s+\\S+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/Configuration.ts",
        dialect: "javascript",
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
            "regex parse error:\n    ^\\s+(?!-)[^:]+\\s+\\S+\n        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 12475usize,
        id: "7f1d4f6f5e538e1f",
        pattern: "^diff --git a\\/.*\\.DS_Store b\\/.*\\.DS_Store[\\s\\S]+?(?=^diff --git)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/patching/commands/src/patchCommit.ts",
        dialect: "javascript",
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
            "regex parse error:\n    ^diff --git a\\/.*\\.DS_Store b\\/.*\\.DS_Store[\\s\\S]+?(?=^diff --git)\n                                                       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 12793usize,
        id: "b16d3ac1c9f648b2",
        pattern: "^pre(?!release)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/versioning/src/assembleReleasePlan.ts",
        dialect: "javascript",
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
            "regex parse error:\n    ^pre(?!release)\n        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 10494usize,
        id: "47d0accfb40d4259",
        pattern: "^0+(?=.)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/syntax.js",
        dialect: "javascript",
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
            "regex parse error:\n    ^0+(?=.)\n       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 10495usize,
        id: "504bf2ed61b2ae1b",
        pattern: "^0+(?=\\d)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/syntax.js",
        dialect: "javascript",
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
            "regex parse error:\n    ^0+(?=\\d)\n       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 12783usize,
        id: "bd5490d6ae52a21a",
        pattern: "^patch:[^@]+@(?!npm(:|%3A))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/Project.ts",
        dialect: "javascript",
        native: Some(native_count_17),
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
            "regex parse error:\n    ^patch:[^@]+@(?!npm(:|%3A))\n                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 12620usize,
        id: "476b56cd03d7a7b0",
        pattern: "^https:\\/\\/github\\.com\\/(?!\\.{1,2}\\/)([a-zA-Z0-9._-]+)\\/(?!\\.{1,2}(?:#|$))([a-zA-Z0-9._-]+?)\\/tarball\\/(.+)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/plugin-git/sources/gitUtils.ts",
        dialect: "javascript",
        native: Some(native_count_18),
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
            "regex parse error:\n    ^https:\\/\\/github\\.com\\/(?!\\.{1,2}\\/)([a-zA-Z0-9._-]+)\\/(?!\\.{1,2}(?:#|$))([a-zA-Z0-9._-]+?)\\/tarball\\/(.+)?$\n                            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 12629usize,
        id: "1b8d3e0bec7b7ff0",
        pattern: "^https?:(?!\\/\\/)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/axios/axios/blob/84a9f3b9a4f3244b8c8e818f557d64c7b964fb25/lib/core/buildFullPath.js",
        dialect: "javascript",
        native: Some(native_count_19),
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
            "regex parse error:\n    ^https?:(?!\\/\\/)\n            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 14397usize,
        id: "190128bff8c94a1a",
        pattern: "^next[/\\\\]dist[/\\\\]shared[/\\\\](?!lib[/\\\\]router[/\\\\]router)",
        engine: "Rust regress",
        url: "https://github.com/Aloys7878/ROYAL-MIX-/blob/1ab0ab6779e24a00996644e7d4ed5484e6a0dbc8/rspack/crates/binding/src/handle_externals.rs#L40",
        dialect: "javascript",
        native: Some(native_count_20),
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
            "regex parse error:\n    ^next[/\\\\]dist[/\\\\]shared[/\\\\](?!lib[/\\\\]router[/\\\\]router)\n                                  ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 14399usize,
        id: "e88d1d55ceb78286",
        pattern: "^next[/\\\\]dist[/\\\\]esm[/\\\\]shared[/\\\\](?!lib[/\\\\]router[/\\\\]router)",
        engine: "Rust regress",
        url: "https://github.com/Aloys7878/ROYAL-MIX-/blob/1ab0ab6779e24a00996644e7d4ed5484e6a0dbc8/rspack/crates/binding/src/handle_externals.rs#L47",
        dialect: "javascript",
        native: Some(native_count_21),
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
            "regex parse error:\n    ^next[/\\\\]dist[/\\\\]esm[/\\\\]shared[/\\\\](?!lib[/\\\\]router[/\\\\]router)\n                                          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 14003usize,
        id: "2bfee850e690c125",
        pattern: "a(?!b)",
        engine: "Rust regress",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbo-esregex/src/lib.rs#L309",
        dialect: "javascript",
        native: Some(native_count_22),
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
            "regex parse error:\n    a(?!b)\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 13587usize,
        id: "8e095676e31d2c4a",
        pattern: "node_modules(?!(\\\\{2}|\\/)\\.cache)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-doctor/sources/cli.ts",
        dialect: "javascript",
        native: Some(native_count_23),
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
            "regex parse error:\n    node_modules(?!(\\\\{2}|\\/)\\.cache)\n                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 13347usize,
        id: "9091c1275c7a143c",
        pattern: "hasOwnProperty|(function).*?(?=\\\\\\()| for .+?(?=\\\\\\])",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
        dialect: "javascript",
        native: Some(native_count_24),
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
            "regex parse error:\n    hasOwnProperty|(function).*?(?=\\\\\\()| for .+?(?=\\\\\\])\n                                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_5ec629c2bcd6d490(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5EC629C2BCD6D490,
        GROUP_NAME,
        "count_javascript_error_s_s_n_5ec629c2bcd6d490"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ec629c2bcd6d490)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ec629c2bcd6d490)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ec629c2bcd6d490)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ec629c2bcd6d490)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ec629c2bcd6d490)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ec629c2bcd6d490)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ec629c2bcd6d490)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ec629c2bcd6d490)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ec629c2bcd6d490)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ec629c2bcd6d490)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ec629c2bcd6d490)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ec629c2bcd6d490)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ec629c2bcd6d490)]
    fn native_5ec629c2bcd6d490(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ec629c2bcd6d490"
        );
        std::hint::black_box(result)
    }
    fn setup_native_373805e68018bbe2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_373805E68018BBE2,
        GROUP_NAME,
        "count_javascript_github_https_github_com_373805e68018bbe2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_373805e68018bbe2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_373805e68018bbe2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_373805e68018bbe2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_373805e68018bbe2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_373805e68018bbe2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_373805e68018bbe2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_373805e68018bbe2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_373805e68018bbe2)]
    #[bench::space_run(args = (8usize), setup = setup_native_373805e68018bbe2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_373805e68018bbe2)]
    #[bench::alternating(args = (10usize), setup = setup_native_373805e68018bbe2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_373805e68018bbe2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_373805e68018bbe2)]
    fn native_373805e68018bbe2(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_373805e68018bbe2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dfea5d821b080f78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DFEA5D821B080F78,
        GROUP_NAME,
        "count_javascript_github_https_github_com_dfea5d821b080f78"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dfea5d821b080f78)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dfea5d821b080f78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dfea5d821b080f78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dfea5d821b080f78)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dfea5d821b080f78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dfea5d821b080f78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dfea5d821b080f78)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dfea5d821b080f78)]
    #[bench::space_run(args = (8usize), setup = setup_native_dfea5d821b080f78)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dfea5d821b080f78)]
    #[bench::alternating(args = (10usize), setup = setup_native_dfea5d821b080f78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dfea5d821b080f78)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dfea5d821b080f78)]
    fn native_dfea5d821b080f78(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dfea5d821b080f78"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a96bd6c3a8ca0acb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A96BD6C3A8CA0ACB,
        GROUP_NAME,
        "count_javascript_pattern_a96bd6c3a8ca0acb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a96bd6c3a8ca0acb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a96bd6c3a8ca0acb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a96bd6c3a8ca0acb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a96bd6c3a8ca0acb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a96bd6c3a8ca0acb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a96bd6c3a8ca0acb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a96bd6c3a8ca0acb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a96bd6c3a8ca0acb)]
    #[bench::space_run(args = (8usize), setup = setup_native_a96bd6c3a8ca0acb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a96bd6c3a8ca0acb)]
    #[bench::alternating(args = (10usize), setup = setup_native_a96bd6c3a8ca0acb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a96bd6c3a8ca0acb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a96bd6c3a8ca0acb)]
    fn native_a96bd6c3a8ca0acb(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a96bd6c3a8ca0acb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48f19d0ba7490312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48F19D0BA7490312,
        GROUP_NAME,
        "count_javascript_d_e_0_d_48f19d0ba7490312"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48f19d0ba7490312)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48f19d0ba7490312)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48f19d0ba7490312)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48f19d0ba7490312)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48f19d0ba7490312)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48f19d0ba7490312)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48f19d0ba7490312)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48f19d0ba7490312)]
    #[bench::space_run(args = (8usize), setup = setup_native_48f19d0ba7490312)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48f19d0ba7490312)]
    #[bench::alternating(args = (10usize), setup = setup_native_48f19d0ba7490312)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48f19d0ba7490312)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48f19d0ba7490312)]
    fn native_48f19d0ba7490312(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48f19d0ba7490312"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d1189ec5264d5b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D1189EC5264D5B7,
        GROUP_NAME,
        "count_javascript_pattern_3d1189ec5264d5b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d1189ec5264d5b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d1189ec5264d5b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d1189ec5264d5b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d1189ec5264d5b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d1189ec5264d5b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d1189ec5264d5b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d1189ec5264d5b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d1189ec5264d5b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d1189ec5264d5b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d1189ec5264d5b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d1189ec5264d5b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d1189ec5264d5b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d1189ec5264d5b7)]
    fn native_3d1189ec5264d5b7(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d1189ec5264d5b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_616ad8e61c089db8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_616AD8E61C089DB8,
        GROUP_NAME,
        "count_javascript_s_import_s_type_616ad8e61c089db8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_616ad8e61c089db8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_616ad8e61c089db8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_616ad8e61c089db8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_616ad8e61c089db8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_616ad8e61c089db8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_616ad8e61c089db8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_616ad8e61c089db8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_616ad8e61c089db8)]
    #[bench::space_run(args = (8usize), setup = setup_native_616ad8e61c089db8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_616ad8e61c089db8)]
    #[bench::alternating(args = (10usize), setup = setup_native_616ad8e61c089db8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_616ad8e61c089db8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_616ad8e61c089db8)]
    fn native_616ad8e61c089db8(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_616ad8e61c089db8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_911e687e3077fd13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_911E687E3077FD13,
        GROUP_NAME,
        "count_javascript_pre_post_install_pack_911e687e3077fd13"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_911e687e3077fd13)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_911e687e3077fd13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_911e687e3077fd13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_911e687e3077fd13)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_911e687e3077fd13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_911e687e3077fd13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_911e687e3077fd13)]
    #[bench::zero_run(args = (7usize), setup = setup_native_911e687e3077fd13)]
    #[bench::space_run(args = (8usize), setup = setup_native_911e687e3077fd13)]
    #[bench::newline_run(args = (9usize), setup = setup_native_911e687e3077fd13)]
    #[bench::alternating(args = (10usize), setup = setup_native_911e687e3077fd13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_911e687e3077fd13)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_911e687e3077fd13)]
    fn native_911e687e3077fd13(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_911e687e3077fd13"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b91e4c0a58c5d2c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B91E4C0A58C5D2C0,
        GROUP_NAME,
        "count_javascript_pattern_b91e4c0a58c5d2c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b91e4c0a58c5d2c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b91e4c0a58c5d2c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b91e4c0a58c5d2c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b91e4c0a58c5d2c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b91e4c0a58c5d2c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b91e4c0a58c5d2c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b91e4c0a58c5d2c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b91e4c0a58c5d2c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_b91e4c0a58c5d2c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b91e4c0a58c5d2c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_b91e4c0a58c5d2c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b91e4c0a58c5d2c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b91e4c0a58c5d2c0)]
    fn native_b91e4c0a58c5d2c0(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b91e4c0a58c5d2c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_621e7db3ffdd34ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_621E7DB3FFDD34EE,
        GROUP_NAME,
        "count_javascript_s_s_s_s_621e7db3ffdd34ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_621e7db3ffdd34ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_621e7db3ffdd34ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_621e7db3ffdd34ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_621e7db3ffdd34ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_621e7db3ffdd34ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_621e7db3ffdd34ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_621e7db3ffdd34ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_621e7db3ffdd34ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_621e7db3ffdd34ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_621e7db3ffdd34ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_621e7db3ffdd34ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_621e7db3ffdd34ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_621e7db3ffdd34ee)]
    fn native_621e7db3ffdd34ee(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_621e7db3ffdd34ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e49e6bc39a1fac96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E49E6BC39A1FAC96,
        GROUP_NAME,
        "count_javascript_t_t_r_n_e49e6bc39a1fac96"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e49e6bc39a1fac96)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e49e6bc39a1fac96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e49e6bc39a1fac96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e49e6bc39a1fac96)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e49e6bc39a1fac96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e49e6bc39a1fac96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e49e6bc39a1fac96)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e49e6bc39a1fac96)]
    #[bench::space_run(args = (8usize), setup = setup_native_e49e6bc39a1fac96)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e49e6bc39a1fac96)]
    #[bench::alternating(args = (10usize), setup = setup_native_e49e6bc39a1fac96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e49e6bc39a1fac96)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e49e6bc39a1fac96)]
    fn native_e49e6bc39a1fac96(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e49e6bc39a1fac96"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3661e4c7179c5c2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3661E4C7179C5C2D,
        GROUP_NAME,
        "count_javascript_w_w_w_3661e4c7179c5c2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3661e4c7179c5c2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3661e4c7179c5c2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3661e4c7179c5c2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3661e4c7179c5c2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3661e4c7179c5c2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3661e4c7179c5c2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3661e4c7179c5c2d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3661e4c7179c5c2d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3661e4c7179c5c2d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3661e4c7179c5c2d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3661e4c7179c5c2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3661e4c7179c5c2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3661e4c7179c5c2d)]
    fn native_3661e4c7179c5c2d(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3661e4c7179c5c2d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb8021b368a2d9ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB8021B368A2D9EE,
        GROUP_NAME,
        "count_javascript_s_s_s_bb8021b368a2d9ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb8021b368a2d9ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb8021b368a2d9ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb8021b368a2d9ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb8021b368a2d9ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb8021b368a2d9ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb8021b368a2d9ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb8021b368a2d9ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb8021b368a2d9ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb8021b368a2d9ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb8021b368a2d9ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb8021b368a2d9ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb8021b368a2d9ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb8021b368a2d9ee)]
    fn native_bb8021b368a2d9ee(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb8021b368a2d9ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f1d4f6f5e538e1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F1D4F6F5E538E1F,
        GROUP_NAME,
        "count_javascript_diff_git_a_ds_7f1d4f6f5e538e1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f1d4f6f5e538e1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f1d4f6f5e538e1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f1d4f6f5e538e1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f1d4f6f5e538e1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f1d4f6f5e538e1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f1d4f6f5e538e1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f1d4f6f5e538e1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f1d4f6f5e538e1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f1d4f6f5e538e1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f1d4f6f5e538e1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f1d4f6f5e538e1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f1d4f6f5e538e1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f1d4f6f5e538e1f)]
    fn native_7f1d4f6f5e538e1f(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f1d4f6f5e538e1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b16d3ac1c9f648b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B16D3AC1C9F648B2,
        GROUP_NAME,
        "count_javascript_pre_release_b16d3ac1c9f648b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b16d3ac1c9f648b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b16d3ac1c9f648b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b16d3ac1c9f648b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b16d3ac1c9f648b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b16d3ac1c9f648b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b16d3ac1c9f648b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b16d3ac1c9f648b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b16d3ac1c9f648b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_b16d3ac1c9f648b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b16d3ac1c9f648b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_b16d3ac1c9f648b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b16d3ac1c9f648b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b16d3ac1c9f648b2)]
    fn native_b16d3ac1c9f648b2(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b16d3ac1c9f648b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47d0accfb40d4259(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47D0ACCFB40D4259,
        GROUP_NAME,
        "count_javascript_0_47d0accfb40d4259"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47d0accfb40d4259)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47d0accfb40d4259)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47d0accfb40d4259)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47d0accfb40d4259)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47d0accfb40d4259)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47d0accfb40d4259)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47d0accfb40d4259)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47d0accfb40d4259)]
    #[bench::space_run(args = (8usize), setup = setup_native_47d0accfb40d4259)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47d0accfb40d4259)]
    #[bench::alternating(args = (10usize), setup = setup_native_47d0accfb40d4259)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47d0accfb40d4259)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47d0accfb40d4259)]
    fn native_47d0accfb40d4259(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47d0accfb40d4259"
        );
        std::hint::black_box(result)
    }
    fn setup_native_504bf2ed61b2ae1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_504BF2ED61B2AE1B,
        GROUP_NAME,
        "count_javascript_0_d_504bf2ed61b2ae1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_504bf2ed61b2ae1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_504bf2ed61b2ae1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_504bf2ed61b2ae1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_504bf2ed61b2ae1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_504bf2ed61b2ae1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_504bf2ed61b2ae1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_504bf2ed61b2ae1b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_504bf2ed61b2ae1b)]
    #[bench::space_run(args = (8usize), setup = setup_native_504bf2ed61b2ae1b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_504bf2ed61b2ae1b)]
    #[bench::alternating(args = (10usize), setup = setup_native_504bf2ed61b2ae1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_504bf2ed61b2ae1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_504bf2ed61b2ae1b)]
    fn native_504bf2ed61b2ae1b(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_504bf2ed61b2ae1b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd5490d6ae52a21a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD5490D6AE52A21A,
        GROUP_NAME,
        "count_javascript_patch_npm_3a_bd5490d6ae52a21a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd5490d6ae52a21a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd5490d6ae52a21a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd5490d6ae52a21a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd5490d6ae52a21a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd5490d6ae52a21a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd5490d6ae52a21a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd5490d6ae52a21a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd5490d6ae52a21a)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd5490d6ae52a21a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd5490d6ae52a21a)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd5490d6ae52a21a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd5490d6ae52a21a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd5490d6ae52a21a)]
    fn native_bd5490d6ae52a21a(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd5490d6ae52a21a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_476b56cd03d7a7b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_476B56CD03D7A7B0,
        GROUP_NAME,
        "count_javascript_https_github_com_1_476b56cd03d7a7b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_476b56cd03d7a7b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_476b56cd03d7a7b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_476b56cd03d7a7b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_476b56cd03d7a7b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_476b56cd03d7a7b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_476b56cd03d7a7b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_476b56cd03d7a7b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_476b56cd03d7a7b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_476b56cd03d7a7b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_476b56cd03d7a7b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_476b56cd03d7a7b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_476b56cd03d7a7b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_476b56cd03d7a7b0)]
    fn native_476b56cd03d7a7b0(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_476b56cd03d7a7b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b8d3e0bec7b7ff0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B8D3E0BEC7B7FF0,
        GROUP_NAME,
        "count_javascript_https_1b8d3e0bec7b7ff0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b8d3e0bec7b7ff0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b8d3e0bec7b7ff0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b8d3e0bec7b7ff0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b8d3e0bec7b7ff0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b8d3e0bec7b7ff0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b8d3e0bec7b7ff0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b8d3e0bec7b7ff0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b8d3e0bec7b7ff0)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b8d3e0bec7b7ff0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b8d3e0bec7b7ff0)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b8d3e0bec7b7ff0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b8d3e0bec7b7ff0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b8d3e0bec7b7ff0)]
    fn native_1b8d3e0bec7b7ff0(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b8d3e0bec7b7ff0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_190128bff8c94a1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_190128BFF8C94A1A,
        GROUP_NAME,
        "count_javascript_next_dist_shared_lib_190128bff8c94a1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_190128bff8c94a1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_190128bff8c94a1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_190128bff8c94a1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_190128bff8c94a1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_190128bff8c94a1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_190128bff8c94a1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_190128bff8c94a1a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_190128bff8c94a1a)]
    #[bench::space_run(args = (8usize), setup = setup_native_190128bff8c94a1a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_190128bff8c94a1a)]
    #[bench::alternating(args = (10usize), setup = setup_native_190128bff8c94a1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_190128bff8c94a1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_190128bff8c94a1a)]
    fn native_190128bff8c94a1a(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_190128bff8c94a1a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e88d1d55ceb78286(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E88D1D55CEB78286,
        GROUP_NAME,
        "count_javascript_next_dist_esm_shared_e88d1d55ceb78286"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e88d1d55ceb78286)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e88d1d55ceb78286)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e88d1d55ceb78286)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e88d1d55ceb78286)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e88d1d55ceb78286)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e88d1d55ceb78286)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e88d1d55ceb78286)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e88d1d55ceb78286)]
    #[bench::space_run(args = (8usize), setup = setup_native_e88d1d55ceb78286)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e88d1d55ceb78286)]
    #[bench::alternating(args = (10usize), setup = setup_native_e88d1d55ceb78286)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e88d1d55ceb78286)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e88d1d55ceb78286)]
    fn native_e88d1d55ceb78286(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e88d1d55ceb78286"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2bfee850e690c125(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2BFEE850E690C125,
        GROUP_NAME,
        "count_javascript_a_b_2bfee850e690c125"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2bfee850e690c125)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2bfee850e690c125)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2bfee850e690c125)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2bfee850e690c125)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2bfee850e690c125)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2bfee850e690c125)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2bfee850e690c125)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2bfee850e690c125)]
    #[bench::space_run(args = (8usize), setup = setup_native_2bfee850e690c125)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2bfee850e690c125)]
    #[bench::alternating(args = (10usize), setup = setup_native_2bfee850e690c125)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2bfee850e690c125)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2bfee850e690c125)]
    fn native_2bfee850e690c125(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2bfee850e690c125"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e095676e31d2c4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E095676E31D2C4A,
        GROUP_NAME,
        "count_javascript_node_modules_2_cache_8e095676e31d2c4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e095676e31d2c4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e095676e31d2c4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e095676e31d2c4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e095676e31d2c4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e095676e31d2c4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e095676e31d2c4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e095676e31d2c4a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e095676e31d2c4a)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e095676e31d2c4a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e095676e31d2c4a)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e095676e31d2c4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e095676e31d2c4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e095676e31d2c4a)]
    fn native_8e095676e31d2c4a(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e095676e31d2c4a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9091c1275c7a143c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9091C1275C7A143C,
        GROUP_NAME,
        "count_javascript_hasownproperty_function_for_9091c1275c7a143c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9091c1275c7a143c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9091c1275c7a143c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9091c1275c7a143c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9091c1275c7a143c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9091c1275c7a143c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9091c1275c7a143c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9091c1275c7a143c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9091c1275c7a143c)]
    #[bench::space_run(args = (8usize), setup = setup_native_9091c1275c7a143c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9091c1275c7a143c)]
    #[bench::alternating(args = (10usize), setup = setup_native_9091c1275c7a143c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9091c1275c7a143c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9091c1275c7a143c)]
    fn native_9091c1275c7a143c(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9091c1275c7a143c"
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
                criterion::BenchmarkId::new(NATIVE_5EC629C2BCD6D490.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ec629c2bcd6d490(regime);
                    bencher.iter(|| native_5ec629c2bcd6d490(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_373805E68018BBE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_373805e68018bbe2(regime);
                    bencher.iter(|| native_373805e68018bbe2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DFEA5D821B080F78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dfea5d821b080f78(regime);
                    bencher.iter(|| native_dfea5d821b080f78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A96BD6C3A8CA0ACB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a96bd6c3a8ca0acb(regime);
                    bencher.iter(|| native_a96bd6c3a8ca0acb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48F19D0BA7490312.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48f19d0ba7490312(regime);
                    bencher.iter(|| native_48f19d0ba7490312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D1189EC5264D5B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d1189ec5264d5b7(regime);
                    bencher.iter(|| native_3d1189ec5264d5b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_616AD8E61C089DB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_616ad8e61c089db8(regime);
                    bencher.iter(|| native_616ad8e61c089db8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_911E687E3077FD13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_911e687e3077fd13(regime);
                    bencher.iter(|| native_911e687e3077fd13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B91E4C0A58C5D2C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b91e4c0a58c5d2c0(regime);
                    bencher.iter(|| native_b91e4c0a58c5d2c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_621E7DB3FFDD34EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_621e7db3ffdd34ee(regime);
                    bencher.iter(|| native_621e7db3ffdd34ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E49E6BC39A1FAC96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e49e6bc39a1fac96(regime);
                    bencher.iter(|| native_e49e6bc39a1fac96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3661E4C7179C5C2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3661e4c7179c5c2d(regime);
                    bencher.iter(|| native_3661e4c7179c5c2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB8021B368A2D9EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb8021b368a2d9ee(regime);
                    bencher.iter(|| native_bb8021b368a2d9ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F1D4F6F5E538E1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f1d4f6f5e538e1f(regime);
                    bencher.iter(|| native_7f1d4f6f5e538e1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B16D3AC1C9F648B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b16d3ac1c9f648b2(regime);
                    bencher.iter(|| native_b16d3ac1c9f648b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47D0ACCFB40D4259.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47d0accfb40d4259(regime);
                    bencher.iter(|| native_47d0accfb40d4259(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_504BF2ED61B2AE1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_504bf2ed61b2ae1b(regime);
                    bencher.iter(|| native_504bf2ed61b2ae1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD5490D6AE52A21A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd5490d6ae52a21a(regime);
                    bencher.iter(|| native_bd5490d6ae52a21a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_476B56CD03D7A7B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_476b56cd03d7a7b0(regime);
                    bencher.iter(|| native_476b56cd03d7a7b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B8D3E0BEC7B7FF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b8d3e0bec7b7ff0(regime);
                    bencher.iter(|| native_1b8d3e0bec7b7ff0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_190128BFF8C94A1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_190128bff8c94a1a(regime);
                    bencher.iter(|| native_190128bff8c94a1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E88D1D55CEB78286.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e88d1d55ceb78286(regime);
                    bencher.iter(|| native_e88d1d55ceb78286(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2BFEE850E690C125.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2bfee850e690c125(regime);
                    bencher.iter(|| native_2bfee850e690c125(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E095676E31D2C4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e095676e31d2c4a(regime);
                    bencher.iter(|| native_8e095676e31d2c4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9091C1275C7A143C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9091c1275c7a143c(regime);
                    bencher.iter(|| native_9091c1275c7a143c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_5EC629C2BCD6D490 , NATIVE_373805E68018BBE2 , NATIVE_DFEA5D821B080F78 , NATIVE_A96BD6C3A8CA0ACB , NATIVE_48F19D0BA7490312 , NATIVE_3D1189EC5264D5B7 , NATIVE_616AD8E61C089DB8 , NATIVE_911E687E3077FD13 , NATIVE_B91E4C0A58C5D2C0 , NATIVE_621E7DB3FFDD34EE , NATIVE_E49E6BC39A1FAC96 , NATIVE_3661E4C7179C5C2D , NATIVE_BB8021B368A2D9EE , NATIVE_7F1D4F6F5E538E1F , NATIVE_B16D3AC1C9F648B2 , NATIVE_47D0ACCFB40D4259 , NATIVE_504BF2ED61B2AE1B , NATIVE_BD5490D6AE52A21A , NATIVE_476B56CD03D7A7B0 , NATIVE_1B8D3E0BEC7B7FF0 , NATIVE_190128BFF8C94A1A , NATIVE_E88D1D55CEB78286 , NATIVE_2BFEE850E690C125 , NATIVE_8E095676E31D2C4A , NATIVE_9091C1275C7A143C] , } , } ,);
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
