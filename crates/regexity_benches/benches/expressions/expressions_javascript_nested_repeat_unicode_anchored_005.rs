//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_nested_repeat_unicode_anchored_005";
regexity::regex!(
    Native0,
    "\\.(woff2?|ttf|otf|eot)(\\?.*)?$",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\.(woff2?|ttf|otf|eot)(\\?.*)?$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\.(png|jpe?g|gif|svg|webp|avif|bmp|ico|tiff?)(\\?.*)?$",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\.(png|jpe?g|gif|svg|webp|avif|bmp|ico|tiff?)(\\?.*)?$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\.(mp3|wav|flac|aac|m4a|ogg|oga)(\\?.*)?$",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\.(mp3|wav|flac|aac|m4a|ogg|oga)(\\?.*)?$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\.(mp4|webm|mkv|mov|m4v|ogv|avi)(\\?.*)?$",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\.(mp4|webm|mkv|mov|m4v|ogv|avi)(\\?.*)?$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "node_modules[\\\\/](@[^\\\\/]+\\/)?[^\\\\/]+[\\\\/]?$",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "node_modules[\\\\/](@[^\\\\/]+\\/)?[^\\\\/]+[\\\\/]?$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\/([\\w\\s~$.-]+\\.\\w+)+$", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\/([\\w\\s~$.-]+\\.\\w+)+$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\/Three(\\.\\w+)?\\.js$", dialect = JavaScript);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\/Three(\\.\\w+)?\\.js$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\.css(\\?.*)?$", dialect = JavaScript);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\.css(\\?.*)?$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\.vtt(\\?.*)?$", dialect = JavaScript);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\.vtt(\\?.*)?$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\.html(\\?.*)?$", dialect = JavaScript);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\.html(\\?.*)?$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\.css(?:\\?.*)?$", dialect = JavaScript);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\.css(?:\\?.*)?$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\.[cm]?tsx?(\\?.*)?$", dialect = JavaScript);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\.[cm]?tsx?(\\?.*)?$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\.[cm]?jsx?(\\?.*)?$", dialect = JavaScript);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\.[cm]?jsx?(\\?.*)?$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\.(?:webmanifest|pdf|txt)(?:\\?.*)?$",
    dialect = JavaScript
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\.(?:webmanifest|pdf|txt)(?:\\?.*)?$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?:(?:(?:const|var)\\s+[^.\\s]+|[^.\\s]+\\.[^.\\s]+\\.[^.\\s]+)\\s*=\\s*|^|\\n)\\(?function\\([^()]*\\)\\s*\\{(?:\\s*\"use strict\";)?",
    dialect = JavaScript
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?:(?:(?:const|var)\\s+[^.\\s]+|[^.\\s]+\\.[^.\\s]+\\.[^.\\s]+)\\s*=\\s*|^|\\n)\\(?function\\([^()]*\\)\\s*\\{(?:\\s*\"use strict\";)?",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?:^|\\s)(?<url>[\\w-]+\\([^)]*\\)|\"[^\"]*\"|'[^']*'|[^,]\\S*[^,])\\s*(?:\\s(?<descriptor>\\w[^,]+))?(?:,|$)",
    dialect = JavaScript
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?:^|\\s)(?<url>[\\w-]+\\([^)]*\\)|\"[^\"]*\"|'[^']*'|[^,]\\S*[^,])\\s*(?:\\s(?<descriptor>\\w[^,]+))?(?:,|$)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^^<\\/?[a-z](?:[\\w.:-]*\\w)?|\\/?>$",
    dialect = JavaScript
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^^<\\/?[a-z](?:[\\w.:-]*\\w)?|\\/?>$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
static ENTRIES: [support::Entry; 17usize] = [
    support::Entry {
        local: 0usize,
        index: 6660usize,
        id: "e9227c1ba08f407f",
        pattern: "\\.(woff2?|ttf|otf|eot)(\\?.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/prefetch/parseResourceHintOptions.js",
        dialect: "javascript",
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
        index: 6657usize,
        id: "0c64dbd749554829",
        pattern: "\\.(png|jpe?g|gif|svg|webp|avif|bmp|ico|tiff?)(\\?.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/prefetch/parseResourceHintOptions.js",
        dialect: "javascript",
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
        index: 6652usize,
        id: "16f817d9a56278ea",
        pattern: "\\.(mp3|wav|flac|aac|m4a|ogg|oga)(\\?.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/prefetch/parseResourceHintOptions.js",
        dialect: "javascript",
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
        index: 6653usize,
        id: "23ce26897d902c76",
        pattern: "\\.(mp4|webm|mkv|mov|m4v|ogv|avi)(\\?.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/prefetch/parseResourceHintOptions.js",
        dialect: "javascript",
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
        index: 13589usize,
        id: "816cb9ad0418325f",
        pattern: "node_modules[\\\\/](@[^\\\\/]+\\/)?[^\\\\/]+[\\\\/]?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/workspaces/libnpmdiff/lib/tarball.js",
        dialect: "javascript",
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
        index: 6802usize,
        id: "5e18915b25a63cea",
        pattern: "\\/([\\w\\s~$.-]+\\.\\w+)+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/withastro/astro/blob/d4894e1cf6e700cdfa1d5864d9cfe2c327bddaf2/packages/integrations/partytown/src/sirv.ts",
        dialect: "javascript",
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
        index: 6838usize,
        id: "c910f64694a8a573",
        pattern: "\\/Three(\\.\\w+)?\\.js$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/utils/changelog.js",
        dialect: "javascript",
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
        index: 6719usize,
        id: "13d588c922949cc9",
        pattern: "\\.css(\\?.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/css/cssMinify.js",
        dialect: "javascript",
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
        index: 6781usize,
        id: "330695a6a970e5c8",
        pattern: "\\.vtt(\\?.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/prefetch/parseResourceHintOptions.js",
        dialect: "javascript",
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
        index: 6730usize,
        id: "c774e02456b8a189",
        pattern: "\\.html(\\?.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/htmlMinify.js",
        dialect: "javascript",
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
        index: 6717usize,
        id: "aeb6e1e9add1570e",
        pattern: "\\.css(?:\\?.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-vite/src/index.ts",
        dialect: "javascript",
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
        index: 6692usize,
        id: "470d372996cce8bf",
        pattern: "\\.[cm]?tsx?(\\?.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/prefetch/parseResourceHintOptions.js",
        dialect: "javascript",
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
        index: 6691usize,
        id: "4e507b7840781a4d",
        pattern: "\\.[cm]?jsx?(\\?.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/prefetch/parseResourceHintOptions.js",
        dialect: "javascript",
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
        index: 6620usize,
        id: "7b29c01776faade4",
        pattern: "\\.(?:webmanifest|pdf|txt)(?:\\?.*)?$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/prefetch/ResourceHintPlugin.js",
        dialect: "javascript",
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
        index: 851usize,
        id: "88efd5967e9bb3c8",
        pattern: "(?:(?:(?:const|var)\\s+[^.\\s]+|[^.\\s]+\\.[^.\\s]+\\.[^.\\s]+)\\s*=\\s*|^|\\n)\\(?function\\([^()]*\\)\\s*\\{(?:\\s*\"use strict\";)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/oxc.ts",
        dialect: "javascript",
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
        index: 1069usize,
        id: "1b956cc6f7638a58",
        pattern: "(?:^|\\s)(?<url>[\\w-]+\\([^)]*\\)|\"[^\"]*\"|'[^']*'|[^,]\\S*[^,])\\s*(?:\\s(?<descriptor>\\w[^,]+))?(?:,|$)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-node/src/urls.ts",
        dialect: "javascript",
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
        index: 12340usize,
        id: "dc81f7c346c9fb19",
        pattern: "^^<\\/?[a-z](?:[\\w.:-]*\\w)?|\\/?>$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/prettify.js",
        dialect: "javascript",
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
];
mod measurements {
    use super::*;
    fn setup_native_e9227c1ba08f407f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9227C1BA08F407F,
        GROUP_NAME,
        "count_javascript_woff2_ttf_otf_eot_e9227c1ba08f407f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9227c1ba08f407f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9227c1ba08f407f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9227c1ba08f407f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9227c1ba08f407f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9227c1ba08f407f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9227c1ba08f407f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9227c1ba08f407f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9227c1ba08f407f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9227c1ba08f407f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9227c1ba08f407f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9227c1ba08f407f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9227c1ba08f407f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9227c1ba08f407f)]
    fn native_e9227c1ba08f407f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9227c1ba08f407f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9227c1ba08f407f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9227C1BA08F407F,
        GROUP_NAME,
        "count_rust_woff2_ttf_otf_eot_e9227c1ba08f407f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9227c1ba08f407f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9227c1ba08f407f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9227c1ba08f407f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9227c1ba08f407f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9227c1ba08f407f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9227c1ba08f407f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9227c1ba08f407f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9227c1ba08f407f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9227c1ba08f407f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9227c1ba08f407f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9227c1ba08f407f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9227c1ba08f407f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9227c1ba08f407f)]
    fn rust_e9227c1ba08f407f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9227c1ba08f407f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9227c1ba08f407f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9227C1BA08F407F,
        GROUP_NAME,
        "count_rust_woff2_ttf_otf_eot_e9227c1ba08f407f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9227c1ba08f407f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9227c1ba08f407f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9227c1ba08f407f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9227c1ba08f407f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9227c1ba08f407f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9227c1ba08f407f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9227c1ba08f407f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9227c1ba08f407f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9227c1ba08f407f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9227c1ba08f407f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9227c1ba08f407f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9227c1ba08f407f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9227c1ba08f407f)]
    fn reference_e9227c1ba08f407f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9227c1ba08f407f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c64dbd749554829(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C64DBD749554829,
        GROUP_NAME,
        "count_javascript_png_jpe_g_gif_0c64dbd749554829"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c64dbd749554829)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c64dbd749554829)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c64dbd749554829)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c64dbd749554829)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c64dbd749554829)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c64dbd749554829)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c64dbd749554829)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c64dbd749554829)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c64dbd749554829)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c64dbd749554829)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c64dbd749554829)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c64dbd749554829)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c64dbd749554829)]
    fn native_0c64dbd749554829(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c64dbd749554829"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c64dbd749554829(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C64DBD749554829,
        GROUP_NAME,
        "count_rust_png_jpe_g_gif_0c64dbd749554829"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c64dbd749554829)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c64dbd749554829)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c64dbd749554829)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c64dbd749554829)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c64dbd749554829)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c64dbd749554829)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c64dbd749554829)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c64dbd749554829)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c64dbd749554829)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c64dbd749554829)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c64dbd749554829)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c64dbd749554829)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c64dbd749554829)]
    fn rust_0c64dbd749554829(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c64dbd749554829"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c64dbd749554829(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C64DBD749554829,
        GROUP_NAME,
        "count_rust_png_jpe_g_gif_0c64dbd749554829"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c64dbd749554829)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c64dbd749554829)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c64dbd749554829)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c64dbd749554829)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c64dbd749554829)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c64dbd749554829)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c64dbd749554829)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c64dbd749554829)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c64dbd749554829)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c64dbd749554829)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c64dbd749554829)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c64dbd749554829)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c64dbd749554829)]
    fn reference_0c64dbd749554829(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c64dbd749554829"
        );
        std::hint::black_box(result)
    }
    fn setup_native_16f817d9a56278ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_16F817D9A56278EA,
        GROUP_NAME,
        "count_javascript_mp3_wav_flac_aac_16f817d9a56278ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_16f817d9a56278ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_16f817d9a56278ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_16f817d9a56278ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_16f817d9a56278ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_16f817d9a56278ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_16f817d9a56278ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_16f817d9a56278ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_16f817d9a56278ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_16f817d9a56278ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_16f817d9a56278ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_16f817d9a56278ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_16f817d9a56278ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_16f817d9a56278ea)]
    fn native_16f817d9a56278ea(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_16f817d9a56278ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16f817d9a56278ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16F817D9A56278EA,
        GROUP_NAME,
        "count_rust_mp3_wav_flac_aac_16f817d9a56278ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16f817d9a56278ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16f817d9a56278ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16f817d9a56278ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16f817d9a56278ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16f817d9a56278ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16f817d9a56278ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16f817d9a56278ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16f817d9a56278ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16f817d9a56278ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16f817d9a56278ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16f817d9a56278ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16f817d9a56278ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16f817d9a56278ea)]
    fn rust_16f817d9a56278ea(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16f817d9a56278ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16f817d9a56278ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16F817D9A56278EA,
        GROUP_NAME,
        "count_rust_mp3_wav_flac_aac_16f817d9a56278ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16f817d9a56278ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16f817d9a56278ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16f817d9a56278ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16f817d9a56278ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16f817d9a56278ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16f817d9a56278ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16f817d9a56278ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16f817d9a56278ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16f817d9a56278ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16f817d9a56278ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16f817d9a56278ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16f817d9a56278ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16f817d9a56278ea)]
    fn reference_16f817d9a56278ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16f817d9a56278ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_23ce26897d902c76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_23CE26897D902C76,
        GROUP_NAME,
        "count_javascript_mp4_webm_mkv_mov_23ce26897d902c76"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_23ce26897d902c76)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_23ce26897d902c76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_23ce26897d902c76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_23ce26897d902c76)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_23ce26897d902c76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_23ce26897d902c76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_23ce26897d902c76)]
    #[bench::zero_run(args = (7usize), setup = setup_native_23ce26897d902c76)]
    #[bench::space_run(args = (8usize), setup = setup_native_23ce26897d902c76)]
    #[bench::newline_run(args = (9usize), setup = setup_native_23ce26897d902c76)]
    #[bench::alternating(args = (10usize), setup = setup_native_23ce26897d902c76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_23ce26897d902c76)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_23ce26897d902c76)]
    fn native_23ce26897d902c76(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_23ce26897d902c76"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23ce26897d902c76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23CE26897D902C76,
        GROUP_NAME,
        "count_rust_mp4_webm_mkv_mov_23ce26897d902c76"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23ce26897d902c76)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23ce26897d902c76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23ce26897d902c76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23ce26897d902c76)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23ce26897d902c76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23ce26897d902c76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23ce26897d902c76)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23ce26897d902c76)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23ce26897d902c76)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23ce26897d902c76)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23ce26897d902c76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23ce26897d902c76)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23ce26897d902c76)]
    fn rust_23ce26897d902c76(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23ce26897d902c76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23ce26897d902c76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23CE26897D902C76,
        GROUP_NAME,
        "count_rust_mp4_webm_mkv_mov_23ce26897d902c76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23ce26897d902c76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23ce26897d902c76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23ce26897d902c76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23ce26897d902c76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23ce26897d902c76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23ce26897d902c76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23ce26897d902c76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23ce26897d902c76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23ce26897d902c76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23ce26897d902c76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23ce26897d902c76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23ce26897d902c76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23ce26897d902c76)]
    fn reference_23ce26897d902c76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23ce26897d902c76"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_816cb9ad0418325f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_816CB9AD0418325F,
        GROUP_NAME,
        "count_rust_node_modules_816cb9ad0418325f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_816cb9ad0418325f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_816cb9ad0418325f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_816cb9ad0418325f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_816cb9ad0418325f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_816cb9ad0418325f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_816cb9ad0418325f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_816cb9ad0418325f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_816cb9ad0418325f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_816cb9ad0418325f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_816cb9ad0418325f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_816cb9ad0418325f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_816cb9ad0418325f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_816cb9ad0418325f)]
    fn rust_816cb9ad0418325f(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_816cb9ad0418325f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_816cb9ad0418325f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_816CB9AD0418325F,
        GROUP_NAME,
        "count_rust_node_modules_816cb9ad0418325f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_816cb9ad0418325f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_816cb9ad0418325f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_816cb9ad0418325f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_816cb9ad0418325f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_816cb9ad0418325f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_816cb9ad0418325f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_816cb9ad0418325f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_816cb9ad0418325f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_816cb9ad0418325f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_816cb9ad0418325f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_816cb9ad0418325f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_816cb9ad0418325f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_816cb9ad0418325f)]
    fn reference_816cb9ad0418325f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_816cb9ad0418325f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e18915b25a63cea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E18915B25A63CEA,
        GROUP_NAME,
        "count_javascript_w_s_w_5e18915b25a63cea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e18915b25a63cea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e18915b25a63cea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e18915b25a63cea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e18915b25a63cea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e18915b25a63cea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e18915b25a63cea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e18915b25a63cea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e18915b25a63cea)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e18915b25a63cea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e18915b25a63cea)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e18915b25a63cea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e18915b25a63cea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e18915b25a63cea)]
    fn native_5e18915b25a63cea(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e18915b25a63cea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e18915b25a63cea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5E18915B25A63CEA, GROUP_NAME, "count_rust_w_s_w_5e18915b25a63cea")]
    #[bench::empty(args = (0usize), setup = setup_rust_5e18915b25a63cea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e18915b25a63cea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e18915b25a63cea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e18915b25a63cea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e18915b25a63cea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e18915b25a63cea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e18915b25a63cea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e18915b25a63cea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e18915b25a63cea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e18915b25a63cea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e18915b25a63cea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e18915b25a63cea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e18915b25a63cea)]
    fn rust_5e18915b25a63cea(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e18915b25a63cea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e18915b25a63cea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E18915B25A63CEA,
        GROUP_NAME,
        "count_rust_w_s_w_5e18915b25a63cea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e18915b25a63cea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e18915b25a63cea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e18915b25a63cea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e18915b25a63cea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e18915b25a63cea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e18915b25a63cea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e18915b25a63cea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e18915b25a63cea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e18915b25a63cea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e18915b25a63cea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e18915b25a63cea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e18915b25a63cea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e18915b25a63cea)]
    fn reference_5e18915b25a63cea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e18915b25a63cea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c910f64694a8a573(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C910F64694A8A573,
        GROUP_NAME,
        "count_javascript_three_w_js_c910f64694a8a573"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c910f64694a8a573)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c910f64694a8a573)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c910f64694a8a573)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c910f64694a8a573)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c910f64694a8a573)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c910f64694a8a573)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c910f64694a8a573)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c910f64694a8a573)]
    #[bench::space_run(args = (8usize), setup = setup_native_c910f64694a8a573)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c910f64694a8a573)]
    #[bench::alternating(args = (10usize), setup = setup_native_c910f64694a8a573)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c910f64694a8a573)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c910f64694a8a573)]
    fn native_c910f64694a8a573(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c910f64694a8a573"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c910f64694a8a573(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C910F64694A8A573,
        GROUP_NAME,
        "count_rust_three_w_js_c910f64694a8a573"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c910f64694a8a573)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c910f64694a8a573)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c910f64694a8a573)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c910f64694a8a573)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c910f64694a8a573)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c910f64694a8a573)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c910f64694a8a573)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c910f64694a8a573)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c910f64694a8a573)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c910f64694a8a573)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c910f64694a8a573)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c910f64694a8a573)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c910f64694a8a573)]
    fn rust_c910f64694a8a573(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c910f64694a8a573"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c910f64694a8a573(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C910F64694A8A573,
        GROUP_NAME,
        "count_rust_three_w_js_c910f64694a8a573"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c910f64694a8a573)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c910f64694a8a573)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c910f64694a8a573)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c910f64694a8a573)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c910f64694a8a573)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c910f64694a8a573)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c910f64694a8a573)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c910f64694a8a573)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c910f64694a8a573)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c910f64694a8a573)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c910f64694a8a573)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c910f64694a8a573)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c910f64694a8a573)]
    fn reference_c910f64694a8a573(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c910f64694a8a573"
        );
        std::hint::black_box(result)
    }
    fn setup_native_13d588c922949cc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_13D588C922949CC9,
        GROUP_NAME,
        "count_javascript_css_13d588c922949cc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_13d588c922949cc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_13d588c922949cc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_13d588c922949cc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_13d588c922949cc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_13d588c922949cc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_13d588c922949cc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_13d588c922949cc9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_13d588c922949cc9)]
    #[bench::space_run(args = (8usize), setup = setup_native_13d588c922949cc9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_13d588c922949cc9)]
    #[bench::alternating(args = (10usize), setup = setup_native_13d588c922949cc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_13d588c922949cc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_13d588c922949cc9)]
    fn native_13d588c922949cc9(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_13d588c922949cc9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_13d588c922949cc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_13D588C922949CC9, GROUP_NAME, "count_rust_css_13d588c922949cc9")]
    #[bench::empty(args = (0usize), setup = setup_rust_13d588c922949cc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_13d588c922949cc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_13d588c922949cc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_13d588c922949cc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_13d588c922949cc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_13d588c922949cc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_13d588c922949cc9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_13d588c922949cc9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_13d588c922949cc9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_13d588c922949cc9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_13d588c922949cc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_13d588c922949cc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_13d588c922949cc9)]
    fn rust_13d588c922949cc9(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_13d588c922949cc9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_13d588c922949cc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_13D588C922949CC9,
        GROUP_NAME,
        "count_rust_css_13d588c922949cc9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_13d588c922949cc9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_13d588c922949cc9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_13d588c922949cc9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_13d588c922949cc9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_13d588c922949cc9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_13d588c922949cc9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_13d588c922949cc9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_13d588c922949cc9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_13d588c922949cc9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_13d588c922949cc9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_13d588c922949cc9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_13d588c922949cc9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_13d588c922949cc9)]
    fn reference_13d588c922949cc9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_13d588c922949cc9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_330695a6a970e5c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_330695A6A970E5C8,
        GROUP_NAME,
        "count_javascript_vtt_330695a6a970e5c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_330695a6a970e5c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_330695a6a970e5c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_330695a6a970e5c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_330695a6a970e5c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_330695a6a970e5c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_330695a6a970e5c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_330695a6a970e5c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_330695a6a970e5c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_330695a6a970e5c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_330695a6a970e5c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_330695a6a970e5c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_330695a6a970e5c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_330695a6a970e5c8)]
    fn native_330695a6a970e5c8(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_330695a6a970e5c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_330695a6a970e5c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_330695A6A970E5C8, GROUP_NAME, "count_rust_vtt_330695a6a970e5c8")]
    #[bench::empty(args = (0usize), setup = setup_rust_330695a6a970e5c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_330695a6a970e5c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_330695a6a970e5c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_330695a6a970e5c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_330695a6a970e5c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_330695a6a970e5c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_330695a6a970e5c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_330695a6a970e5c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_330695a6a970e5c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_330695a6a970e5c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_330695a6a970e5c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_330695a6a970e5c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_330695a6a970e5c8)]
    fn rust_330695a6a970e5c8(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_330695a6a970e5c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_330695a6a970e5c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_330695A6A970E5C8,
        GROUP_NAME,
        "count_rust_vtt_330695a6a970e5c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_330695a6a970e5c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_330695a6a970e5c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_330695a6a970e5c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_330695a6a970e5c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_330695a6a970e5c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_330695a6a970e5c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_330695a6a970e5c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_330695a6a970e5c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_330695a6a970e5c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_330695a6a970e5c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_330695a6a970e5c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_330695a6a970e5c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_330695a6a970e5c8)]
    fn reference_330695a6a970e5c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_330695a6a970e5c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c774e02456b8a189(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C774E02456B8A189,
        GROUP_NAME,
        "count_javascript_html_c774e02456b8a189"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c774e02456b8a189)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c774e02456b8a189)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c774e02456b8a189)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c774e02456b8a189)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c774e02456b8a189)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c774e02456b8a189)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c774e02456b8a189)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c774e02456b8a189)]
    #[bench::space_run(args = (8usize), setup = setup_native_c774e02456b8a189)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c774e02456b8a189)]
    #[bench::alternating(args = (10usize), setup = setup_native_c774e02456b8a189)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c774e02456b8a189)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c774e02456b8a189)]
    fn native_c774e02456b8a189(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c774e02456b8a189"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c774e02456b8a189(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C774E02456B8A189, GROUP_NAME, "count_rust_html_c774e02456b8a189")]
    #[bench::empty(args = (0usize), setup = setup_rust_c774e02456b8a189)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c774e02456b8a189)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c774e02456b8a189)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c774e02456b8a189)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c774e02456b8a189)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c774e02456b8a189)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c774e02456b8a189)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c774e02456b8a189)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c774e02456b8a189)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c774e02456b8a189)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c774e02456b8a189)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c774e02456b8a189)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c774e02456b8a189)]
    fn rust_c774e02456b8a189(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c774e02456b8a189"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c774e02456b8a189(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C774E02456B8A189,
        GROUP_NAME,
        "count_rust_html_c774e02456b8a189"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c774e02456b8a189)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c774e02456b8a189)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c774e02456b8a189)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c774e02456b8a189)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c774e02456b8a189)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c774e02456b8a189)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c774e02456b8a189)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c774e02456b8a189)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c774e02456b8a189)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c774e02456b8a189)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c774e02456b8a189)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c774e02456b8a189)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c774e02456b8a189)]
    fn reference_c774e02456b8a189(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c774e02456b8a189"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aeb6e1e9add1570e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AEB6E1E9ADD1570E,
        GROUP_NAME,
        "count_javascript_css_aeb6e1e9add1570e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aeb6e1e9add1570e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aeb6e1e9add1570e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aeb6e1e9add1570e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aeb6e1e9add1570e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aeb6e1e9add1570e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aeb6e1e9add1570e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aeb6e1e9add1570e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aeb6e1e9add1570e)]
    #[bench::space_run(args = (8usize), setup = setup_native_aeb6e1e9add1570e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aeb6e1e9add1570e)]
    #[bench::alternating(args = (10usize), setup = setup_native_aeb6e1e9add1570e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aeb6e1e9add1570e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aeb6e1e9add1570e)]
    fn native_aeb6e1e9add1570e(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aeb6e1e9add1570e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aeb6e1e9add1570e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AEB6E1E9ADD1570E, GROUP_NAME, "count_rust_css_aeb6e1e9add1570e")]
    #[bench::empty(args = (0usize), setup = setup_rust_aeb6e1e9add1570e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aeb6e1e9add1570e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aeb6e1e9add1570e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aeb6e1e9add1570e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aeb6e1e9add1570e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aeb6e1e9add1570e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aeb6e1e9add1570e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aeb6e1e9add1570e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aeb6e1e9add1570e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aeb6e1e9add1570e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aeb6e1e9add1570e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aeb6e1e9add1570e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aeb6e1e9add1570e)]
    fn rust_aeb6e1e9add1570e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aeb6e1e9add1570e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aeb6e1e9add1570e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AEB6E1E9ADD1570E,
        GROUP_NAME,
        "count_rust_css_aeb6e1e9add1570e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aeb6e1e9add1570e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aeb6e1e9add1570e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aeb6e1e9add1570e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aeb6e1e9add1570e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aeb6e1e9add1570e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aeb6e1e9add1570e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aeb6e1e9add1570e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aeb6e1e9add1570e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aeb6e1e9add1570e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aeb6e1e9add1570e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aeb6e1e9add1570e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aeb6e1e9add1570e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aeb6e1e9add1570e)]
    fn reference_aeb6e1e9add1570e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aeb6e1e9add1570e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_470d372996cce8bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_470D372996CCE8BF,
        GROUP_NAME,
        "count_javascript_cm_tsx_470d372996cce8bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_470d372996cce8bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_470d372996cce8bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_470d372996cce8bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_470d372996cce8bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_470d372996cce8bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_470d372996cce8bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_470d372996cce8bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_470d372996cce8bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_470d372996cce8bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_470d372996cce8bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_470d372996cce8bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_470d372996cce8bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_470d372996cce8bf)]
    fn native_470d372996cce8bf(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_470d372996cce8bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_470d372996cce8bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_470D372996CCE8BF,
        GROUP_NAME,
        "count_rust_cm_tsx_470d372996cce8bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_470d372996cce8bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_470d372996cce8bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_470d372996cce8bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_470d372996cce8bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_470d372996cce8bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_470d372996cce8bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_470d372996cce8bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_470d372996cce8bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_470d372996cce8bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_470d372996cce8bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_470d372996cce8bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_470d372996cce8bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_470d372996cce8bf)]
    fn rust_470d372996cce8bf(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_470d372996cce8bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_470d372996cce8bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_470D372996CCE8BF,
        GROUP_NAME,
        "count_rust_cm_tsx_470d372996cce8bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_470d372996cce8bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_470d372996cce8bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_470d372996cce8bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_470d372996cce8bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_470d372996cce8bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_470d372996cce8bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_470d372996cce8bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_470d372996cce8bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_470d372996cce8bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_470d372996cce8bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_470d372996cce8bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_470d372996cce8bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_470d372996cce8bf)]
    fn reference_470d372996cce8bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_470d372996cce8bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e507b7840781a4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E507B7840781A4D,
        GROUP_NAME,
        "count_javascript_cm_jsx_4e507b7840781a4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e507b7840781a4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e507b7840781a4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e507b7840781a4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e507b7840781a4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e507b7840781a4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e507b7840781a4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e507b7840781a4d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e507b7840781a4d)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e507b7840781a4d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e507b7840781a4d)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e507b7840781a4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e507b7840781a4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e507b7840781a4d)]
    fn native_4e507b7840781a4d(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e507b7840781a4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e507b7840781a4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E507B7840781A4D,
        GROUP_NAME,
        "count_rust_cm_jsx_4e507b7840781a4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e507b7840781a4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e507b7840781a4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e507b7840781a4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e507b7840781a4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e507b7840781a4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e507b7840781a4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e507b7840781a4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e507b7840781a4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e507b7840781a4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e507b7840781a4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e507b7840781a4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e507b7840781a4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e507b7840781a4d)]
    fn rust_4e507b7840781a4d(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e507b7840781a4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e507b7840781a4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E507B7840781A4D,
        GROUP_NAME,
        "count_rust_cm_jsx_4e507b7840781a4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e507b7840781a4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e507b7840781a4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e507b7840781a4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e507b7840781a4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e507b7840781a4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e507b7840781a4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e507b7840781a4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e507b7840781a4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e507b7840781a4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e507b7840781a4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e507b7840781a4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e507b7840781a4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e507b7840781a4d)]
    fn reference_4e507b7840781a4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e507b7840781a4d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b29c01776faade4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B29C01776FAADE4,
        GROUP_NAME,
        "count_javascript_webmanifest_pdf_txt_7b29c01776faade4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b29c01776faade4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b29c01776faade4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b29c01776faade4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b29c01776faade4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b29c01776faade4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b29c01776faade4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b29c01776faade4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b29c01776faade4)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b29c01776faade4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b29c01776faade4)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b29c01776faade4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b29c01776faade4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b29c01776faade4)]
    fn native_7b29c01776faade4(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b29c01776faade4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b29c01776faade4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B29C01776FAADE4,
        GROUP_NAME,
        "count_rust_webmanifest_pdf_txt_7b29c01776faade4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b29c01776faade4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b29c01776faade4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b29c01776faade4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b29c01776faade4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b29c01776faade4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b29c01776faade4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b29c01776faade4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b29c01776faade4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b29c01776faade4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b29c01776faade4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b29c01776faade4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b29c01776faade4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b29c01776faade4)]
    fn rust_7b29c01776faade4(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b29c01776faade4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b29c01776faade4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B29C01776FAADE4,
        GROUP_NAME,
        "count_rust_webmanifest_pdf_txt_7b29c01776faade4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b29c01776faade4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b29c01776faade4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b29c01776faade4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b29c01776faade4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b29c01776faade4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b29c01776faade4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b29c01776faade4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b29c01776faade4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b29c01776faade4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b29c01776faade4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b29c01776faade4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b29c01776faade4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b29c01776faade4)]
    fn reference_7b29c01776faade4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b29c01776faade4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_88efd5967e9bb3c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_88EFD5967E9BB3C8,
        GROUP_NAME,
        "count_javascript_const_var_s_s_88efd5967e9bb3c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_88efd5967e9bb3c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_88efd5967e9bb3c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_88efd5967e9bb3c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_88efd5967e9bb3c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_88efd5967e9bb3c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_88efd5967e9bb3c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_88efd5967e9bb3c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_88efd5967e9bb3c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_88efd5967e9bb3c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_88efd5967e9bb3c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_88efd5967e9bb3c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_88efd5967e9bb3c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_88efd5967e9bb3c8)]
    fn native_88efd5967e9bb3c8(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_88efd5967e9bb3c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88efd5967e9bb3c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88EFD5967E9BB3C8,
        GROUP_NAME,
        "count_rust_const_var_s_s_88efd5967e9bb3c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88efd5967e9bb3c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88efd5967e9bb3c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88efd5967e9bb3c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88efd5967e9bb3c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88efd5967e9bb3c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88efd5967e9bb3c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88efd5967e9bb3c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88efd5967e9bb3c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88efd5967e9bb3c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88efd5967e9bb3c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88efd5967e9bb3c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88efd5967e9bb3c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88efd5967e9bb3c8)]
    fn rust_88efd5967e9bb3c8(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88efd5967e9bb3c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88efd5967e9bb3c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88EFD5967E9BB3C8,
        GROUP_NAME,
        "count_rust_const_var_s_s_88efd5967e9bb3c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88efd5967e9bb3c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88efd5967e9bb3c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88efd5967e9bb3c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88efd5967e9bb3c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88efd5967e9bb3c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88efd5967e9bb3c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88efd5967e9bb3c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88efd5967e9bb3c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88efd5967e9bb3c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88efd5967e9bb3c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88efd5967e9bb3c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88efd5967e9bb3c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88efd5967e9bb3c8)]
    fn reference_88efd5967e9bb3c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88efd5967e9bb3c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b956cc6f7638a58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B956CC6F7638A58,
        GROUP_NAME,
        "count_javascript_s_url_w_s_1b956cc6f7638a58"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b956cc6f7638a58)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b956cc6f7638a58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b956cc6f7638a58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b956cc6f7638a58)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b956cc6f7638a58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b956cc6f7638a58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b956cc6f7638a58)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b956cc6f7638a58)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b956cc6f7638a58)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b956cc6f7638a58)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b956cc6f7638a58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b956cc6f7638a58)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b956cc6f7638a58)]
    fn native_1b956cc6f7638a58(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b956cc6f7638a58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b956cc6f7638a58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B956CC6F7638A58,
        GROUP_NAME,
        "count_rust_s_url_w_s_1b956cc6f7638a58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b956cc6f7638a58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b956cc6f7638a58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b956cc6f7638a58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b956cc6f7638a58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b956cc6f7638a58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b956cc6f7638a58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b956cc6f7638a58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b956cc6f7638a58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b956cc6f7638a58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b956cc6f7638a58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b956cc6f7638a58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b956cc6f7638a58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b956cc6f7638a58)]
    fn rust_1b956cc6f7638a58(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b956cc6f7638a58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b956cc6f7638a58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B956CC6F7638A58,
        GROUP_NAME,
        "count_rust_s_url_w_s_1b956cc6f7638a58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b956cc6f7638a58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b956cc6f7638a58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b956cc6f7638a58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b956cc6f7638a58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b956cc6f7638a58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b956cc6f7638a58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b956cc6f7638a58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b956cc6f7638a58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b956cc6f7638a58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b956cc6f7638a58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b956cc6f7638a58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b956cc6f7638a58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b956cc6f7638a58)]
    fn reference_1b956cc6f7638a58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b956cc6f7638a58"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc81f7c346c9fb19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC81F7C346C9FB19,
        GROUP_NAME,
        "count_javascript_a_z_w_w_dc81f7c346c9fb19"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc81f7c346c9fb19)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc81f7c346c9fb19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc81f7c346c9fb19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc81f7c346c9fb19)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc81f7c346c9fb19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc81f7c346c9fb19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc81f7c346c9fb19)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc81f7c346c9fb19)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc81f7c346c9fb19)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc81f7c346c9fb19)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc81f7c346c9fb19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc81f7c346c9fb19)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc81f7c346c9fb19)]
    fn native_dc81f7c346c9fb19(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc81f7c346c9fb19"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc81f7c346c9fb19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC81F7C346C9FB19,
        GROUP_NAME,
        "count_rust_a_z_w_w_dc81f7c346c9fb19"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc81f7c346c9fb19)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc81f7c346c9fb19)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc81f7c346c9fb19)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc81f7c346c9fb19)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc81f7c346c9fb19)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc81f7c346c9fb19)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc81f7c346c9fb19)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc81f7c346c9fb19)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc81f7c346c9fb19)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc81f7c346c9fb19)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc81f7c346c9fb19)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc81f7c346c9fb19)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc81f7c346c9fb19)]
    fn rust_dc81f7c346c9fb19(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc81f7c346c9fb19"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc81f7c346c9fb19(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC81F7C346C9FB19,
        GROUP_NAME,
        "count_rust_a_z_w_w_dc81f7c346c9fb19"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc81f7c346c9fb19)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc81f7c346c9fb19)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc81f7c346c9fb19)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc81f7c346c9fb19)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc81f7c346c9fb19)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc81f7c346c9fb19)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc81f7c346c9fb19)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc81f7c346c9fb19)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc81f7c346c9fb19)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc81f7c346c9fb19)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc81f7c346c9fb19)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc81f7c346c9fb19)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc81f7c346c9fb19)]
    fn reference_dc81f7c346c9fb19(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc81f7c346c9fb19"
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
                criterion::BenchmarkId::new(NATIVE_E9227C1BA08F407F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9227c1ba08f407f(regime);
                    bencher.iter(|| native_e9227c1ba08f407f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9227C1BA08F407F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9227c1ba08f407f(regime);
                    bencher.iter(|| rust_e9227c1ba08f407f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9227C1BA08F407F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9227c1ba08f407f(regime);
                    bencher.iter(|| reference_e9227c1ba08f407f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C64DBD749554829.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c64dbd749554829(regime);
                    bencher.iter(|| native_0c64dbd749554829(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C64DBD749554829.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c64dbd749554829(regime);
                    bencher.iter(|| rust_0c64dbd749554829(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C64DBD749554829.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c64dbd749554829(regime);
                    bencher.iter(|| reference_0c64dbd749554829(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_16F817D9A56278EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_16f817d9a56278ea(regime);
                    bencher.iter(|| native_16f817d9a56278ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16F817D9A56278EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16f817d9a56278ea(regime);
                    bencher.iter(|| rust_16f817d9a56278ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16F817D9A56278EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16f817d9a56278ea(regime);
                    bencher.iter(|| reference_16f817d9a56278ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_23CE26897D902C76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_23ce26897d902c76(regime);
                    bencher.iter(|| native_23ce26897d902c76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23CE26897D902C76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23ce26897d902c76(regime);
                    bencher.iter(|| rust_23ce26897d902c76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23CE26897D902C76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23ce26897d902c76(regime);
                    bencher.iter(|| reference_23ce26897d902c76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_816CB9AD0418325F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_816cb9ad0418325f(regime);
                    bencher.iter(|| rust_816cb9ad0418325f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_816CB9AD0418325F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_816cb9ad0418325f(regime);
                    bencher.iter(|| reference_816cb9ad0418325f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E18915B25A63CEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e18915b25a63cea(regime);
                    bencher.iter(|| native_5e18915b25a63cea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E18915B25A63CEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e18915b25a63cea(regime);
                    bencher.iter(|| rust_5e18915b25a63cea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E18915B25A63CEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e18915b25a63cea(regime);
                    bencher.iter(|| reference_5e18915b25a63cea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C910F64694A8A573.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c910f64694a8a573(regime);
                    bencher.iter(|| native_c910f64694a8a573(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C910F64694A8A573.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c910f64694a8a573(regime);
                    bencher.iter(|| rust_c910f64694a8a573(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C910F64694A8A573.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c910f64694a8a573(regime);
                    bencher.iter(|| reference_c910f64694a8a573(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_13D588C922949CC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_13d588c922949cc9(regime);
                    bencher.iter(|| native_13d588c922949cc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_13D588C922949CC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_13d588c922949cc9(regime);
                    bencher.iter(|| rust_13d588c922949cc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_13D588C922949CC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_13d588c922949cc9(regime);
                    bencher.iter(|| reference_13d588c922949cc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_330695A6A970E5C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_330695a6a970e5c8(regime);
                    bencher.iter(|| native_330695a6a970e5c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_330695A6A970E5C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_330695a6a970e5c8(regime);
                    bencher.iter(|| rust_330695a6a970e5c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_330695A6A970E5C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_330695a6a970e5c8(regime);
                    bencher.iter(|| reference_330695a6a970e5c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C774E02456B8A189.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c774e02456b8a189(regime);
                    bencher.iter(|| native_c774e02456b8a189(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C774E02456B8A189.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c774e02456b8a189(regime);
                    bencher.iter(|| rust_c774e02456b8a189(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C774E02456B8A189.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c774e02456b8a189(regime);
                    bencher.iter(|| reference_c774e02456b8a189(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AEB6E1E9ADD1570E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aeb6e1e9add1570e(regime);
                    bencher.iter(|| native_aeb6e1e9add1570e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AEB6E1E9ADD1570E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aeb6e1e9add1570e(regime);
                    bencher.iter(|| rust_aeb6e1e9add1570e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AEB6E1E9ADD1570E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aeb6e1e9add1570e(regime);
                    bencher.iter(|| reference_aeb6e1e9add1570e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_470D372996CCE8BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_470d372996cce8bf(regime);
                    bencher.iter(|| native_470d372996cce8bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_470D372996CCE8BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_470d372996cce8bf(regime);
                    bencher.iter(|| rust_470d372996cce8bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_470D372996CCE8BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_470d372996cce8bf(regime);
                    bencher.iter(|| reference_470d372996cce8bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E507B7840781A4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e507b7840781a4d(regime);
                    bencher.iter(|| native_4e507b7840781a4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E507B7840781A4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e507b7840781a4d(regime);
                    bencher.iter(|| rust_4e507b7840781a4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E507B7840781A4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e507b7840781a4d(regime);
                    bencher.iter(|| reference_4e507b7840781a4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B29C01776FAADE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b29c01776faade4(regime);
                    bencher.iter(|| native_7b29c01776faade4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B29C01776FAADE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b29c01776faade4(regime);
                    bencher.iter(|| rust_7b29c01776faade4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B29C01776FAADE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b29c01776faade4(regime);
                    bencher.iter(|| reference_7b29c01776faade4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_88EFD5967E9BB3C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_88efd5967e9bb3c8(regime);
                    bencher.iter(|| native_88efd5967e9bb3c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88EFD5967E9BB3C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88efd5967e9bb3c8(regime);
                    bencher.iter(|| rust_88efd5967e9bb3c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88EFD5967E9BB3C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88efd5967e9bb3c8(regime);
                    bencher.iter(|| reference_88efd5967e9bb3c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B956CC6F7638A58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b956cc6f7638a58(regime);
                    bencher.iter(|| native_1b956cc6f7638a58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B956CC6F7638A58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b956cc6f7638a58(regime);
                    bencher.iter(|| rust_1b956cc6f7638a58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B956CC6F7638A58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b956cc6f7638a58(regime);
                    bencher.iter(|| reference_1b956cc6f7638a58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC81F7C346C9FB19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc81f7c346c9fb19(regime);
                    bencher.iter(|| native_dc81f7c346c9fb19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC81F7C346C9FB19.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc81f7c346c9fb19(regime);
                    bencher.iter(|| rust_dc81f7c346c9fb19(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC81F7C346C9FB19.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc81f7c346c9fb19(regime);
                    bencher.iter(|| reference_dc81f7c346c9fb19(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E9227C1BA08F407F , RUST_E9227C1BA08F407F , REFERENCE_E9227C1BA08F407F , NATIVE_0C64DBD749554829 , RUST_0C64DBD749554829 , REFERENCE_0C64DBD749554829 , NATIVE_16F817D9A56278EA , RUST_16F817D9A56278EA , REFERENCE_16F817D9A56278EA , NATIVE_23CE26897D902C76 , RUST_23CE26897D902C76 , REFERENCE_23CE26897D902C76 , RUST_816CB9AD0418325F , REFERENCE_816CB9AD0418325F , NATIVE_5E18915B25A63CEA , RUST_5E18915B25A63CEA , REFERENCE_5E18915B25A63CEA , NATIVE_C910F64694A8A573 , RUST_C910F64694A8A573 , REFERENCE_C910F64694A8A573 , NATIVE_13D588C922949CC9 , RUST_13D588C922949CC9 , REFERENCE_13D588C922949CC9 , NATIVE_330695A6A970E5C8 , RUST_330695A6A970E5C8 , REFERENCE_330695A6A970E5C8 , NATIVE_C774E02456B8A189 , RUST_C774E02456B8A189 , REFERENCE_C774E02456B8A189 , NATIVE_AEB6E1E9ADD1570E , RUST_AEB6E1E9ADD1570E , REFERENCE_AEB6E1E9ADD1570E , NATIVE_470D372996CCE8BF , RUST_470D372996CCE8BF , REFERENCE_470D372996CCE8BF , NATIVE_4E507B7840781A4D , RUST_4E507B7840781A4D , REFERENCE_4E507B7840781A4D , NATIVE_7B29C01776FAADE4 , RUST_7B29C01776FAADE4 , REFERENCE_7B29C01776FAADE4 , NATIVE_88EFD5967E9BB3C8 , RUST_88EFD5967E9BB3C8 , REFERENCE_88EFD5967E9BB3C8 , NATIVE_1B956CC6F7638A58 , RUST_1B956CC6F7638A58 , REFERENCE_1B956CC6F7638A58 , NATIVE_DC81F7C346C9FB19 , RUST_DC81F7C346C9FB19 , REFERENCE_DC81F7C346C9FB19] , } , } ,);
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
