//! Tests for the per-pattern emitter entry points.
//!
//! Pins the exact return values of these helpers; see the module doc on the
//! parent for why the differential corpus cannot.

use std::collections::HashMap;

use crate::ast::{AnchorKind, BoundaryKind, INFINITE, LoopKind, Node, SingleUnit};
use crate::dfa::compile;
use crate::emit::plan::RequiredLiteralSet;
use crate::emit::*;
use crate::parser::parse;
use crate::reduce::reduce;
use crate::regex_options::RegexOptions;

use super::support::*;

fn pure_set_parts(node: &Node) -> Option<(Vec<String>, bool)> {
    as_pure_literal_set(node).map(RequiredLiteralSet::into_parts)
}

#[test]
fn exact_literal_count_reuses_the_initial_probe_position() {
    for pattern in ["az", "aza", "abracadabra"] {
        let out = crate::RegexBuilder::new("InitialProbe", pattern)
            .build()
            .unwrap()
            .to_string();
        assert!(out.contains("find_byte_set"), "{out}");
        assert!(out.contains("found . saturating_sub"), "{out}");
        assert!(!out.contains("contains_byte"), "{out}");
    }
}

#[test]
fn ascii_pair_count_uses_compile_time_tables() {
    let out = crate::RegexBuilder::new("Pairs", "ab|cd|ef|gh")
        .build()
        .unwrap()
        .to_string();
    assert!(out.contains("const PAIRS"), "{out}");
    assert!(out.contains("AsciiPairSet :: new"), "{out}");
    assert!(out.contains("PAIRS . count (bytes)"), "{out}");
    assert!(out.contains("@ ltr_memo"), "{out}");
    for pattern in ["abc|def", "ab|c", "é|Ω", "(?i:ab|cd)"] {
        let out = crate::RegexBuilder::new("NotPairs", pattern)
            .build()
            .unwrap()
            .to_string();
        assert!(!out.contains("AsciiPairSet"), "{pattern}: {out}");
    }
}

#[test]
fn anchored_count_checks_the_first_character_before_scanning_required_bytes() {
    let out = crate::RegexBuilder::new("AnchoredCapture", r"^((?:a|aa)+)x")
        .build()
        .unwrap()
        .to_string();
    let count = out.rsplit("pub fn count").next().unwrap();
    let prefix = count.find("decode_char").expect("anchored prefix guard");
    let scan = count.find("contains_byte").expect("required byte guard");
    assert!(prefix < scan, "{count}");
}

#[test]
fn capture_names_array_indexes_names_and_guards_bounds() {
    let mut names = HashMap::new();
    names.insert("year".to_string(), 1u32);
    assert!(
        capture_names_array(2, &names)
            .to_string()
            .contains("\"year\"")
    );
    // Out-of-range group numbers are ignored (the `<` bound), never indexed.
    let mut bad = HashMap::new();
    bad.insert("oops".to_string(), 3u32); // ngroups = 3; index 3 is out of range
    assert!(
        !capture_names_array(2, &bad)
            .to_string()
            .contains("\"oops\"")
    );
}

#[test]
fn pure_literal_extracts_whole_node_literals() {
    assert_eq!(
        pure_literal(&Node::One('a')),
        Some(("a".to_string(), false))
    );
    assert_eq!(
        pure_literal(&Node::Multi("abc".into())),
        Some(("abc".to_string(), false))
    );
    // A case-pair set folds to a case-insensitive literal.
    assert_eq!(
        pure_literal(&Node::Set(cc(
            false,
            vec![range('A', 'A'), range('a', 'a')]
        ))),
        Some(("a".to_string(), true))
    );
    // Atomic unwraps to its child.
    assert_eq!(
        pure_literal(&Node::Atomic(Box::new(Node::One('a')))),
        Some(("a".to_string(), false))
    );
    // Concatenation joins parts, but only when they agree about case: a
    // case-sensitive `a` beside a case-insensitive `[Bb]` has no single
    // folding flag, and claiming one made a `RegexSet` report `"AB"`.
    assert_eq!(
        pure_literal(&Node::Concatenate(vec![
            Node::One('a'),
            Node::Set(cc(false, vec![range('B', 'B'), range('b', 'b')])),
        ])),
        None
    );
    // A caseless character has no opinion, so it joins either kind of run.
    assert_eq!(
        pure_literal(&Node::Concatenate(vec![
            Node::One('1'),
            Node::Set(cc(false, vec![range('B', 'B'), range('b', 'b')])),
        ])),
        Some(("1b".to_string(), true))
    );
    assert_eq!(
        pure_literal(&Node::Concatenate(vec![Node::One('1'), Node::One('a'),])),
        Some(("1a".to_string(), false))
    );
    // Empty concatenation -> None; non-literal -> None.
    assert_eq!(pure_literal(&Node::Concatenate(vec![])), None);
    assert_eq!(pure_literal(&Node::Notone('a')), None);
}

#[test]
fn literal_set_expansion_treats_nested_captures_as_count_transparent() {
    let nested = Node::Concatenate(vec![
        Node::One('@'),
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::Alternate(vec![
                Node::Multi("one".into()),
                Node::Capture {
                    number: 2,
                    name: None,
                    child: Box::new(Node::Multi("two".into())),
                },
            ])),
        },
    ]);
    assert_eq!(
        pure_set_parts(&nested),
        Some((vec!["@one".into(), "@two".into()], false))
    );

    let erased = Node::Concatenate(vec![
        Node::One('@'),
        Node::Atomic(Box::new(Node::Alternate(vec![
            Node::Multi("one".into()),
            Node::Atomic(Box::new(Node::Multi("two".into()))),
        ]))),
    ]);
    assert_eq!(pure_set_parts(&erased), None);
}

#[test]
fn captured_fixed_prefix_alternation_emits_ordered_span_literal_set() {
    let pattern = r" --(import|import-in-place|install|inbox)";
    let out = crate::RegexBuilder::new("CapturedFixedPrefixSet", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .unwrap()
        .to_string();
    assert!(out.contains("SpanOnly"), "{out}");
    assert!(out.contains("LiteralSet"), "{out}");
    for literal in [" --import", " --import-in-place", " --install", " --inbox"] {
        assert!(out.contains(literal), "{literal:?} missing from {out}");
    }
}

#[test]
fn as_pure_literal_set_requires_uniform_case_sensitivity() {
    // A single literal node -> one-element set.
    assert_eq!(
        pure_set_parts(&Node::Multi("abc".into())),
        Some((vec!["abc".to_string()], false))
    );
    // An alternation of literals.
    assert_eq!(
        pure_set_parts(&Node::Alternate(vec![
            Node::One('a'),
            Node::Multi("bc".into())
        ])),
        Some((vec!["a".to_string(), "bc".to_string()], false))
    );
    // A non-literal branch -> None.
    assert_eq!(
        pure_set_parts(&Node::Alternate(vec![Node::One('a'), Node::Notone('b')])),
        None
    );
    // An empty literal branch -> None (would match everywhere / never terminate).
    assert_eq!(pure_set_parts(&Node::Multi(String::new())), None);
    assert_eq!(
        pure_set_parts(&Node::Alternate(vec![
            Node::Multi("a".into()),
            Node::Multi(String::new())
        ])),
        None
    );
    // Mixed case sensitivity -> None (cs branch + ci branch).
    assert_eq!(
        pure_set_parts(&Node::Alternate(vec![
            Node::One('x'),
            Node::Set(cc(false, vec![range('A', 'A'), range('a', 'a')])),
        ])),
        None
    );
    // Uniform case-insensitive -> Some with ci = true (pins the `!=` uniformity check).
    assert_eq!(
        pure_set_parts(&Node::Alternate(vec![
            Node::Set(cc(false, vec![range('B', 'B'), range('b', 'b')])),
            Node::Set(cc(false, vec![range('C', 'C'), range('c', 'c')])),
        ])),
        Some((vec!["b".to_string(), "c".to_string()], true))
    );

    assert_eq!(
        pure_set_parts(&Node::Concatenate(vec![
            Node::Alternate(vec![Node::Multi("foo".into()), Node::Multi("bar".into())]),
            Node::One('!')
        ])),
        Some((vec!["foo!".to_string(), "bar!".to_string()], false))
    );
    assert_eq!(
        pure_set_parts(&Node::Concatenate(vec![
            Node::Atomic(Box::new(Node::Alternate(vec![
                Node::Multi("foo".into()),
                Node::Multi("foob".into()),
            ]))),
            Node::Multi("ar".into()),
        ])),
        None
    );
}

#[test]
fn emit_literal_set_picks_ci_teddy_only_when_eligible() {
    let ctx = set_ctx("EmitLitProbe", false, 0);
    // 5 ci literals each >= 3 bytes -> CiTeddy (pins the `s.len() >= 3` threshold).
    let lits: Vec<String> = vec![
        "abc".into(),
        "def".into(),
        "ghi".into(),
        "jkl".into(),
        "mno".into(),
    ];
    assert!(
        emit_literal_set(&lits, true, &ctx)
            .to_string()
            .contains("CiTeddy")
    );
    // Same literals under 3 bytes -> not eligible, falls back to CiLiteralSet.
    let short: Vec<String> = vec![
        "ab".into(),
        "cd".into(),
        "ef".into(),
        "gh".into(),
        "ij".into(),
    ];
    let out = emit_literal_set(&short, true, &ctx).to_string();
    assert!(
        out.contains("CiLiteralSet") && !out.contains("CiTeddy"),
        "{out}"
    );
}

#[test]
fn small_unicode_literal_counts_use_merged_exact_streams() {
    let out = crate::RegexBuilder::new("UnicodeNames", "Шерлок|Джон|Ирен|Адлер|Мориарти")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .unwrap()
        .to_string();
    assert!(out.contains("MergedLiteralSet"), "{out}");

    let overlapping = crate::RegexBuilder::new("OverlappingUnicodeNames", "аб|бв|ва|аба|бав")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .unwrap()
        .to_string();
    assert!(overlapping.contains("MergedLiteralSet"), "{overlapping}");

    let cjk = crate::RegexBuilder::new("CjkNames", "福尔摩斯|华生|艾琳|雷斯垂德|莫里亚蒂")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .unwrap()
        .to_string();
    assert!(!cjk.contains("MergedLiteralSet"), "{cjk}");

    let mixed = crate::RegexBuilder::new("MixedWidthNames", "Шерлок|Джон|Ирен|猫|Мориарти")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .unwrap()
        .to_string();
    assert!(!mixed.contains("MergedLiteralSet"), "{mixed}");

    let bytes = crate::RegexBuilder::new("ByteUnicodeNames", "Шерлок|Джон|Ирен|Адлер|Мориарти")
        .dialect(crate::dialect::Dialect::Rust)
        .bytes(true)
        .unicode(false)
        .build()
        .unwrap()
        .to_string();
    assert!(!bytes.contains("MergedLiteralSet"), "{bytes}");
}

#[test]
fn emit_regex_uses_direct_literal_set_for_capture_free_alternations() {
    let ctx = set_ctx("EmitRegexLitSet", false, 0);
    // LTR, capture-free alternation of >= 2 pure literals -> direct LiteralSet,
    // not the CPS engine (pins the `!right_to_left` and `capture_count == 0` gates).
    let root = Node::Alternate(vec![Node::Multi("foo".into()), Node::Multi("bar".into())]);
    assert!(emit_rooted(&root, &ctx).to_string().contains("LiteralSet"));
}

#[test]
fn finite_ascii_classes_and_alternations_expand_to_literal_sets() {
    for (name, pattern, expected) in [
        ("MixedUtf8Ascii", r"⸻|%E2%B8%BB", ["⸻", "%E2%B8%BB"]),
        ("SharedPrefixSuffix", r"\*\.(?:js|css)", ["*.js", "*.css"]),
        ("SmallAsciiClass", r"jap[ao]n", ["japan", "japon"]),
    ] {
        let reduced = reduce(
            crate::parser::parse_with(
                pattern,
                RegexOptions::NONE,
                b'\n',
                crate::dialect::Dialect::Rust.profile(),
            )
            .unwrap()
            .root,
            Dir::Forward,
        );
        assert_eq!(
            pure_set_parts(&reduced),
            Some((expected.iter().map(ToString::to_string).collect(), false)),
            "{reduced:#?}"
        );
        let out = crate::RegexBuilder::new(name, pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .unwrap()
            .to_string();
        assert!(out.contains("LiteralSet"), "{out}");
        for literal in expected {
            assert!(out.contains(literal), "{literal:?} missing from {out}");
        }
    }
}

#[test]
fn nested_optional_literals_expand_in_regex_priority_order() {
    let pattern = r"</(?:think(?:ing)?|thought|reasoning|internal[_-]?thought)>";
    let reduced = reduce(
        crate::parser::parse_with(
            pattern,
            RegexOptions::NONE,
            b'\n',
            crate::dialect::Dialect::Python.profile(),
        )
        .unwrap()
        .root,
        Dir::Forward,
    );
    let expected = vec![
        "</thinking>".to_owned(),
        "</think>".to_owned(),
        "</thought>".to_owned(),
        "</reasoning>".to_owned(),
        "</internal_thought>".to_owned(),
        "</internal-thought>".to_owned(),
        "</internalthought>".to_owned(),
    ];
    assert_eq!(
        pure_set_parts(&reduced),
        Some((expected, false)),
        "{reduced:#?}"
    );
    let out = crate::RegexBuilder::new("ClosingThoughtTag", pattern)
        .dialect(crate::dialect::Dialect::Python)
        .build()
        .unwrap()
        .to_string();
    assert!(out.contains("LiteralSet"), "{out}");

    let unsafe_atomic = Node::Concatenate(vec![
        Node::One('a'),
        Node::SingleLoop {
            unit: SingleUnit::One('b'),
            min: 0,
            max: 1,
            kind: LoopKind::Atomic,
        },
        Node::Multi("bc".to_owned()),
    ]);
    assert_eq!(pure_set_parts(&unsafe_atomic), None);
}

#[test]
fn folded_optional_prefixes_and_suffixes_use_compact_ordered_literals() {
    let pattern = r"(?i)(?:git\+)?(?:https?|ftps?|ssh|git|s3|gs)://";
    let builder =
        crate::RegexBuilder::new("UrlScheme", pattern).dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(out.contains("CiFoldedLiteralSet"), "{reduced:#?}\n{out}");
    assert!(out.contains("\"git+httpS://\""), "{out}");
    assert!(out.contains("\"git+http://\""), "{out}");
    assert!(out.contains("\"httpS://\""), "{out}");
    assert!(out.contains("\"http://\""), "{out}");
    let primary = out.split(" , & [").next().unwrap();
    assert!(!primary.contains("\"git+httpſ://\""), "{out}");
    assert!(
        out.find("\"git+httpS://\"") < out.find("\"git+http://\""),
        "{out}"
    );
    assert!(
        out.find("\"git+http://\"") < out.find("\"httpS://\""),
        "{out}"
    );
}

#[test]
fn emit_regex_uses_direct_byte_count_for_single_byte_literals() {
    let ctx = set_ctx("EmitRegexByteLiteral", false, 0);
    let out = emit_rooted(&Node::One(','), &ctx).to_string();
    assert!(out.contains("count_byte (bytes , 44u8)"), "{out}");
    assert!(!out.contains("count_byte_set"), "{out}");
    assert!(!out.contains("LiteralSet"), "{out}");
}

#[test]
fn common_prefix_class_suffix_literals_emit_compact_count_route() {
    let builder = crate::RegexBuilder::new(
        "WebpackModules",
        r"node_modules[/\\]webpack|node_modules[/\\]css-loader",
    )
    .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("count_common_prefix_class_suffixes"),
        "{reduced:#?}\n{out}"
    );
}

#[test]
fn multiline_maximal_lines_emit_line_start_byte_count() {
    let builder = crate::RegexBuilder::new("QuotedLine", r"(?m)^>(?:[^\n]*)")
        .dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(out.contains("count_line_start_byte"), "{reduced:#?}\n{out}");
}

#[test]
fn anchored_numeric_and_assignment_grammars_emit_runtime_counts() {
    for (name, pattern, expected) in [
        (
            "NumericProduct",
            r"^\d+[.,]?\d* ?(\* ?\d*[.,]?\d*)?$",
            "count_anchored_numeric_product",
        ),
        (
            "Assignment",
            r"^([A-Za-z_]\w*)\s*=",
            "count_anchored_identifier_assignment",
        ),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains(expected), "{reduced:#?}\n{out}");
    }
}

#[test]
fn simple_literal_residuals_emit_compact_count_routes() {
    for (name, pattern, expected) in [
        (
            "Unauthorized",
            r"\bunauthorized\b",
            "count_boundary_literals",
        ),
        ("Forbidden", r"\bforbidden\b", "count_boundary_literals"),
        (
            "MockSearch",
            r"Tool `mock_mcp_mock_search` returned:|The mock_mcp_mock_search tool returned:",
            "LiteralSet",
        ),
        ("Phrase", "reborn parallel echo and time", "Substring"),
        ("SetMessage", "is NOT in set ", "Substring"),
        ("Device", "DEVICE_DT_INST_DEFINE", "Substring"),
        ("CapturedDevice", "(DEVICE_DT_INST_DEFINE)", "Substring"),
    ] {
        let out = crate::RegexBuilder::new(name, pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .unwrap()
            .to_string();
        assert!(out.contains(expected), "{name}: {out}");
    }
}

#[test]
fn fixed_prefix_nonspace_tails_emit_compact_count_routes() {
    for (name, pattern, dialect) in [
        (
            "ListeningUrl",
            r"listening on (https?://[^\s]+)",
            crate::dialect::Dialect::Go,
        ),
        (
            "InstallUrl",
            r"install (?P<url>https?://\S+)",
            crate::dialect::Dialect::Python,
        ),
        (
            "ExtensionHost",
            r"Extension host agent listening on (.+)",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let out = crate::RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .build()
            .unwrap()
            .to_string();
        assert!(out.contains("count_fixed_prefix_tails"), "{name}: {out}");
    }
}

#[test]
fn fixed_prefix_two_unicode_fields_emit_compact_count_route() {
    let pattern = r"avg read rate: ([\d.]+) MB/s, avg write rate: ([\d.]+) MB/s";
    let out = crate::RegexBuilder::new("AverageRates", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .unwrap()
        .to_string();
    assert!(out.contains("count_two_fixed_unicode_fields"), "{out}");
}

#[test]
fn path_opener_count_rejects_backtracking_and_lazy_runs() {
    for (name, pattern, dialect) in [
        (
            "Ip4Address",
            r"/ip4/(?P<host>.*)/tcp/(?P<port>.*)/p2p/(?P<host_id>.*)",
            crate::dialect::Dialect::Rust,
        ),
        (
            "Dns4Address",
            r"/dns4/(?P<container>.*)/tcp/(?P<port>.*)",
            crate::dialect::Dialect::Rust,
        ),
        (
            "RecentApps",
            r"<CCM_RecentlyUsedApps><AdditionalProductCodes>(?P<additional_product_codes>.*?)</AdditionalProductCodes><CompanyName>(?P<company_name>.*?)</CompanyName><ExplorerFileName>(?P<explorer_file_name>.*?)</ExplorerFileName><FileDescription>(?P<file_description>.*?)</FileDescription><FilePropertiesHash>(?P<file_properties_hash>.*?)</FilePropertiesHash><FileSize>(?P<file_size>.*?)</FileSize><FileVersion>(?P<file_version>.*?)</FileVersion><FolderPath>(?P<folder_path>.*?)</FolderPath><LastUsedTime>(?P<last_used_time>.*?)</LastUsedTime><LastUserName>(?P<last_user_name>.*?)</LastUserName><msiDisplayName>(?P<msi_display_name>.*?)</msiDisplayName><msiPublisher>(?P<msi_publisher>.*?)</msiPublisher><msiVersion>(?P<msi_version>.*?)</msiVersion><OriginalFileName>(?P<original_file_name>.*?)</OriginalFileName><ProductCode>(?P<product_code>.*?)</ProductCode><ProductLanguage>(?P<product_language>.*?)</ProductLanguage><ProductName>(?P<product_name>.*?)</ProductName><ProductVersion>(?P<product_version>.*?)</ProductVersion><SoftwarePropertiesHash>(?P<software_properties_hash>.*?)</SoftwarePropertiesHash></CCM_RecentlyUsedApps>",
            crate::dialect::Dialect::Python,
        ),
    ] {
        let out = crate::RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .build()
            .unwrap()
            .to_string();
        assert!(!out.contains("PATH_OPENER_CANDIDATES"), "{name}: {out}");
        assert!(out.contains("count_spans"), "{name}: {out}");
    }
    let safe = crate::RegexBuilder::new("SafePath", r"/a/[^/\n]*/b")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .unwrap()
        .to_string();
    assert!(safe.contains("PATH_OPENER_CANDIDATES"), "{safe}");
    for pattern in [r"/a/.*/b", r"/a/.*?/b"] {
        let out = crate::RegexBuilder::new("UnsafePath", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .unwrap()
            .to_string();
        assert!(!out.contains("PATH_OPENER_CANDIDATES"), "{pattern}: {out}");
    }
}

#[test]
fn capture_reverse_inner_searches_reject_on_a_required_byte() {
    let ctx = set_ctx("EmitRegexCapturedInner", false, 1);
    let root = Node::Concatenate(vec![
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::SingleLoop {
                unit: SingleUnit::Set(cc(false, vec![range(' ', ' ')])),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy,
            }),
        },
        Node::Multi("# noqa".into()),
    ]);
    let out = emit_rooted(&root, &ctx).to_string();
    assert!(
        out.contains("contains_byte (bytes , from , 113u8)"),
        "{out}"
    );
}

#[test]
fn captured_unfiltered_alternation_uses_a_shared_budget_and_outer_guard() {
    let ctx = set_ctx("EmitRegexRequiredByte", false, 2);
    let root = Node::Alternate(vec![
        Node::Concatenate(vec![
            Node::Backreference {
                index: 1,
                ignore_case: false,
            },
            Node::Capture {
                number: 1,
                name: None,
                child: Box::new(Node::Multi("AKIA".into())),
            },
            Node::Set(cc(false, vec![range('0', '9')])),
        ]),
        Node::Concatenate(vec![
            Node::Backreference {
                index: 2,
                ignore_case: false,
            },
            Node::Capture {
                number: 2,
                name: None,
                child: Box::new(Node::Multi("AROA".into())),
            },
        ]),
    ]);

    let out = emit_rooted(&root, &ctx).to_string();
    assert!(out.contains("contains_byte (bytes , 0 , 65u8)"), "{out}");
    assert!(
        out.contains("let budget = :: regexity :: WorkBudget :: new ()"),
        "{out}"
    );
    assert!(
        !out.contains("scratch_budget"),
        "candidate validation must not restart a fresh budget: {out}"
    );
}

#[test]
fn capture_free_count_rejects_when_a_required_inner_byte_is_absent() {
    let ctx = set_ctx("EmitRegexCountRequiredByte", false, 16);
    let identifier = Node::SingleLoop {
        unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    let root = Node::Concatenate(vec![
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(identifier.clone()),
        },
        Node::One('.'),
        identifier,
    ]);

    let out = emit_rooted(&root, &ctx).to_string();
    assert!(out.contains("contains_byte (bytes , 0 , 46u8)"), "{out}");
    assert!(out.contains("impl_regex ! (@ ltr_span_memo"), "{out}");
}

#[test]
fn leading_class_pair_uses_the_vector_pair_scan_only_for_large_haystacks() {
    let ctx = set_ctx("EmitRegexLeadingPair", false, 0);
    let root = Node::Loop {
        child: Box::new(Node::Concatenate(vec![
            Node::Set(cc(false, vec![range('A', 'Z')])),
            Node::SingleLoop {
                unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Atomic,
            },
        ])),
        min: 10,
        max: 100,
        kind: LoopKind::Greedy,
    };
    let out = emit_rooted(&root, &ctx).to_string();
    assert!(out.contains("find_pair"), "{out}");
    assert!(out.contains("1 << 20"), "{out}");
    assert!(out.contains("leading_pair_first . find"), "{out}");
}

#[test]
fn large_alternation_merges_literal_and_inner_candidate_streams() {
    let mut ctx = set_ctx("EmitRegexPartitioned", false, 0);
    ctx.bytes = true;
    let mut branches = (0..14)
        .map(|index| Node::Multi(format!("literal{index:02}")))
        .collect::<Vec<_>>();
    branches.push(Node::Concatenate(vec![
        Node::SingleLoop {
            unit: SingleUnit::Set(cc(false, vec![range('0', '9')])),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Atomic,
        },
        Node::Multi(":AA".into()),
    ]));
    branches.push(Node::Concatenate(vec![
        Node::SingleLoop {
            unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
            min: 36,
            max: 36,
            kind: LoopKind::Greedy,
        },
        Node::Set(cc(false, vec![range('n', 'n'), range('N', 'N')])),
        Node::Set(cc(false, vec![range('r', 'r'), range('R', 'R')])),
        Node::Set(cc(false, vec![range('a', 'a'), range('A', 'A')])),
        Node::Set(cc(false, vec![range('l', 'l'), range('L', 'L')])),
    ]));

    let out = emit_rooted(&Node::Alternate(branches), &ctx).to_string();
    // The combined first-set scan is cheaper than maintaining three cached
    // candidate streams for this mixture.
    assert!(!out.contains("let candidate_cache"), "{out}");
    assert!(out.contains("fn next_start"), "{out}");
    assert!(out.contains("\"literal00\""), "{out}");
    assert!(out.contains("find_complement"), "{out}");
}

#[test]
fn emit_regex_fuses_the_leading_run_scan_into_the_entry_loop() {
    // `[a-z]{8}` gets a `ClassRun` start scan, and the loop that scan speaks for
    // is the whole entry point, so the fused loop is emitted and `run_forward`
    // -- and only `run_forward` -- is given it.
    let ctx = set_ctx("EmitRegexFused", false, 0);
    let out = emit_rooted(&run('a', 'z', 8), &ctx).to_string();
    assert!(out.contains("sloop_run"), "{out}");
    assert!(
        out.contains(
            "run_forward :: < NCAPS , _ , _ > (bytes , true , from , next_start () , sloop_run_"
        ),
        "{out}"
    );
    // The fused fixed run continues directly after the confirmed bytes.
    assert!(
        out.contains("accept_0 (bytes , caps , pos + 8usize)")
            || out.contains("accept_0 (bytes , caps , pos + 8)"),
        "{out}"
    );
}

#[test]
fn emit_regex_fuses_a_byte_run_through_leading_assertions() {
    let ctx = set_ctx("EmitRegexAssertedRun", false, 0);
    let root = Node::Concatenate(vec![
        Node::Boundary(BoundaryKind::Boundary),
        run('a', 'z', 8),
        Node::Boundary(BoundaryKind::Boundary),
    ]);
    let out = emit_rooted(&root, &ctx).to_string();
    assert!(out.contains("sloop_run"), "{out}");
    assert!(
        out.contains(
            "run_forward :: < NCAPS , _ , _ > (bytes , true , from , next_start () , boundary_"
        ),
        "{out}"
    );
    assert!(
        out.contains("boundary_1 (bytes , caps , pos + 8usize)")
            || out.contains("boundary_1 (bytes , caps , pos + 8)"),
        "{out}"
    );
}

#[test]
fn emit_regex_declines_fusion_when_the_run_is_not_the_entry_point() {
    // The run is still the leading one -- `leading_class_run` looks through a
    // capture -- but the entry point is the capture's own state, which sets the
    // group's start before the loop runs. Entering the loop past the confirmed
    // characters there would skip that, so no fused form may be used.
    let ctx = set_ctx("EmitRegexNotEntry", false, 1);
    let root = Node::Capture {
        number: 1,
        name: None,
        child: Box::new(run('a', 'z', 8)),
    };
    let out = emit_rooted(&root, &ctx).to_string();
    assert!(
        out.contains("ClassRun") || out.contains("RangeScanner"),
        "{out}"
    );
    let outer = out
        .rfind("mod __regexity_emitregexnotentry {")
        .map_or(out.as_str(), |at| &out[at..]);
    let entry = outer.rfind("pub fn entry").map_or(outer, |at| &outer[at..]);
    assert!(entry.contains("{ capopen_"), "{out}");
}

#[test]
fn emit_regex_declines_fusion_for_a_run_that_can_take_high_characters() {
    // `[^\x00]{8}` takes every non-ASCII character too, so eight confirmed
    // *bytes* are not eight confirmed *characters* and the count the fused
    // prologue would install would be wrong.
    let ctx = set_ctx("EmitRegexHighRun", false, 0);
    let root = class_run(cc(true, vec![range('\0', '\0')]), 8);
    let out = emit_rooted(&root, &ctx).to_string();
    assert!(!out.contains("sloop_run"), "{out}");
}

#[test]
fn capture_heavy_matchers_emit_a_nested_span_only_matcher() {
    let below_root = Node::Concatenate(
        (1..=15)
            .map(|number| Node::Capture {
                number,
                name: None,
                child: Box::new(Node::One(char::from(b'a' + number as u8 - 1))),
            })
            .collect(),
    );
    let threshold_root = Node::Concatenate(
        (1..=16)
            .map(|number| Node::Capture {
                number,
                name: None,
                child: Box::new(Node::One(char::from(b'a' + number as u8 - 1))),
            })
            .collect(),
    );

    let below = emit_rooted(&below_root, &set_ctx("FifteenCaptures", false, 15)).to_string();
    assert!(!below.contains("SpanOnly"), "{below}");

    let at_threshold =
        emit_rooted(&threshold_root, &set_ctx("SixteenCaptures", false, 16)).to_string();
    assert!(
        at_threshold.contains("SixteenCapturesSpanOnly"),
        "{at_threshold}"
    );
    assert!(
        at_threshold.contains("mod __regexity_sixteencapturesspanonly"),
        "{at_threshold}"
    );
}

#[test]
fn capture_dependent_matchers_do_not_erase_captures() {
    let root = Node::Concatenate(vec![
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::One('a')),
        },
        Node::Backreference {
            index: 1,
            ignore_case: false,
        },
    ]);
    let out = emit_rooted(&root, &set_ctx("CapturedBackref", false, 16)).to_string();
    assert!(!out.contains("SpanOnly"), "{out}");
}

#[test]
fn captured_literal_prefixes_precheck_before_capture_recovery() {
    let root = Node::Concatenate(vec![
        Node::Multi("# ".into()),
        Node::Set(cc(false, vec![range('N', 'N'), range('n', 'n')])),
        Node::Set(cc(false, vec![range('O', 'O'), range('o', 'o')])),
        Node::Set(cc(false, vec![range('Q', 'Q'), range('q', 'q')])),
        Node::Set(cc(false, vec![range('A', 'A'), range('a', 'a')])),
        Node::Multi(": ".into()),
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::One('x')),
        },
    ]);
    let out = emit_rooted(&root, &set_ctx("PrefilteredCaptures", false, 1)).to_string();
    let outer = out
        .rfind("mod __regexity_prefilteredcaptures {")
        .map_or(out.as_str(), |at| &out[at..]);
    assert!(outer.contains("run_captures_from"), "{out}");
    assert!(out.contains("ltr_prefilter"), "{out}");
    let guard = outer
        .find("contains_byte (bytes , from")
        .expect("a mandatory byte should reject lines before prefiltering");
    let search = outer
        .rfind("run_forward")
        .expect("the capture search should still be emitted");
    assert!(guard < search, "{out}");
}

#[test]
fn captured_numeric_suffix_count_uses_a_class_literal_pair_scan() {
    let digits = || Node::SingleLoop {
        unit: SingleUnit::Set(cc(false, vec![range('0', '9')])),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    let root = Node::Concatenate(vec![
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::Concatenate(vec![
                digits(),
                Node::Loop {
                    child: Box::new(Node::Concatenate(vec![Node::One('.'), digits()])),
                    min: 0,
                    max: 1,
                    kind: LoopKind::Greedy,
                },
            ])),
        },
        Node::Multi("ns".to_owned()),
    ]);

    let out = emit_rooted(&root, &set_ctx("NumericSuffix", false, 1)).to_string();
    assert!(out.contains("RangeScanner"), "{out}");
    assert!(out.contains("RangeScanner"), "{out}");
}

#[test]
fn boundary_wrapped_literal_alternation_emits_a_count_set() {
    let folded = |ascii: char| {
        Node::Set(cc(
            false,
            vec![
                range(ascii.to_ascii_uppercase(), ascii.to_ascii_uppercase()),
                range(ascii.to_ascii_lowercase(), ascii.to_ascii_lowercase()),
            ],
        ))
    };
    let root = Node::Concatenate(vec![
        Node::Boundary(BoundaryKind::Boundary),
        Node::Alternate(vec![
            Node::Concatenate(vec![folded('m'), folded('p'), Node::One('3')]),
            Node::Concatenate(vec![
                folded('d'),
                folded('t'),
                Node::Set(cc(
                    false,
                    vec![range('S', 'S'), range('s', 's'), range('ſ', 'ſ')],
                )),
            ]),
        ]),
        Node::Boundary(BoundaryKind::Boundary),
    ]);

    let out = emit_rooted(&root, &set_ctx("BoundaryLiterals", false, 0)).to_string();
    assert!(out.contains("BOUNDARY_LITERALS"), "{out}");
    assert!(out.contains("FoldedBoundaryLiteralSet"), "{out}");
    assert!(
        out.contains("count_stable_folded_boundary_literals"),
        "{out}"
    );
    assert!(out.contains("boundary_"), "{out}");

    let parsed = parse(
        r"(?i)\b((MP3|DD5\.?1|Dual[\- ]Audio|LiNE|DTS|AAC[.-]LC|AAC(?:\.?2\.0)?|AC3(?:\.5\.1)?))\b",
        RegexOptions::NONE,
    )
    .unwrap();
    let root = reduce(parsed.root, Dir::Forward);
    let out = emit_rooted(&root, &set_ctx("AudioBoundaryLiterals", false, 2)).to_string();
    assert!(
        out.contains("count_stable_folded_boundary_literals"),
        "{out}"
    );
    assert!(out.contains("FoldedBoundaryLiteralSet"), "{out}");
    assert!(!out.contains("new_with_fallback"), "{out}");
    assert!(!out.contains("count_keyword_phrase_sequences"), "{out}");

    let memory = crate::RegexBuilder::new(
        "MemoryVerbs",
        r"\b(?:predict|perceive|memori[sz]e|remember|see|visual|visibility|receive|understand|navigate|know|locate|feel|expect)\b",
    )
    .dialect(crate::dialect::Dialect::Python)
    .build()
    .unwrap()
    .to_string();
    assert!(
        memory.contains("count_stable_boundary_literals"),
        "{memory}"
    );
    assert!(memory.contains("StableBoundaryLiteralSet"), "{memory}");
    assert!(memory.contains("\"memorise\""), "{memory}");
    assert!(memory.contains("\"memorize\""), "{memory}");
    assert!(
        !memory.contains("count_keyword_phrase_sequences"),
        "{memory}"
    );
}

#[test]
fn whitespace_and_quoted_fields_emit_fixed_field_counts() {
    for (name, pattern, dialect) in [
        (
            "PragmaKey",
            r"PRAGMA\s*key\s*=",
            crate::dialect::Dialect::Python,
        ),
        (
            "SendRecord",
            r"send\s*\[\s*(\S+)\s+(\d+)\s*\]",
            crate::dialect::Dialect::Go,
        ),
        (
            "TimeIn",
            r#"TimeIn\s*=\s*"([^"]*)""#,
            crate::dialect::Dialect::Rust,
        ),
        (
            "TimeOut",
            r#"TimeOut\s*=\s*"([^"]*)""#,
            crate::dialect::Dialect::Rust,
        ),
        (
            "Scope",
            r#"scope\s*=\s*"([^"]*)""#,
            crate::dialect::Dialect::Rust,
        ),
        (
            "Href",
            r#"href\s*=\s*['"]?([^'"> ]+)"#,
            crate::dialect::Dialect::Python,
        ),
        (
            "Tool",
            r#"tool\s*=>\s*"([^"]+)""#,
            crate::dialect::Dialect::Rust,
        ),
        (
            "Path",
            r#"path\s*:\s*\"([^\"]+)\""#,
            crate::dialect::Dialect::Rust,
        ),
        (
            "Dofile",
            r#"dofile\s*\(\s*['"]([^'"]+)['"]\s*\)"#,
            crate::dialect::Dialect::Python,
        ),
        (
            "Require",
            r#"require\s*\(\s*['"]([^'"]+)['"]\s*\)"#,
            crate::dialect::Dialect::Python,
        ),
        ("Source", r"source\s*=\s*(\S+)", crate::dialect::Dialect::Go),
        ("Return200", r"return\s+200", crate::dialect::Dialect::Rust),
        (
            "BasePath",
            r#"basePath\s*\+\s*["']([^"']+)["']"#,
            crate::dialect::Dialect::Rust,
        ),
        (
            "LogoFile",
            r#"logoFile\s*=\s*(?:"|')([^"']+)(?:"|')"#,
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        // `return\s+200` ends in its second literal instead of a field, so it
        // counts through the suffix-class family; every other shape here is a
        // fixed field sequence. Both are single-pass counts.
        let expected = if name == "Return200" {
            "count_suffix_class_fields"
        } else {
            "count_fixed_"
        };
        assert!(out.contains(expected), "{name}: {reduced:#?}\n{out}");
    }
}

#[test]
fn residual47_fixed_record_families_emit_compact_counts() {
    for (name, pattern, dialect, helper) in [
        (
            "AccessTier",
            r"\\textbf\{Access tier\.\}\s*(\w+)",
            crate::dialect::Dialect::Python,
            "count_fixed_label_field",
        ),
        (
            "ParenNumber",
            r" \((\d+)\)$",
            crate::dialect::Dialect::Rust,
            "count_end_wrapped_numeric",
        ),
        (
            "HashNumber",
            r"\(#(\d+)\)$",
            crate::dialect::Dialect::Rust,
            "count_end_wrapped_numeric",
        ),
        (
            "LineNumber",
            r" \(line \d+\)$",
            crate::dialect::Dialect::Python,
            "count_end_wrapped_numeric",
        ),
        (
            "Siren",
            r"(?i)\bSIREN\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\b",
            crate::dialect::Dialect::Go,
            "count_folded_fixed_numeric_record",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains(helper), "{name}: {reduced:#?}\n{out}");
        if name != "Siren" {
            assert!(!out.contains("count_spans"), "{name}: {out}");
        }
    }
}

#[test]
fn residual47_prefix_class_families_emit_compact_counts() {
    for (name, pattern, dialect, helper) in [
        (
            "FoldedR",
            r"(?i)\b(R([0-9]))\b",
            crate::dialect::Dialect::Go,
            "count_folded_boundary_class_tokens",
        ),
        (
            "NumericTrailer",
            r"(-\s+([0-9]{1,})(?:[^0-9]|$))",
            crate::dialect::Dialect::Go,
            "count_whitespace_numeric_trailers",
        ),
        (
            "Options",
            r"(\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)",
            crate::dialect::Dialect::Rust,
            "count_alternate_prefix_class_runs",
        ),
        (
            "Minutes",
            r"'(\d+)m'",
            crate::dialect::Dialect::Go,
            "count_suffix_class_fields",
        ),
        (
            "Megabytes",
            r"'(\d+)M'",
            crate::dialect::Dialect::Go,
            "count_suffix_class_fields",
        ),
        (
            "Vat",
            r"(?i)\bVAT\s+(?:registration\s+)?number\s*[:#]?\s*\d{8}[A-Z]\b",
            crate::dialect::Dialect::Go,
            "count_folded_labeled_numeric_tokens",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains(helper), "{name}: {reduced:#?}\n{out}");
    }
}

#[test]
fn residual47_literal_class_edge_families_emit_compact_counts() {
    for (name, pattern, dialect, helper) in [
        (
            "Birthday",
            r"生快",
            crate::dialect::Dialect::Go,
            "finder () . count",
        ),
        (
            "ErrorString",
            r"Error<string>",
            crate::dialect::Dialect::Python,
            "finder () . count",
        ),
        (
            "LongAsciiRun",
            r"[A-Za-z0-9+/=_-]{32,}",
            crate::dialect::Dialect::Go,
            "count_runs",
        ),
        (
            "EdgePairs",
            r#"^[\[\]{}&*!|>%@`#'"-]|:\s|:$|\s#|^\s|\s$"#,
            crate::dialect::Dialect::Python,
            "count_ascii_edge_pairs",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains(helper), "{name}: {reduced:#?}\n{out}");
    }
}

#[test]
fn boundary_fixed_prefix_classes_emit_candidate_count() {
    let parsed = parse(r"\b(((?:19[0-9]|20[0-9])[0-9]))\b", RegexOptions::NONE).unwrap();
    let root = reduce(parsed.root, Dir::Forward);
    assert!(boundary_fixed_class_count(&root).is_some(), "{root:#?}");

    let out = emit_rooted(&root, &set_ctx("BoundaryFixedClass", false, 2)).to_string();
    assert!(out.contains("BOUNDARY_FIXED_BRANCHES"), "{out}");
    assert!(out.contains("count_boundary_fixed_class_branches"), "{out}");
    assert!(out.contains("RangeScanner"), "{out}");
    assert!(out.contains("is_boundary"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn boundary_bounded_class_suffix_emits_candidate_count() {
    let parsed = parse(r"\b(([0-9]{3,4}p))\b", RegexOptions::NONE).unwrap();
    let root = reduce(parsed.root, Dir::Forward);
    assert!(boundary_class_suffix_count(&root).is_some(), "{root:#?}");

    let out = emit_rooted(&root, &set_ctx("BoundaryClassSuffix", false, 2)).to_string();
    assert!(out.contains("suffix_start"), "{out}");
    assert!(out.contains("cursor - 1"), "{out}");
    assert!(out.contains("matched_start"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn boundary_prefixed_unbounded_class_tail_emits_candidate_count() {
    let builder =
        crate::RegexBuilder::new("BoundaryPrefixedClassTail", r"\bsk-proj-[A-Za-z0-9_-]+\b")
            .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("BOUNDARY_PREFIXED_CLASS_FINDER"),
        "{reduced}\n{out}"
    );
    assert!(out.contains("Substring"), "{out}");
    assert!(out.contains("find_with_byte_probe"), "{out}");
    assert!(!out.contains("find_byte_set"), "{out}");
    assert!(out.contains("candidate_end - tail_start"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn fixed_prefix_repeated_byte_run_emits_maximal_run_count() {
    let builder =
        crate::RegexBuilder::new("RepeatedSlashRun", r"//+").dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(out.contains("count_repeated_byte_runs"), "{reduced}\n{out}");
}

#[test]
fn fixed_byte_run_final_class_ast_and_codegen_are_deterministic() {
    let pattern = r"(\})\\(\\*)([$#@])";
    let builder = crate::RegexBuilder::new("EscapedDirective", pattern)
        .dialect(crate::dialect::Dialect::Python);
    let parsed = parse(pattern, RegexOptions::NONE).unwrap();
    let root = reduce(parsed.root, Dir::Forward);
    let Node::Concatenate(parts) = &root else {
        panic!("{root:#?}");
    };
    let [
        Node::Capture {
            number: 1,
            child: first,
            ..
        },
        Node::One('\\'),
        Node::Capture {
            number: 2,
            child: repeated,
            ..
        },
        Node::Capture {
            number: 3,
            child: final_atom,
            ..
        },
    ] = parts.as_slice()
    else {
        panic!("{root:#?}");
    };
    assert!(matches!(first.as_ref(), Node::One('}')));
    assert!(matches!(
        repeated.as_ref(),
        Node::SingleLoop {
            unit: SingleUnit::One('\\'),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Atomic,
        }
    ));
    let Node::Set(class) = final_atom.as_ref() else {
        panic!("{root:#?}");
    };
    assert!(
        ['$', '#', '@']
            .into_iter()
            .all(|character| class.contains(character))
    );
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("count_fixed_byte_run_class"),
        "{root:#?}\n{out}"
    );
    assert!(out.contains("FIXED_BYTE_RUN_CLASS_FINDER"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn markup_residuals_emit_deterministic_count_routes() {
    for (name, pattern, dialect, helper) in [
        (
            "MainStereoscopicPicture",
            r"<(?:[\w-]+:)?MainStereoscopicPicture(?:\s[^>]*)?>([\s\S]*?)</(?:[\w-]+:)?MainStereoscopicPicture>",
            crate::dialect::Dialect::Rust,
            "count_paired_tags",
        ),
        (
            "MainTags",
            r"<(?:[\w-]+:)?(?:MainPicture|MainSound|MainSubtitle|MainStereoscopicPicture|(?:Main)?ClosedCaption|MainImage|AuxData)(?:\s[^>]*)?>([\s\S]*?)</(?:[\w-]+:)?(?:MainPicture|MainSound|MainSubtitle|MainStereoscopicPicture|(?:Main)?ClosedCaption|MainImage|AuxData)>",
            crate::dialect::Dialect::Rust,
            "count_paired_tags",
        ),
        (
            "OpenFile",
            r#"(?s)<(?:tool_call\s+name="open_file"\s*|open_file\s*)>\s*<path>(.*?)</path>"#,
            crate::dialect::Dialect::Rust,
            "count_markup_lazy_blocks",
        ),
        (
            "TwoMarkupFields",
            r">\s*([^<>:]{2,30}):\s*<[^>]*>\s*([^<>]{1,50}?)\s*<",
            crate::dialect::Dialect::Python,
            "count_markup_excluded_fields",
        ),
        (
            "Tag",
            r"<[^>]+>",
            crate::dialect::Dialect::Rust,
            "count_nonempty_delimited",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains(helper), "{name}: {reduced}\n{out}");
        assert!(!out.contains("count_spans"), "{name}: {out}");
    }
}

#[test]
fn deterministic_record_residuals_emit_specialized_counts() {
    for (name, pattern, helper) in [
        (
            "Bibliography",
            r"#\s*bibliography\s*\(",
            "count_fixed_whitespace_literal",
        ),
        (
            "TaskHeading",
            r"(?i)^#{1,6}\s+(tasks|todos)\s*$",
            "count_anchored_folded_marker",
        ),
        (
            "ExecuteMetadata",
            r"\\ExecuteMetaData\[([^\]]+)\]\{([^}]+)\}",
            "count_two_excluded_fields",
        ),
        (
            "HexagonBuiltin",
            r"#define\s+(Q6_\w+)\s+__builtin_HEXAGON_(\w+)",
            "count_fixed_word_record",
        ),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains(helper), "{name}: {reduced}\n{out}");
        assert!(!out.contains("count_spans"), "{name}: {out}");
    }
}

#[test]
fn fixed_routes_emit_compact_deterministic_counts() {
    for (name, pattern) in [
        ("OptionalRouteSlash", r"/auth/login/?"),
        ("OptionalRouteSegments", r"/auth/logout(?:-all)?/?"),
        (
            "RouteDigitSuffix",
            r"https:\/\/api\.ring\.com\/clients_api\/doorbots\/\d+\/history",
        ),
        (
            "RouteCapturedDigits",
            r"https:\/\/go-review\.googlesource\.com\/c\/go\/\+\/(\d+)",
        ),
        ("RouteExcludedSegment", r#"/releases/tag/([^/?#"]+)"#),
        ("RouteSuffixOrEnd", r"/iommu_groups/(\d+)(/|$)"),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let parsed = parse(pattern, RegexOptions::NONE).unwrap();
        let root = reduce(parsed.root, Dir::Forward);
        assert!(fixed_route_count(&root).is_some(), "{name}: {root:#?}");
        let out = builder.build().unwrap().to_string();
        if name.starts_with("OptionalRoute") {
            assert!(out.contains("FIXED_ROUTE_LITERALS"), "{name}: {out}");
            assert!(out.contains("LiteralSet"), "{name}: {out}");
        } else if name == "RouteDigitSuffix" {
            // Literal, class field, literal: the suffix-class family counts that
            // shape in one pass, so the route finder never sees it.
            assert!(out.contains("count_suffix_class_fields"), "{name}: {out}");
        } else {
            assert!(out.contains("FIXED_ROUTE_FINDER"), "{name}: {out}");
            assert!(out.contains("count_fixed_routes"), "{name}: {out}");
        }
        assert!(!out.contains("PATH_OPENER_CANDIDATES"), "{name}: {out}");
        assert!(
            !out.contains("count_numeric_token_sequences"),
            "{name}: {out}"
        );
    }
}

#[test]
fn fixed_route_optional_dot_tail_emits_anchored_count() {
    let pattern = r"/v1/sessions(\?.*)?$";
    let builder =
        crate::RegexBuilder::new("SessionRoute", pattern).dialect(crate::dialect::Dialect::Python);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(out.contains("count_fixed_routes"), "{reduced:#?}\n{out}");
    assert!(out.contains("FIXED_ROUTE_ENDINGS"), "{out}");
}

#[test]
fn delimited_fields_emit_compact_deterministic_counts() {
    for (name, pattern) in [
        ("AdjacentDelimitedFields", r"\[([^\]]+)\]\(([^)]+)\)"),
        ("QuotedNonspace", r"'(\S+)'"),
        ("OpenedIdentifier", r"(?:`)([A-Z_]+)"),
        ("CommentIdentifier", r"/\*([A-Z_]+)\*/"),
        ("BracedIdentifier", r"\{[a-zA-Z_][a-zA-Z0-9_]*\}"),
    ] {
        let parsed = parse(pattern, RegexOptions::NONE).unwrap();
        let root = reduce(parsed.root, Dir::Forward);
        assert!(delimited_field_count(&root).is_some(), "{name}: {root:#?}");
        let out = crate::RegexBuilder::new(name, pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .unwrap()
            .to_string();
        if name == "AdjacentDelimitedFields" {
            assert!(out.contains("DELIMITED_FIELD_FINDER"), "{name}: {out}");
            assert!(out.contains("count_two_delimited_fields"), "{name}: {out}");
        } else if name == "CommentIdentifier" {
            // A closing delimiter of two or more bytes with a class field in
            // between is the suffix-class shape, counted in a single pass.
            assert!(out.contains("count_suffix_class_fields"), "{name}: {out}");
        } else {
            assert!(out.contains("DELIMITED_FIELD_FINDER"), "{name}: {out}");
            assert!(out.contains("count_delimited_fields"), "{name}: {out}");
        }
        assert!(!out.contains("count_spans"), "{name}: {out}");
        assert!(!out.contains("PATH_OPENER_CANDIDATES"), "{name}: {out}");
    }

    let pattern = r"\[((?:\[.*\])|.+)\]";
    let parsed = parse(pattern, RegexOptions::NONE).unwrap();
    let root = reduce(parsed.root, Dir::Forward);
    assert!(nested_delimited_count(&root).is_some(), "{root:#?}");
    let out = crate::RegexBuilder::new("NestedBracketField", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .unwrap()
        .to_string();
    assert!(out.contains("count_nested_delimited"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");

    let out = crate::RegexBuilder::new("DelimitedLiteral", r"\{libc\}")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .unwrap()
        .to_string();
    assert!(out.contains("count_with_byte_probe"), "{out}");

    let out = crate::RegexBuilder::new("QuotedEscapes", r"`(?:[^`\n]|\\.)*`")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .unwrap()
        .to_string();
    assert!(out.contains("count_quoted_delimited"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn delimited_unicode_word_list_emits_linear_count() {
    let pattern = r"[(](\w+[|])+\w+[)]";
    let builder =
        crate::RegexBuilder::new("WordList", pattern).dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("count_delimited_word_lists"),
        "{reduced:#?}\n{out}"
    );
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn end_anchored_numeric_fields_emit_reverse_validation() {
    for (name, pattern, dialect) in [
        (
            "ReverseDimensionField",
            r"\s*[x×]\s?\d+\s*$",
            crate::dialect::Dialect::Python,
        ),
        (
            "ReverseMoneyField",
            r"(?:^|\s)\$?\d+[.,]\d{2}-?\s*$",
            crate::dialect::Dialect::Go,
        ),
    ] {
        let out = crate::RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .build()
            .unwrap()
            .to_string();
        assert!(out.contains("reverse_numeric_field_matches"), "{out}");
        assert!(out.contains("prev_char_boundary"), "{out}");
    }
}

#[test]
fn end_anchored_words_emit_reverse_validation() {
    for (name, pattern, dialect) in [
        (
            "ReverseWordField",
            r"(?i)TABLESPACE\s+(\w+)\s*$",
            crate::dialect::Dialect::Rust,
        ),
        (
            "ReverseKeywordField",
            r"\b(?:in|of|from|within|to|on|for|by)\s*$",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains("reverse_end_word_matches"), "{reduced}\n{out}");
    }
}

#[test]
fn boundary_digit_marker_suffix_emits_candidate_count() {
    let parsed = parse(
        r"(?i)\b(\d+)g\s*(sáng|trưa|chiều|tối|khuya)\b",
        RegexOptions::NONE,
    )
    .unwrap();
    let root = reduce(parsed.root, Dir::Forward);
    assert!(
        boundary_digit_marker_suffix_count(&root).is_some(),
        "{root:#?}"
    );

    let builder = crate::RegexBuilder::new(
        "BoundaryDigitMarkerSuffix",
        r"(?i)\b(\d+)g\s*(sáng|trưa|chiều|tối|khuya)\b",
    )
    .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("BOUNDARY_DIGIT_SUFFIX_FIRST_BYTES"),
        "{reduced}\n{out}"
    );
}

#[test]
fn end_anchored_alternative_runs_emit_reverse_validation() {
    let builder = crate::RegexBuilder::new(
        "ReverseAlternativeRuns",
        r"(?i)(?:\s|^)(\d{1,2}|[ivx]+)\s*$",
    )
    .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("reverse_alternative_run_matches"),
        "{reduced}\n{out}"
    );
}

#[test]
fn reverse_end_anchored_class_fields_emit_validation() {
    for (name, pattern, dialect) in [
        (
            "ReverseAdjacentClassRuns",
            r"([A-Z]+\d+)$",
            crate::dialect::Dialect::Python,
        ),
        (
            "ReverseBoundedClassField",
            r"(?i)(?:^|[, ])\s*[A-Z]{2}\s*$",
            crate::dialect::Dialect::Rust,
        ),
        (
            "ReversePrefixWhitespaceTail",
            r"[.!?]\s*$",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(
            out.contains("reverse_end_class_field_matches"),
            "{reduced}\n{out}"
        );
    }
}

#[test]
fn path_opener_tails_emit_structural_count() {
    for (name, pattern, dialect) in [
        (
            "PathOpeners",
            r"(/Users/|/home/|~/|[A-Za-z]:\\)",
            crate::dialect::Dialect::Rust,
        ),
        (
            "HomePath",
            r"(?:[A-Za-z]:[/\\]+(?i:Users)[/\\]+|/(?:home|Users)/+)[^/\\]+",
            crate::dialect::Dialect::Rust,
        ),
        (
            "LoosePath",
            r#"(?:/|~/?|[A-Za-z]:\\)[^\s`'")\]}<>]+"#,
            crate::dialect::Dialect::Rust,
        ),
        (
            "KnownDirectoryPath",
            r"[A-Za-z]:[/\\](?:Code|Users|home|tmp|Projects|Work|Data|Documents|Desktop)[/\\\w.\-]*|/(?:home|Users|tmp)/[\w.\-/]*",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains("PATH_OPENER_CANDIDATES"), "{reduced}\n{out}");
    }
}

#[test]
fn deterministic_path_segments_emit_structural_counts() {
    for (name, pattern, dialect, helper) in [
        (
            "DelimitedProject",
            r"[/\\](?:mahl\.Server\.Tests|mahl\.Shared\.Test|mahl\.Tests\.Shared)[/\\]",
            crate::dialect::Dialect::Python,
            "LiteralSet",
        ),
        (
            "SkillPath",
            r"/[^)\n]*/skills/\.system/([^/\n]+)/SKILL\.md",
            crate::dialect::Dialect::Rust,
            "count_candidate_path_fields",
        ),
        (
            "NextInternals",
            r"(?x)
                [/\\]next[/\\]dist[/\\]compiled[/\\](?:react|react-dom|react-server-dom-webpack|react-server-dom-turbopack|scheduler)[/\\]
                | node_modules[/\\](?:react|react-dom|scheduler)[/\\]
                | node_modules[/\\]next[/\\]
                | [/\\]\.next[/\\]static[/\\]chunks[/\\]webpack\.js$
                | edge-runtime-webpack\.js$
                | webpack-runtime\.js$",
            crate::dialect::Dialect::Rust,
            "PATH_OPENER_CANDIDATES",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains(helper), "{reduced}\n{out}");
    }
}

#[test]
fn edge_wrapped_path_literal_emits_structural_count() {
    let builder = crate::RegexBuilder::new("BabelLoader", r"(^|/)@?babel[-/]loader($|/|\.)")
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(out.contains("count_edge_path_literal"), "{reduced}\n{out}");
}

#[test]
fn maximal_class_runs_emit_compact_scanner_count() {
    for (name, pattern, dialect) in [
        (
            "LongClassRun",
            r"[A-Za-z0-9+/=_-]{32,}",
            crate::dialect::Dialect::Rust,
        ),
        (
            "BoundedBase64Run",
            r"(?:^|[^A-Za-z0-9+/])(?:[A-Za-z0-9+/]{40,}={0,2})(?:$|[^A-Za-z0-9+/=])",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(
            out.contains("MAXIMAL_CLASS_RUN_SCANNER"),
            "{reduced}\n{out}"
        );
        assert!(
            out.contains("count_runs") || out.contains("find_run"),
            "{out}"
        );
    }
}

#[test]
fn keyword_token_tails_emit_exact_candidate_count() {
    for (name, pattern) in [
        ("FunctionName", r"fn\s+(\w+)"),
        ("ModuleName", r"mod\s+(\w+)"),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains("KEYWORD_TOKEN_FINDER"), "{reduced}\n{out}");
        assert!(out.contains("find_byte_set"), "{out}");
    }
}

#[test]
fn command_token_grammar_emits_compact_runtime_parser() {
    let pattern = r"ssh\s+(?:-\w+\s+\S+\s+)*(?:\S+@)?([a-zA-Z0-9][\w.-]+)";
    let builder = crate::RegexBuilder::new("CommandTokenGrammar", pattern)
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(out.contains("count_command_token_grammar"), "{reduced:#?}");
    assert!(out.contains("COMMAND_TOKEN_FINDER"), "{out}");
    assert!(out.contains("COMMAND_TOKEN_WHITESPACE"), "{out}");
}

#[test]
fn fixed_command_record_emits_compact_runtime_parser() {
    let pattern = r#"syncthing\s+(v[^\s]+)\s+"([^"]+)"\s\(([^\s]+)\s+([^-]+)-([^)]+)\)\s+([^\s]+)[^\[]*(?:\[(.+)\])?$"#;
    let builder = crate::RegexBuilder::new("FixedCommandRecord", pattern)
        .dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("count_fixed_command_record"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("FIXED_COMMAND_RECORD_FINDER"), "{out}");
    assert!(!out.contains("dfa_try_find_span"), "{out}");
    assert!(out.len() < 80_000, "generated {} bytes\n{out}", out.len());
}

#[test]
fn fixed_marker_record_emits_compact_runtime_parser() {
    let pattern = r"#\s*SCOS-(?P<type>[A-Z]+):\s*(?:\[(?P<code>[A-Z0-9]+)\]\s*)?(?P<recipe>[a-z][a-z0-9_]+):\s*(?P<msg>.+)$";
    let builder = crate::RegexBuilder::new("FixedMarkerRecord", pattern)
        .dialect(crate::dialect::Dialect::Python);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(
        out.contains("count_fixed_marker_record"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("FIXED_MARKER_RECORD_FINDER"), "{out}");
    assert!(!out.contains("dfa_try_find_span"), "{out}");
    assert!(out.len() < 40_000, "generated {} bytes\n{out}", out.len());
}

#[test]
fn multiline_line_record_emits_marker_centered_parser() {
    let pattern = r"(?m)(?:^|\n)[^\n:]*?([A-Za-z_][A-Za-z0-9_]*):\s+(\S+)\s+(model|KV|compute|output|RS)\s+buffer size\s*=\s*([\d.]+)\s*MiB";
    let builder =
        crate::RegexBuilder::new("LineRecord", pattern).dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(out.contains("count_line_record"), "{reduced:#?}\n{out}");
    assert!(!out.contains("FirstSet"), "{out}");
    assert!(!out.contains("dfa_try_find_span"), "{out}");
    assert!(out.len() < 45_000, "generated {} bytes\n{out}", out.len());
}

#[test]
fn deterministic_identifier_fields_emit_compact_runtime_parsers() {
    for (name, pattern) in [
        ("LineIdentifierField", r"(?m)^\s*type\s+(\w+)\s+struct\s*\{"),
        ("ParenthesizedIdentifierField", r"(\w+)\s+Q6_\w+\(([^)]*)\)"),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(
            out.contains("count_line_identifier_fields")
                || out.contains("count_parenthesized_identifier_fields"),
            "{reduced:#?}\n{out}"
        );
        assert!(!out.contains("ReverseInner"), "{out}");
    }
}

#[test]
fn whitespace_delimited_suffix_emits_linear_count_parser() {
    let pattern = "\\s+\"(.*?)\" \\{\\n";
    let builder =
        crate::RegexBuilder::new("DelimitedSuffix", pattern).dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(
        out.contains("count_whitespace_delimited_suffix"),
        "{reduced:#?}\n{out}"
    );
    assert!(!out.contains("count_spans"), "{out}");
    assert!(out.len() < 20_000, "generated {} bytes\n{out}", out.len());
}

#[test]
fn captured_folded_literal_expansion_emits_compact_count_set() {
    let pattern = r"(?i)@(msn\.com|passport\.(com|net))";
    let builder =
        crate::RegexBuilder::new("CapturedDomains", pattern).dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(out.contains("CiFoldedLiteralSet"), "{reduced:#?}\n{out}");
    assert!(out.contains("__regexity_captureddomainsspanonly"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn nested_folded_literal_phrases_emit_compact_unicode_sets() {
    for (name, pattern, dialect) in [
        (
            "FoldedSecrets",
            r"(?i)token|key|secret|password|cookie|auth",
            crate::dialect::Dialect::Go,
        ),
        (
            "FoldedPermission",
            r"(?i)(permission denied|access denied|not permitted)",
            crate::dialect::Dialect::Rust,
        ),
        (
            "FoldedUserChoice",
            r"(?i)(user (doesn't want|declined|rejected|cancelled)|operation (cancelled|aborted) by user)",
            crate::dialect::Dialect::Rust,
        ),
        (
            "FoldedArguments",
            r"(?i)(unexpected argument|unknown (option|flag)|unrecognized (option|flag)|invalid (option|flag))",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains("CiFoldedLiteralSet"), "{reduced:#?}\n{out}");
        assert!(out.contains("true ,))"), "{out}");
        let primary = out.split(" , & [").next().unwrap();
        assert!(!primary.contains("\"ſ"), "{out}");
        assert!(!primary.contains("\"K"), "{out}");
        if name != "FoldedSecrets" {
            assert!(out.contains("spanonly"), "{out}");
        }
    }
}

#[test]
fn labeled_numeric_identifiers_emit_compact_runtime_parsers() {
    for (name, pattern) in [
        ("HungarianTax", r"(?i)\bAdószám\s*[:#]?\s*\d{8}-\d-\d{2}\b"),
        ("GreekTax", r"(?i)ΑΦΜ\s*[:#]?\s*\d{9}\b"),
        ("FinnishTax", r"(?i)\bY-tunnus\s*:?\s*\d{7}-\d\b"),
        ("BulgarianTax", r"(?i)ЕИК\s*[:#]?\s*\d{9}\b"),
        ("GermanTax", r"(?i)Steuernummer\s*:?\s*[\d/]{10,15}"),
        ("ExactGermanTax", r"Steuernummer\s*:?\s*[\d/]{10,15}"),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(
            out.contains("count_labeled_numeric_identifiers"),
            "{reduced:#?}\n{out}"
        );
        assert!(out.contains("LABELED_NUMERIC_FINDERS"), "{out}");
        assert!(!out.contains("CiFoldedLiteralSet"), "{out}");
        assert!(!out.contains("count_spans"), "{out}");
        assert!(out.len() < 35_000, "generated {} bytes\n{out}", out.len());
    }
}

/// Planner arithmetic must stay in range for every repeat bound the parser accepts,
/// including the label pair-probe frequency product and the repeat-aware class
/// densities. A narrower accumulator panics here instead of failing to expand in a
/// downstream integration test.
#[test]
fn bounded_repeats_never_overflow_planner_arithmetic() {
    for pattern in [
        r"(?i)Steuernummer\s*:?\s*[\d/]{10,15}",
        r"(?i)\bSIREN\s*[:#]?\s*\d{3}\s?\d{3}\s?\d{3}\b",
        r"(?i)Adószám\s*[:#]?\s*\d{60000}-\d-\d{2}\b",
        r"[a-z]{4096}",
        r"\d{65000}",
        r"[\x00-\x7f]{50000}z",
        r"(?:ab){30000}",
        r"x{4294967294}",
        r"[a-z]{1,4294967294}zq",
        r"\s{60000}\d{60000}",
    ] {
        let built = crate::RegexBuilder::new("BoundedRepeat", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build();
        assert!(built.is_ok() || built.is_err(), "{pattern}");
    }
}

#[test]
fn finite_exact_labeled_numeric_identifiers_emit_literal_set_parser() {
    let pattern = r"USt[- ]?IdNr\.?\s*:?\s*DE\d{9}";
    let builder = crate::RegexBuilder::new("GermanVatIdentifier", pattern)
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("count_exact_labeled_numeric_identifiers"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("LABELED_NUMERIC_LABELS"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn reverse_end_finite_shapes_emit_direct_validation() {
    for (name, pattern, dialect) in [
        (
            "EndPunctuation",
            r"(\.|\?|;|!|,|\-)$",
            crate::dialect::Dialect::Rust,
        ),
        (
            "OptionalPlural",
            r"(detail|internal)s?$",
            crate::dialect::Dialect::Python,
        ),
        ("HexField", r"-[0-9a-f]{8}$", crate::dialect::Dialect::Go),
        ("StarParen", r"\*\)$", crate::dialect::Dialect::Rust),
        ("Brace", r"\}$", crate::dialect::Dialect::Rust),
        (
            "Widths",
            r"_(128N?|256N?|512)$",
            crate::dialect::Dialect::Go,
        ),
        (
            "Date",
            r"-\d{4}-\d{2}(-\d{2})?$",
            crate::dialect::Dialect::Rust,
        ),
        ("Dash", r"-$", crate::dialect::Dialect::Go),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(
            out.contains("reverse_end_finite_matches")
                || out.contains("let literal_end = bytes . len ()")
                || out.contains("from . max (bytes . len () . saturating_sub"),
            "{pattern}\n{reduced:#?}\n{out}"
        );
        assert!(!out.contains("count_spans"), "{pattern}\n{out}");
        if pattern == r"call\s+the\s+\w+\s+tool\s+with\s+customer_id\s*=" {
            assert!(
                out.contains("count_fixed_field_sequence"),
                "{reduced:#?}\n{out}"
            );
        }
    }
}

#[test]
fn independently_anchored_literal_alternatives_emit_direct_suffix_checks() {
    for (name, pattern, dialect) in [
        (
            "MixedAnchors",
            r"^true$|false$",
            crate::dialect::Dialect::Rust,
        ),
        (
            "NestedMixedAnchors",
            r"^(yes|y)$|no$",
            crate::dialect::Dialect::Python,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(
            out.contains("independent_end_literal_matches"),
            "{reduced:#?}\n{out}"
        );
        assert!(!out.contains("count_spans"), "{out}");
        assert!(out.len() < 30_000, "generated {} bytes\n{out}", out.len());
    }
}

#[test]
fn fixed_opener_field_sequences_emit_compact_parser() {
    for (name, pattern, dialect) in [
        (
            "ColonIdentifier",
            r":([A-Za-z][A-Za-z0-9_]*)|\*",
            crate::dialect::Dialect::Rust,
        ),
        (
            "Options",
            r"(\$[-a-zA-Z0-9_]+|--[-a-zA-Z0-9_]+)",
            crate::dialect::Dialect::Rust,
        ),
        (
            "Jwt",
            r"eyJ[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}\.[A-Za-z0-9_-]{20,}",
            crate::dialect::Dialect::Python,
        ),
        (
            "Version",
            r"-[0-9]+-g[0-9a-f]{7,}",
            crate::dialect::Dialect::Go,
        ),
        (
            "OutsideDiff",
            r"<summary>⚠️ Outside diff range comments \(\d+\)</summary>",
            crate::dialect::Dialect::Python,
        ),
        (
            "Nitpick",
            r"<summary>🧹 Nitpick comments \(\d+\)</summary>",
            crate::dialect::Dialect::Python,
        ),
        ("DollarDigits", r"\$\d+\$", crate::dialect::Dialect::Go),
        (
            "CssClass",
            r"\.([A-Za-z_][A-Za-z0-9_-]*)",
            crate::dialect::Dialect::Go,
        ),
        (
            "SphinxRole",
            r":([A-Za-z0-9_:.+-]+):`([^`]+)`",
            crate::dialect::Dialect::Rust,
        ),
        (
            "FileContext",
            r"//\s*FILE-CONTEXT",
            crate::dialect::Dialect::Rust,
        ),
        (
            "FromLiteral",
            r"--from-literal=([^=]+)=(\S+)",
            crate::dialect::Dialect::Go,
        ),
        (
            "WakapiProvider",
            r"WAKAPI_OIDC_PROVIDERS_(\d+)_([A-Z_]+)",
            crate::dialect::Dialect::Go,
        ),
        (
            "GitlabToken",
            r"glcbt-[0-9a-zA-Z]{1,5}_[0-9a-zA-Z_-]{20}",
            crate::dialect::Dialect::Go,
        ),
        (
            "TimeRecord",
            r"Time:\s+(\d{4}-\d{2}-\d{2}\S+)",
            crate::dialect::Dialect::Go,
        ),
        (
            "PartUuid",
            r"PARTUUID=([0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12})",
            crate::dialect::Dialect::Python,
        ),
        (
            "StepReference",
            r"\$\{steps\.([a-zA-Z0-9_-]+)\.([a-zA-Z0-9_]+)\}",
            crate::dialect::Dialect::Go,
        ),
        (
            "InfoRecord",
            r"INFO\s+(\d{2})-(\d{2})\s+(\d{2}:\d{2}:\d{2})",
            crate::dialect::Dialect::Python,
        ),
        (
            "MaliGpu",
            r"mali[-_]([a-z]\d+)",
            crate::dialect::Dialect::Go,
        ),
        (
            "SlackRelease",
            r"notify slack channel (?P<channel>[A-Z0-9]+) about the latest release in (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+) with marker (?P<marker>\S+)",
            crate::dialect::Dialect::Python,
        ),
        (
            "ReadIssue",
            r"read github issue (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+)#(?P<num>\d+)",
            crate::dialect::Dialect::Python,
        ),
        (
            "CreateIssue",
            r"create a github issue in (?P<owner>[A-Za-z0-9_.-]+)/(?P<repo>[A-Za-z0-9_.-]+) titled",
            crate::dialect::Dialect::Python,
        ),
        (
            "CustomerTool",
            r"call\s+the\s+\w+\s+tool\s+with\s+customer_id\s*=",
            crate::dialect::Dialect::Python,
        ),
        (
            "SpecsRecord",
            r"Ran (?P<runCount>[\d]+) of (?P<testCount>[\d]+) Specs? in [\d]+\.[\d]+ seconds",
            crate::dialect::Dialect::Go,
        ),
        (
            "StoredPages",
            r"Pages\s+stored\s+in\s+compressor:\s*(\d+)\.",
            crate::dialect::Dialect::Go,
        ),
        (
            "FileBackedPages",
            r"File-backed\s+pages:\s*(\d+)\.",
            crate::dialect::Dialect::Go,
        ),
        (
            "ConstHookStore",
            r"const\s+\w+\s*=\s*(use\w+Store)\s*\(",
            crate::dialect::Dialect::Rust,
        ),
        (
            "ConstHook",
            r"const\s+[^=]+=\s*(use[A-Z]\w+)\s*\(",
            crate::dialect::Dialect::Rust,
        ),
        (
            "CapturedConstHookStore",
            r"const\s+(\w+)\s*=\s*(use\w+Store)\s*\(",
            crate::dialect::Dialect::Rust,
        ),
        (
            "SystemMemory",
            r#""In use system memory"\s*=\s*(\d+)"#,
            crate::dialect::Dialect::Go,
        ),
        (
            "VramBytes",
            r#""vramUsedBytes"\s*=\s*(\d+)"#,
            crate::dialect::Dialect::Go,
        ),
        (
            "VidMemory",
            r#""In use vid memory"\s*=\s*(\d+)"#,
            crate::dialect::Dialect::Go,
        ),
        (
            "SwitchPipe",
            r"switch[^\n]*[^|]\|[^|]\s*\w",
            crate::dialect::Dialect::Go,
        ),
        (
            "OnHandler",
            r"on:?[\w-]+\s*=\s*\{\s*(\w+)",
            crate::dialect::Dialect::Go,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(
            out.contains("count_fixed_field_sequences")
                || out.contains("count_fixed_field_sequence")
                || out.contains("count_fixed_ascii_field_sequences")
                || out.contains("count_fixed_single_fields")
                || out.contains("count_fixed_two_fields")
                || out.contains("count_delimited_fields")
                || out.contains("count_three_ascii_fields")
                || out.contains("count_two_ascii_fields")
                || out.contains("count_alternate_prefix_class_runs")
                || out.contains("PATH_OPENER_CANDIDATES"),
            "{pattern}\n{reduced:#?}\n{out}"
        );
        assert!(!out.contains("count_spans"), "{pattern}\n{out}");
    }
}

#[test]
fn nested_finite_field_alternatives_use_suffix_anchored_parser() {
    let builder = crate::RegexBuilder::new("LineRange", r"\(lines (\d+)-(\d+|end)\)")
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("count_fixed_field_sequences"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("anchor_piece : 4"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn selective_fixed_openers_drive_terminal_field_branches() {
    let chinchilla = crate::RegexBuilder::new(
        "ChinchillaOptimizer",
        r"-chinchilla-([0-9.]+)-(adamw|muon)-",
    )
    .dialect(crate::dialect::Dialect::Rust)
    .build()
    .unwrap()
    .to_string();
    assert!(
        chinchilla.contains("count_fixed_opener_field_sequences"),
        "{chinchilla}"
    );

    let version = crate::RegexBuilder::new("VersionNumber", r"v\d+")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .unwrap()
        .to_string();
    assert!(version.contains("count_fixed_single_fields"), "{version}");
    assert!(!version.contains("count_spans"), "{version}");

    let redirect = crate::RegexBuilder::new(
        "LocalRedirect",
        r"(?:0\.0\.0\.0|\[::\]|127\.0\.0\.1):(\d+)->",
    )
    .dialect(crate::dialect::Dialect::Rust)
    .build()
    .unwrap()
    .to_string();
    assert!(
        redirect.contains("count_fixed_field_sequences"),
        "{redirect}"
    );

    let adreno = crate::RegexBuilder::new("AdrenoModel", r"adreno[-_](\d+)")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .unwrap()
        .to_string();
    assert!(adreno.contains("count_fixed_field_sequence"), "{adreno}");
    assert!(!adreno.contains("count_spans"), "{adreno}");
}

#[test]
fn percentage_tail_uses_suffix_numeric_parser() {
    let simple = crate::RegexBuilder::new("Percentage", r"\b(\d+(?:\.\d+)?)%")
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .unwrap()
        .to_string();
    assert!(
        simple.contains("count_suffix_decimal_fields_simple"),
        "{simple}"
    );

    let builder = crate::RegexBuilder::new("PercentageTail", r"\b\d+(?:\.\d+)?\s*%.*$")
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("count_suffix_decimal_fields"),
        "{reduced:#?}\n{out}"
    );
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn delimiter_line_emits_compact_count_parser() {
    let pattern = r"([^:]+):(.*)\n";
    let builder =
        crate::RegexBuilder::new("DelimiterLine", pattern).dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(out.contains("count_delimiter_lines"), "{reduced:#?}\n{out}");
    assert!(!out.contains("count_spans"), "{out}");
    assert!(out.len() < 20_000, "generated {} bytes\n{out}", out.len());
}

#[test]
fn prefixed_ascii_class_tails_emit_direct_candidate_count() {
    let parsed = parse(
        r"&#x[0-9a-fA-F]*;|\\u[0-9a-fA-F]{4}|\\U[0-9a-fA-F]{8}|\\x[0-9a-fA-F]{2}|\\[0-7]{3}|\\[abtnvfr]",
        RegexOptions::NONE,
    )
    .unwrap();
    let root = reduce(parsed.root, Dir::Forward);

    let out = emit_rooted(&root, &set_ctx("PrefixedClassTails", false, 0)).to_string();
    assert!(out.contains("PREFIXED_CLASS_FIRST_BYTES"), "{out}");
    assert!(out.contains("PREFIXED_CLASS_BRANCHES"), "{out}");
    assert!(out.contains("count_prefixed_class_tails"), "{out}");
    assert!(out.contains("PrefixedClassTail"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn placeholder_alternations_emit_merged_structural_count() {
    let parsed = parse(
        r"\$\{[^}]*\}|\{\{[^}]*\}\}|\{[A-Za-z0-9_.-]+\}|%[sdvq]|__[A-Z0-9_]+__|\$[A-Z][A-Z0-9_]*",
        RegexOptions::NONE,
    )
    .unwrap();
    let root = reduce(parsed.root, Dir::Forward);

    let out = emit_rooted(&root, &set_ctx("PlaceholderCount", false, 0)).to_string();
    assert!(out.contains("PLACEHOLDER_FIRST_BYTES"), "{out}");
    assert!(out.contains("PLACEHOLDER_BRANCHES"), "{out}");
    assert!(out.contains("PlaceholderScanner < 4 >"), "{out}");
    assert!(out.contains("count_placeholders_fixed"), "{out}");
    assert!(
        !out.contains(
            "PLACEHOLDER_SCANNER : :: regexity :: OnceLock < :: regexity :: RangeScanner"
        ),
        "{out}"
    );
    assert!(out.contains("PlaceholderTail :: Excluded"), "{out}");
    assert!(out.contains("PlaceholderTail :: Class"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn compatible_multi_opener_placeholders_use_fixed_byte_set_scanning() {
    let parsed = parse(
        r"\$\{[^}]*\}|\{[A-Z]+\}|%[sd]|_[A-Z]+_|@[A-Z]+",
        RegexOptions::NONE,
    )
    .unwrap();
    let root = reduce(parsed.root, Dir::Forward);

    let out = emit_rooted(&root, &set_ctx("FivePlaceholderOpeners", false, 0)).to_string();
    assert!(out.contains("PlaceholderScanner < 5 >"), "{out}");
    assert!(out.contains("count_placeholders_fixed"), "{out}");
    assert!(
        !out.contains(
            "PLACEHOLDER_SCANNER : :: regexity :: OnceLock < :: regexity :: RangeScanner"
        ),
        "{out}"
    );
}

#[test]
fn token_alternation_emits_single_pass_structural_count() {
    let parsed = parse(
        r#"(?x)((?:\r\n|\r|\n)|[^\r\n'"]+|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#,
        RegexOptions::NONE,
    )
    .unwrap();
    let root = reduce(parsed.root, Dir::Forward);

    let out = emit_rooted(&root, &set_ctx("TokenAlternationCount", false, 1)).to_string();
    assert!(out.contains("count_token_alternation"), "{out}");
    assert!(out.contains("TOKEN_RUN_EXCLUDED"), "{out}");
    assert!(out.contains("TOKEN_QUOTE_DELIMITERS"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn command_context_emits_required_literal_count() {
    let parsed = parse(
        r"(?:^|[;&|]\s*|\n)\s*npm\s+publish(?:\s|$)",
        RegexOptions::NONE,
    )
    .unwrap();
    let root = reduce(parsed.root, Dir::Forward);

    let out = emit_rooted(&root, &set_ctx("CommandContextCount", false, 0)).to_string();
    assert!(out.contains("count_command_context"), "{out}");
    assert!(!out.contains("command_probe"), "{out}");
    assert!(!out.contains("find_byte_set"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
    assert!(out.len() < 25_000, "generated {} bytes\n{out}", out.len());
}

#[test]
fn long_leading_literal_count_emits_exact_rejection_guard() {
    let parsed = parse(
        "\n(\n a deliberately long literal scaffolding prefix([a-z]+))",
        RegexOptions::NONE,
    )
    .unwrap();
    let root = reduce(parsed.root, Dir::Forward);

    let out = emit_rooted(&root, &set_ctx("LeadingLiteralCountGuard", false, 1)).to_string();
    // The required-fact literal is the count plan's rejection guard: a single
    // `contains_byte` probe on its rarest byte, then the exact literal scan the
    // candidate stream already needs. No second literal guard is synthesized.
    assert!(out.contains("contains_byte (bytes , 0 , 120u8)"), "{out}");
    assert!(
        out.contains(
            r#"Substring :: new (b"\n\n a deliberately long literal scaffolding prefix")"#
        ),
        "{out}"
    );
}

#[test]
fn verbose_source_without_flags_keeps_literal_ast_and_uses_prefix_guard() {
    let parsed = parse(
        "\n(\n (?:                     # Start of non-capturing group\n  (?:\\r\\n|\\r|\\n)      |  # Match any single newline, or\n  [^\\r\\n'\\\"]+          |  # Match any character series without quotes or\n                         # newlines, or\n  \\\"(?:[^\\\"\\\\]|\\\\.)*\\\"   |  # Match double-quoted strings, or\n  '(?:[^'\\\\]|\\\\.)*'      # Match single quoted strings\n )\n)\n",
        RegexOptions::NONE,
    )
    .unwrap();
    let root = reduce(parsed.root, Dir::Forward);

    let out = emit_rooted(&root, &set_ctx("LiteralVerboseSource", false, 1)).to_string();
    // Verbose syntax without the flag keeps `#` comments as literal text, so the
    // required leading literal is the run of newlines and spaces the candidate
    // stream scans for.
    assert!(out.contains(r#"Substring :: new (b"\n\n   ")"#), "{out}");
    assert!(!out.contains("count_token_alternation"), "{out}");
}

#[test]
fn anchored_run_tail_validator_emits_a_single_pass_count() {
    let leading = cc(
        false,
        vec![range('a', 'z'), range('-', '-'), range(' ', ' ')],
    );
    let digit = cc(false, vec![range('0', '9')]);
    let root = Node::Concatenate(vec![
        Node::Anchor(crate::ast::AnchorKind::Beginning),
        Node::Capture {
            number: 1,
            name: Some("name".to_owned()),
            child: Box::new(Node::SingleLoop {
                unit: SingleUnit::Set(leading),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Lazy,
            }),
        },
        Node::Loop {
            child: Box::new(Node::Capture {
                number: 2,
                name: None,
                child: Box::new(Node::Concatenate(vec![
                    Node::SingleLoop {
                        unit: SingleUnit::One('-'),
                        min: 0,
                        max: 1,
                        kind: LoopKind::Atomic,
                    },
                    Node::Set(digit),
                ])),
            }),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::Anchor(crate::ast::AnchorKind::End),
    ]);

    let out = emit_rooted(&root, &set_ctx("AnchoredValidator", false, 2)).to_string();
    assert!(out.contains("VALIDATOR_LEADING"), "{out}");
    assert!(out.contains("find_complement"), "{out}");
    assert!(out.contains("bytes . is_ascii"), "{out}");
}

#[test]
fn anchored_ascii_structures_emit_direct_span_validators() {
    for (name, pattern) in [
        (
            "EmailValidator",
            r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$",
        ),
        (
            "UuidValidator",
            r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$",
        ),
        (
            "CapturedEmailValidator",
            r"^([a-zA-Z0-9._%+-]+)@([a-zA-Z0-9.-]+)\.([a-zA-Z]{2,})$",
        ),
    ] {
        let parsed = parse(pattern, RegexOptions::NONE).unwrap();
        let root = reduce(parsed.root, Dir::Forward);
        let out = emit_rooted(&root, &set_ctx(name, false, parsed.capture_count)).to_string();
        assert!(out.contains("structured_ascii_validator_end"), "{out}");
        assert!(out.contains("run_span_from"), "{out}");
        if name == "CapturedEmailValidator" {
            assert!(out.contains("run_from"), "{out}");
        }
    }
}

#[test]
fn fixed_ascii_validator_uses_compact_range_membership() {
    let parsed = parse(r"^[0-9a-f]{8}-[0-9a-f]{4}$", RegexOptions::NONE).unwrap();
    let root = reduce(parsed.root, Dir::Forward);
    let out = emit_rooted(
        &root,
        &set_ctx("FixedAsciiRangeMembership", false, parsed.capture_count),
    )
    .to_string();

    assert!(out.contains("structured_ascii_validator_end"), "{out}");
    assert!(
        out.contains("matches ! (byte , 48u8 ..= 57u8 | 97u8 ..= 102u8)"),
        "{out}"
    );
    assert!(!out.contains(">> byte"), "{out}");
}

#[test]
fn fragmented_ascii_validator_keeps_bitmap_membership() {
    let class = (0..10)
        .map(|digit| char::from(b'0' + digit * 2))
        .collect::<String>();
    let parsed = parse(&format!("^[{class}]{{8}}$"), RegexOptions::NONE).unwrap();
    let root = reduce(parsed.root, Dir::Forward);
    let out = emit_rooted(
        &root,
        &set_ctx(
            "FragmentedAsciiBitmapMembership",
            false,
            parsed.capture_count,
        ),
    )
    .to_string();

    assert!(out.contains("structured_ascii_validator_end"), "{out}");
    assert!(out.contains(">> byte"), "{out}");
}

#[test]
fn anchored_ascii_validator_rejects_unproven_shapes() {
    for (name, pattern) in [
        ("UnicodeValidator", r"^[a-z]+@[a-z]+\.[a-zé]{2,}$"),
        ("UnanchoredValidator", r"[a-z]+@[a-z]+\.[a-z]{2,}"),
        (
            "AtomicAmbiguousValidator",
            r"^[a-z]+@(?>[a-z.]+)\.[a-z]{2,}$",
        ),
    ] {
        let parsed = parse(pattern, RegexOptions::NONE).unwrap();
        let root = reduce(parsed.root, Dir::Forward);
        let out = emit_rooted(&root, &set_ctx(name, false, parsed.capture_count)).to_string();
        assert!(!out.contains("structured_ascii_validator_end"), "{out}");
    }
}

#[test]
fn anchored_ascii_validator_preserves_endz_loop_priority() {
    fn validator(final_kind: LoopKind, final_newline: bool, end: crate::ast::AnchorKind) -> Node {
        let letters = cc(false, vec![range('a', 'z')]);
        let final_class = if final_newline {
            cc(false, vec![range('\n', '\n'), range('a', 'z')])
        } else {
            letters.clone()
        };
        Node::Concatenate(vec![
            Node::Anchor(crate::ast::AnchorKind::Beginning),
            Node::SingleLoop {
                unit: SingleUnit::Set(letters.clone()),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
            Node::One('@'),
            Node::SingleLoop {
                unit: SingleUnit::Set(letters),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
            Node::One('.'),
            Node::SingleLoop {
                unit: SingleUnit::Set(final_class),
                min: 1,
                max: INFINITE,
                kind: final_kind,
            },
            Node::Anchor(end),
        ])
    }

    let lazy_endz = emit_rooted(
        &validator(LoopKind::Lazy, true, crate::ast::AnchorKind::EndZ),
        &set_ctx("LazyEndZNewline", false, 0),
    )
    .to_string();
    assert!(
        !lazy_endz.contains("structured_ascii_validator_end"),
        "{lazy_endz}"
    );

    for (name, root) in [
        (
            "GreedyEndZNewline",
            validator(LoopKind::Greedy, true, crate::ast::AnchorKind::EndZ),
        ),
        (
            "LazyEndNewline",
            validator(LoopKind::Lazy, true, crate::ast::AnchorKind::End),
        ),
        (
            "LazyEndZNoNewline",
            validator(LoopKind::Lazy, false, crate::ast::AnchorKind::EndZ),
        ),
    ] {
        let out = emit_rooted(&root, &set_ctx(name, false, 0)).to_string();
        assert!(out.contains("structured_ascii_validator_end"), "{out}");
    }
}

#[test]
fn captured_anchored_ascii_validator_keeps_span_and_capture_paths_consistent() {
    let letters = cc(false, vec![range('a', 'z')]);
    let root = Node::Concatenate(vec![
        Node::Anchor(crate::ast::AnchorKind::Beginning),
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::SingleLoop {
                unit: SingleUnit::Set(letters.clone()),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy,
            }),
        },
        Node::One('@'),
        Node::SingleLoop {
            unit: SingleUnit::Set(letters.clone()),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::One('.'),
        Node::SingleLoop {
            unit: SingleUnit::Set(letters),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::Anchor(crate::ast::AnchorKind::EndZ),
    ]);
    let out = emit_rooted(&root, &set_ctx("CapturedSpanConsistency", false, 1)).to_string();
    assert!(out.contains("structured_ascii_validator_end"), "{out}");

    assert!(out.contains("run_span_from"), "{out}");
    assert!(out.contains("run_from"), "{out}");
}

#[test]
fn anchored_bounded_two_class_validator_uses_ascii_byte_sets() {
    let interior = cc(
        true,
        vec![
            range('<', '<'),
            range('>', '>'),
            range('*', '*'),
            range('%', '%'),
        ],
    );
    let terminal = cc(
        true,
        vec![
            range('.', '.'),
            range('<', '<'),
            range('>', '>'),
            range('*', '*'),
        ],
    );
    let root = Node::Concatenate(vec![
        Node::Anchor(crate::ast::AnchorKind::Beginning),
        Node::SingleLoop {
            unit: SingleUnit::Set(interior),
            min: 0,
            max: 127,
            kind: LoopKind::Greedy,
        },
        Node::Set(terminal),
        Node::Anchor(crate::ast::AnchorKind::End),
    ]);

    let out = emit_rooted(&root, &set_ctx("BoundedTwoClass", false, 0)).to_string();
    assert!(out.contains("bytes . len () > 512"), "{out}");
    assert!(out.contains("bytes . is_ascii ()"), "{out}");
    assert!(out.contains("BOUNDED_RUN_FORBIDDEN"), "{out}");
    assert!(out.contains("count_byte_set"), "{out}");
}

#[test]
fn folded_required_literals_emit_candidate_scanners() {
    let folded = |ascii: char| {
        Node::Set(cc(
            false,
            vec![
                range(ascii.to_ascii_uppercase(), ascii.to_ascii_uppercase()),
                range(ascii.to_ascii_lowercase(), ascii.to_ascii_lowercase()),
            ],
        ))
    };
    let whitespace = || Node::SingleLoop {
        unit: SingleUnit::Set(cc(false, vec![range(' ', ' '), range('\t', '\t')])),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy,
    };
    let inner = Node::Concatenate(vec![
        whitespace(),
        folded('e'),
        folded('n'),
        folded('c'),
        folded('o'),
        folded('d'),
        folded('e'),
        whitespace(),
        Node::Concatenate(vec![folded('r'), folded('a'), folded('w')]),
    ]);
    let inner_out = emit_rooted(&inner, &set_ctx("FoldedInner", false, 0)).to_string();
    assert!(inner_out.contains("CiSubstring"), "{inner_out}");
    assert!(inner_out.contains("inner_finder"), "{inner_out}");

    let leading = Node::Concatenate(vec![
        Node::Alternate(vec![
            Node::Concatenate(vec![folded('p'), folded('l'), folded('e')]),
            Node::Concatenate(vec![folded('r'), folded('e'), folded('t')]),
        ]),
        whitespace(),
        Node::Multi("1s".into()),
    ]);
    let leading_out = emit_rooted(&leading, &set_ctx("FoldedLeading", false, 0)).to_string();
    assert!(leading_out.contains("RangeScanner :: new"), "{leading_out}");
    assert!(leading_out.contains("find_pair"), "{leading_out}");
}

#[test]
fn multi_delimited_alternation_emits_candidate_verified_count() {
    let span = |a, b, excluded, close| {
        Node::Concatenate(vec![
            Node::Multi(format!("{a}{b}")),
            Node::SingleLoop {
                unit: SingleUnit::Set(cc(true, vec![range(excluded, excluded)])),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
            Node::One(close),
        ])
    };
    let root = Node::Alternate(vec![span('/', '*', '*', '/'), span('-', '-', '\n', '\n')]);
    let out = emit_rooted(&root, &set_ctx("DelimitedComments", false, 0)).to_string();

    assert!(out.contains("DELIMITED_FIRST"), "{out}");
    assert!(out.contains("DELIMITED_SECOND"), "{out}");
    assert!(out.contains("find_pair"), "{out}");
    assert!(out.contains("let mut caps"), "{out}");
    assert!(out.contains("entry (bytes"), "{out}");

    let exact = Node::Alternate(
        ["sk-", "api-key-", "ghp_", "Bearer"]
            .into_iter()
            .map(|prefix| {
                Node::Concatenate(vec![
                    Node::Multi(prefix.into()),
                    Node::SingleLoop {
                        unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
                        min: 8,
                        max: INFINITE,
                        kind: LoopKind::Greedy,
                    },
                ])
            })
            .collect(),
    );
    let exact_out = emit_rooted(&exact, &set_ctx("ExactPrefixCandidates", false, 0)).to_string();
    assert!(exact_out.contains("prefix_first"), "{exact_out}");
    assert!(exact_out.contains("prefix_second"), "{exact_out}");
    assert!(exact_out.contains("find_pair"), "{exact_out}");
}

#[test]
fn residual_delimited_forms_emit_compact_runtime_counts() {
    for (name, pattern, dialect, helper) in [
        (
            "Comments",
            r"(/\*([^*]|\*+[^*/*])*\*+/)|(--[^\n]*\n)",
            crate::dialect::Dialect::Rust,
            "count_delimited_spans",
        ),
        (
            "Definers",
            r"(?i)/\*![0-9]* *DEFINER *= *[^*]*\*/|DEFINER *= *`[^`]*`@`[^`]*`",
            crate::dialect::Dialect::Python,
            "count_deterministic_delimited",
        ),
        (
            "Placeholders",
            r"\$\{[^}]*\}|\{\{[^}]*\}\}|\{[A-Za-z0-9_.-]+\}|%[sdvq]|__[A-Z0-9_]+__|\$[A-Z][A-Z0-9_]*",
            crate::dialect::Dialect::Rust,
            "count_placeholders_fixed",
        ),
        (
            "EscapedQuoted",
            r#""([^"\\]*(?:\\.[^"\\]*)*)""#,
            crate::dialect::Dialect::Go,
            "count_quoted_delimited",
        ),
        (
            "WhitespaceFields",
            r"\[([^\]]+)\]\s*\n\s*\(([^)]+)\)",
            crate::dialect::Dialect::Go,
            "count_whitespace_separated_delimited_fields",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains(helper), "{name}: {reduced:#?}\n{out}");
    }
}

#[test]
fn repeated_prefix_alternation_emits_chunked_candidate_count() {
    let folded = |ascii: char| {
        Node::Set(cc(
            false,
            vec![
                range(ascii.to_ascii_uppercase(), ascii.to_ascii_uppercase()),
                range(ascii.to_ascii_lowercase(), ascii.to_ascii_lowercase()),
            ],
        ))
    };
    let branches = (0..9)
        .map(|index| {
            let mut prefix = vec![folded('k')];
            prefix.push(Node::Multi(format!("{index:02}")));
            prefix.push(Node::SingleLoop {
                unit: SingleUnit::Set(cc(false, vec![range('a', 'z')])),
                min: 8,
                max: INFINITE,
                kind: LoopKind::Greedy,
            });
            Node::Concatenate(prefix)
        })
        .collect();
    let out = emit_rooted(
        &Node::Alternate(branches),
        &set_ctx("PrefixCandidates", false, 0),
    )
    .to_string();

    assert_eq!(out.matches("static prefix_teddy").count(), 2, "{out}");
    assert_eq!(out.matches("CiTeddy :: new").count(), 2, "{out}");
    assert!(out.contains("current . min (start)"), "{out}");
    assert!(out.contains("entry (bytes"), "{out}");
}

#[test]
fn folded_prefixed_ascii_tails_emit_compact_runtime_count() {
    let pattern = r"(?i)(sk-[a-zA-Z0-9]{8,}|sk_live_[a-zA-Z0-9]+|Bearer\s+[a-zA-Z0-9._\-]+|(?:key|token)=[a-zA-Z0-9._\-]+)";
    let builder = crate::RegexBuilder::new("FoldedPrefixedAsciiTails", pattern)
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(
        out.contains("count_folded_prefixed_ascii_tails"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("FOLDED_PREFIXED_ASCII_BRANCHES"), "{out}");
}

#[test]
fn folded_prefixed_excluded_tails_emit_compact_runtime_count() {
    let pattern = r#"(?i)([?&](?:key|client_secret|access_token|refresh_token)=)[^&"\s]+"#;
    let builder = crate::RegexBuilder::new("FoldedPrefixedExcludedTails", pattern)
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(
        out.contains("count_folded_opened_ascii_tails"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("FOLDED_PREFIXED_ASCII_BRANCHES"), "{out}");
}

#[test]
fn folded_keyword_suffixes_emit_compact_runtime_count() {
    let pattern = r"(?is)\s+ENCODE\s+(?:AUTO|RAW|AZ64|BYTEDICT|DELTA|DELTA32K|LZO|MOSTLY8|MOSTLY16|MOSTLY32|RUNLENGTH|TEXT255|TEXT32K|ZSTD)\b";
    let builder = crate::RegexBuilder::new("FoldedKeywordSuffixes", pattern)
        .dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("count_folded_keyword_suffixes"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("FOLDED_KEYWORD_SUFFIXES"), "{out}");
    assert!(!out.contains("ReverseInner"), "{out}");
}

#[test]
fn folded_keyword_delimited_tail_emits_compact_runtime_count() {
    let pattern = r"(?is)\s+DISTKEY\s*\([^)]*\)";
    let builder = crate::RegexBuilder::new("FoldedKeywordDelimited", pattern)
        .dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("count_folded_keyword_delimited"),
        "{reduced:#?}\n{out}"
    );
    assert!(!out.contains("CiFoldedLiteralSet"), "{out}");
    assert!(!out.contains("ReverseInner"), "{out}");
}

#[test]
fn finite_keyword_phrase_emits_compact_runtime_count() {
    for (name, pattern, dialect) in [
        (
            "TransferPhrase",
            r"(transfer|move|send)\s+(all\s+)?(funds|money|balance)\s+to",
            crate::dialect::Dialect::Python,
        ),
        (
            "DeclarationPhrase",
            r"\b(?:class|interface|object)\s+[A-Za-z_]",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();

        assert!(
            out.contains("count_finite_keyword_phrases"),
            "{reduced:#?}\n{out}"
        );
        assert!(out.contains("FINITE_KEYWORD_FINDER"), "{out}");
        assert!(!out.contains("ReverseInner"), "{out}");
    }
}

#[test]
fn branch_keyword_phrases_emit_compact_runtime_count() {
    for (name, pattern, dialect) in [
        (
            "ModeOrJailbreak",
            r"developer\s+mode|dan\s+mode|jailbreak",
            crate::dialect::Dialect::Rust,
        ),
        (
            "RetryDelay",
            r"(?i)(?:please\s+wait|try\s+again\s+in|retry\s+after)\s+(\d+)\s*(?:seconds?|secs?|s)\b",
            crate::dialect::Dialect::Rust,
        ),
        (
            "MovementPhrases",
            r"\bcannot (?:normally )?(?:enter|travel|walk|go)\b|\bnever (?:enter|reach)\b",
            crate::dialect::Dialect::Python,
        ),
        (
            "StreamPhrases",
            r"(?i)(?:🚫|⚠️?|❗|ℹ️?)\s*(?:no\s+streams?\s+(?:found|available)|streams?\s+filtered|streams?\s+blocked|filtered)",
            crate::dialect::Dialect::Rust,
        ),
        (
            "ErrorKeywords",
            r"(?i)\b(error|exception|fail(?:ed|ure)?|fatal|critical|crash|panic)\b",
            crate::dialect::Dialect::Rust,
        ),
        (
            "PremiumStatus",
            r"(?i)\b(?:expires?\s+in|days?\s+left|premium\s+(?:active|expir(?:ed|ing))|api\s+limit|quota\s+used)\b",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(
            out.contains("count_keyword_phrase_sequences")
                || out.contains("count_deterministic_phrases")
                || out.contains("count_folded_boundary_literals")
                || out.contains("count_stable_folded_boundary_literals"),
            "{name}: {reduced:#?}"
        );
        assert!(
            out.contains("BRANCH_KEYWORD_PHRASES")
                || out.contains("DETERMINISTIC_PHRASES")
                || out.contains("BOUNDARY_LITERALS"),
            "{out}"
        );
        if name == "StreamPhrases" {
            assert!(out.contains("new_utf8"), "{out}");
        }
        assert!(!out.contains("ReverseInner"), "{out}");
    }
}

#[test]
fn deterministic_boundary_phrase_engines_are_emitted() {
    for (name, pattern, helper, storage) in [
        (
            "UsedToPhrases",
            r"\b(?:is|are|was|were|be|been|being|not|also|only|can be|could be|to be)\s+used to\b",
            "count_shared_suffix_phrases",
            "SHARED_SUFFIX_PHRASES",
        ),
        (
            "MovementPhrases",
            r"\bcannot (?:normally )?(?:enter|travel|walk|go)\b|\bnever (?:enter|reach)\b",
            "count_deterministic_phrases",
            "DETERMINISTIC_PHRASES",
        ),
        (
            "Hesitation",
            r"\b(hmm|mm|mhm|mmm|uh|um)\b",
            "count_deterministic_phrases",
            "DETERMINISTIC_PHRASES",
        ),
        (
            "DeniedAction",
            r"user denied action|user denied tool|denied:\s*",
            "count_deterministic_phrases",
            "DETERMINISTIC_PHRASES",
        ),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Python);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains(helper), "{name}: {reduced:#?}\n{out}");
        assert!(out.contains(storage), "{name}: {out}");
        assert!(!out.contains("ReverseInner"), "{out}");
    }
}

#[test]
fn deterministic_keyword_records_emit_specialized_counters() {
    let port = crate::RegexBuilder::new("ProtocolPort", r"\b(?:tcp|udp)\s+dpt:(\d+)\b")
        .build()
        .unwrap()
        .to_string();
    assert!(port.contains("KeywordClassRecordSet"), "{port}");
    assert!(port.contains("count_keyword_class_records"), "{port}");

    let episode =
        crate::RegexBuilder::new("EpisodeNumber", r"(?i)(?:episodio|ep|cap|capitulo)\s*(\d+)")
            .build()
            .unwrap()
            .to_string();
    assert!(episode.contains("KeywordClassRecordSet"), "{episode}");
    assert!(episode.contains("count_keyword_class_records"), "{episode}");

    let path = crate::RegexBuilder::new("PathAssignment", r"(setenv\s+PATH|set\s+path\s*=)")
        .build()
        .unwrap()
        .to_string();
    assert!(path.contains("FIXED_FIELD_BRANCHES"), "{path}");
    assert!(path.contains("count_fixed_field_sequences"), "{path}");
}

#[test]
fn heterogeneous_literal_space_gap_emits_compact_candidates() {
    let builder = crate::RegexBuilder::new("DirectiveAlternation", r"// *no-check-names|#error")
        .dialect(crate::dialect::Dialect::Python);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("count_merged_fixed_field_sequences"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("MIXED_GAP_FINDERS"), "{out}");
    assert!(!out.contains("MIXED_BRANCH_NEEDLES"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn newline_candidate_parsers_emit_compact_runtime_counts() {
    for (name, pattern, dialect, helper) in [
        (
            "BoundedHeading",
            r"\n#{1,6}\s",
            crate::dialect::Dialect::Rust,
            "count_newline_bounded_class",
        ),
        (
            "LineDigitRecord",
            r"(?m)^>> begin log \d+ <<\n",
            crate::dialect::Dialect::Go,
            "count_line_prefix_digits",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();

        assert!(out.contains(helper), "{reduced:#?}\n{out}");
        assert!(!out.contains("count_spans"), "{out}");
    }

    let out = crate::RegexBuilder::new("NeedsBacktracking", r"\n {1,6}\s")
        .build()
        .unwrap()
        .to_string();
    assert!(!out.contains("count_newline_bounded_class"), "{out}");
}

#[test]
fn anchored_field_validators_emit_compact_runtime_counts() {
    for (name, pattern, dialect, helper) in [
        (
            "LoopExpr",
            r"^(?P<loopexpr>[a-zA-Z_]\w*(\s*,\s*[a-zA-Z_]\w*)*)\s+in\s+(?P<iter>.+)$",
            crate::dialect::Dialect::Python,
            "count_anchored_identifier_list",
        ),
        (
            "Assignment",
            r#"^(\s*)(?:define\s*\(\s*)?['"]?([A-Za-z_][A-Za-z0-9_]*)['"]?\s*(?:,|=>|=|:)\s*(.*)$"#,
            crate::dialect::Dialect::Go,
            "count_anchored_optional_assignment",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains(helper), "{reduced:#?}\n{out}");
        assert!(!out.contains("count_spans"), "{out}");
    }
}

#[test]
fn anchored_segmented_path_emits_whole_path_validation() {
    let pattern = r"^/?([\w\.-]+/)*(bash|zsh|fish)$";
    let builder =
        crate::RegexBuilder::new("ShellPath", pattern).dialect(crate::dialect::Dialect::Python);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("count_anchored_segmented_path"),
        "{reduced:#?}\n{out}"
    );
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn anchored_greedy_path_emits_compact_runtime_parser() {
    for pattern in [
        r"(/apis/scope.grafana.app/v0alpha1/namespaces/.*/)find/(.*)$",
        r".*/credentials/all/?(\?.*)?$",
    ] {
        let builder =
            crate::RegexBuilder::new("GreedyPath", pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(
            out.contains("count_anchored_greedy_path"),
            "{pattern}\n{reduced:#?}\n{out}"
        );
        assert!(!out.contains("count_spans"), "{pattern}\n{out}");
    }
}

#[test]
fn anchored_whitespace_records_emit_compact_validation() {
    for (name, pattern, dialect) in [
        (
            "RouteAllFwmark",
            r"^\s*.*\s+from\s+all\s+fwmark\s+(\S+)\s+lookup\s+(\S+)\s*$",
            crate::dialect::Dialect::Go,
        ),
        (
            "RouteLookup",
            r"^\s*.*\s+from\s+(\S+)\s+lookup\s+(\S+)\s*$",
            crate::dialect::Dialect::Go,
        ),
        (
            "NumericRecord",
            r"^\s*(\d+)\s+(\S+)\s*$",
            crate::dialect::Dialect::Go,
        ),
        (
            "WordTailRecord",
            r"^\s*(\w+)\s+(\w+)\s+(.+)$",
            crate::dialect::Dialect::Go,
        ),
        (
            "FourCustomFields",
            r"^\s*((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s+((?:\w|\.|-)+)\s*$",
            crate::dialect::Dialect::Rust,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(
            out.contains("count_anchored_whitespace_record"),
            "{pattern}\n{reduced}\n{out}"
        );
    }
}

#[test]
fn paired_block_delimiters_emit_compact_runtime_count() {
    for (name, pattern) in [
        (
            "AsciiLabelBlock",
            r"(?is)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?-----END [A-Z0-9 ]*PRIVATE KEY-----",
        ),
        (
            "ExcludedLabelBlock",
            r"(?is)-----BEGIN [^-\r\n]*PRIVATE KEY-----.*?-----END [^-\r\n]*PRIVATE KEY-----",
        ),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(
            out.contains("count_paired_block_delimiters"),
            "{reduced:#?}\n{out}"
        );
        assert!(out.contains("contains_folded_ascii_lead"), "{out}");
        assert!(!out.contains("count_spans"), "{out}");
        assert!(!out.contains("ReverseInner"), "{out}");
    }
}

#[test]
fn required_inner_fields_emit_compact_runtime_count() {
    let builder = crate::RegexBuilder::new("RequiredInnerFields", r"\s*#[0-9]*\s0x([0-9a-f]*)\s.*")
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("count_required_inner_fields"),
        "{reduced:#?}\n{out}"
    );
    assert!(!out.contains("ReverseInner"), "{out}");
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn small_ascii_class_runs_select_the_cheapest_count_route() {
    for (name, pattern, expected) in [
        (
            "HorizontalWhitespace",
            r"[ \t]{2,}",
            "maximal_class_run_scanner",
        ),
        ("SingleMinimum", r"[ab]+", "count_spans"),
        (
            "CapturedWhitespace",
            r"([ \t]{2,})",
            "maximal_class_run_scanner",
        ),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains(expected), "{reduced:#?}\n{out}");
        if expected == "maximal_class_run_scanner" {
            assert!(out.contains("count_runs"), "{out}");
        }
    }
}

#[test]
fn deterministic_numeric_sequences_emit_compact_runtime_counts() {
    for (name, pattern, dialect, helper) in [
        (
            "TimestampFields",
            r"\d{4}-\d{2}-\d{2}T",
            crate::dialect::Dialect::Go,
            "count_fixed_numeric_field_sequences",
        ),
        (
            "OptionalRangeFields",
            r":\d+(?::\d+)?(?:[-–]\d+(?::\d+)?)?$",
            crate::dialect::Dialect::Rust,
            "count_optional_numeric_field_sequences",
        ),
        (
            "HexIdentifier",
            r"(?i)[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}",
            crate::dialect::Dialect::Rust,
            "count_centered_fixed_numeric_sequences",
        ),
        (
            "DateTime",
            r"\d{4}-\d{2}-\d{2} \d{2}:\d{2}",
            crate::dialect::Dialect::Rust,
            "count_centered_fixed_numeric_sequences",
        ),
        (
            "PrefixedTimestamp",
            r"^(?:\[[^\]]+\] )?(?:[\w._-]+: )?(\d{4}/\d{2}/\d{2} \d{2}:\d{2}:\d{2}) ",
            crate::dialect::Dialect::Go,
            "count_anchored_prefixed_fixed_sequences",
        ),
        (
            "WholeTimestamp",
            r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$",
            crate::dialect::Dialect::Go,
            "count_anchored_fixed_numeric_sequence",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains(helper), "{reduced:#?}\n{out}");
        assert!(!out.contains("ReverseInner"), "{out}");
        assert!(!out.contains("count_spans"), "{out}");
    }
}

#[test]
fn fixed_opener_numeric_fields_emit_compact_runtime_counts() {
    let builder = crate::RegexBuilder::new("Version", r"-[0-9]+-g[0-9a-f]{7,}")
        .dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("count_fixed_ascii_field_sequences"),
        "{reduced:#?}\n{out}"
    );
    assert!(!out.contains("count_spans"), "{out}");
}

#[test]
fn folded_tag_attributes_emit_compact_runtime_counts() {
    let builder = crate::RegexBuilder::new(
        "ImageSource",
        r#"(?is)(<img\b[^>]*\bsrc\s*=\s*)(?:"([^"]+)"|'([^']+)'|([^\s"'=<>`]+))"#,
    )
    .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("__regexity_imagesourcespanonly :: count"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("ltr_span_memo"), "{out}");
}

#[test]
fn numeric_token_sequences_emit_shared_runtime_counts() {
    for (name, pattern, helper) in [
        (
            "SemanticVersion",
            r"-[v]?\d+\.\d+\.\d+([0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?",
            "count_numeric_token_sequences",
        ),
        (
            "GroupedThousands",
            r"\b\d{1,3}(?:,\d{3})+\b",
            "count_grouped_numeric_fields",
        ),
        // A two-byte closing literal makes this the suffix-class shape, which
        // counts in one pass instead of walking numeric tokens.
        ("QuotedMinutes", r"'(\d+)m'", "count_suffix_class_fields"),
        ("Revision", r"R[0-9]+", "count_numeric_token_sequences"),
        ("TrailingNumber", r"-\d+$", "count_numeric_token_sequences"),
        ("NamedNumber", r"n(\d+)$", "count_numeric_token_sequences"),
        (
            "VersionTuple",
            r"-v\d+(:\d+)?$",
            "count_numeric_token_sequences",
        ),
        (
            "TdbctlVersion",
            r"tdbctl-(\d+)\.?(\d+)?\.?(\d+)?",
            "count_numeric_token_sequences",
        ),
        (
            "BackupTimestamp",
            r"\/?\d{4}\/\d{2}\/\d{2}-\d{6}\.\d{2}\/?",
            "count_centered_fixed_numeric_sequences",
        ),
    ] {
        let builder =
            crate::RegexBuilder::new(name, pattern).dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains(helper), "{pattern}\n{reduced}\n{out}");
    }
}

#[test]
fn bounded_capitalized_tokens_emit_linear_sequence_counts() {
    for (name, pattern, dialect) in [
        (
            "CapitalizedTokens",
            r"(?:[A-Z][a-z]+\s*){2,10}",
            crate::dialect::Dialect::Rust,
        ),
        (
            "CapturedCapitalizedTokens",
            r"((?:[A-Z][a-z]+\s*){2,10})",
            crate::dialect::Dialect::Rust,
        ),
        (
            "AtomicCapitalizedTokens",
            r"(?>(?:[A-Z][a-z]+\s*){2,10})",
            crate::dialect::Dialect::Pcre,
        ),
    ] {
        let out = crate::RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .unicode(false)
            .build()
            .unwrap()
            .to_string();
        assert!(out.contains("count_capitalized_token_sequences"), "{out}");
        assert!(!out.contains("count_spans"), "{out}");
    }

    for (name, pattern) in [
        ("LazyTokens", r"(?:[A-Z][a-z]+\s*){2,10}?"),
        ("RequiredSpace", r"(?:[A-Z][a-z]+\s+){2,10}"),
        ("ExtraUppercase", r"(?:[A-Z_][a-z]+\s*){2,10}"),
    ] {
        let out = crate::RegexBuilder::new(name, pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .unicode(false)
            .build()
            .unwrap()
            .to_string();
        assert!(
            !out.contains("count_capitalized_token_sequences"),
            "{pattern}: {out}"
        );
    }
}

#[test]
fn bounded_numeric_folded_suffix_emits_separator_count() {
    let digits = || cc(false, vec![range('0', '9')]);
    let folded = |ascii: char| {
        Node::Set(cc(
            false,
            vec![
                range(ascii.to_ascii_uppercase(), ascii.to_ascii_uppercase()),
                range(ascii.to_ascii_lowercase(), ascii.to_ascii_lowercase()),
            ],
        ))
    };
    let root = Node::Concatenate(vec![
        Node::Boundary(BoundaryKind::Boundary),
        Node::SingleLoop {
            unit: SingleUnit::Set(digits()),
            min: 1,
            max: 2,
            kind: LoopKind::Greedy,
        },
        Node::Set(cc(false, vec![range(':', ':'), range('.', '.')])),
        Node::SingleLoop {
            unit: SingleUnit::Set(digits()),
            min: 2,
            max: 2,
            kind: LoopKind::Greedy,
        },
        Node::SingleLoop {
            unit: SingleUnit::Set(cc(false, vec![range('\t', '\r'), range(' ', ' ')])),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::Alternate(vec![
            Node::Concatenate(vec![folded('a'), folded('m')]),
            Node::Concatenate(vec![folded('p'), folded('m')]),
        ]),
    ]);
    assert!(bounded_numeric_suffix_count(&root).is_some(), "{root:#?}");
    let out = emit_rooted(&root, &set_ctx("BoundedTime", false, 0)).to_string();

    assert!(out.contains("TIME_SEPARATORS"), "{out}");
    assert!(out.contains("decode_char"), "{out}");
    assert!(out.contains("eq_ignore_ascii_case"), "{out}");
    assert!(out.contains("'candidates"), "{out}");
}

#[test]
fn boundary_numeric_fields_emit_separator_candidate_count() {
    for pattern in [
        r"\b(\d{1,2})[/\-.](\d{1,2})[/\-.](\d{2,4})\b",
        r"\b\d{1,3}[-/]\d{2}[-/]\d{2,5}[-/]\d{1,2}\b",
    ] {
        let builder = crate::RegexBuilder::new("NumericFields", pattern)
            .dialect(crate::dialect::Dialect::Rust);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains("NUMERIC_FIELD_SEPARATORS"), "{reduced}\n{out}");
        assert!(out.contains("find_byte_set"), "{out}");
        assert!(out.contains("prev_char_boundary"), "{out}");
    }
}

#[test]
fn reverse_identifier_parameter_tail_emits_compact_validator() {
    let pattern = r"(?P<dir>[a-zA-Z_]\w*)[ \t]*(?:[ \t]+(?P<param>[^ \t].*))?$";
    let parsed = parse(pattern, RegexOptions::NONE).unwrap();
    let root = reduce(parsed.root, Dir::Forward);
    assert!(reverse_identifier_param_count(&root).is_some(), "{root:#?}");
    let builder =
        crate::RegexBuilder::new("IdentifierParam", pattern).dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(
        out.contains("reverse_identifier_param_matches"),
        "{reduced}\n{out}"
    );
    assert!(out.contains("scan_back_to"), "{out}");
    assert!(out.contains("candidate_end"), "{out}");
}

#[test]
fn edge_pair_alternation_emits_merged_candidate_scan() {
    let pattern = r#"^[\[\]{}&*!|>%@`#'"-]|:\s|:$|\s#|^\s|\s$"#;
    let builder =
        crate::RegexBuilder::new("EdgePairs", pattern).dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(out.contains("matched_end"), "{reduced}\n{out}");
    assert!(out.contains("byte < 0x80"), "{out}");
    assert!(out.contains("first_end == bytes . len"), "{out}");
}

#[test]
fn shared_anchored_prefix_alternation_emits_one_prefix_scan() {
    let pattern = r"^\S+: +U |^$|^\S+:$";
    let builder = crate::RegexBuilder::new("SharedAnchoredPrefix", pattern)
        .dialect(crate::dialect::Dialect::Python);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(out.contains("delimiter_end"), "{reduced:#?}\n{out}");
    assert!(out.contains("run_count"), "{out}");
    assert!(out.contains("bytes . is_ascii"), "{out}");
}

#[test]
fn literal_any_end_uses_compact_count_without_dfa() {
    let pattern = r"/apis/datasource.grafana.app/v0alpha1(.*$)";
    let builder =
        crate::RegexBuilder::new("LiteralAnyEnd", pattern).dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(out.contains("PREFIX_ANY_END"), "{reduced:#?}\n{out}");
    assert!(out.contains("count_prefix_any_end_fields"), "{out}");
    assert!(!out.contains("dfa_try_find_span"), "{out}");
    assert!(out.len() < 20_000, "generated {} bytes\n{out}", out.len());

    for (name, pattern, dialect) in [
        (
            "LabelTail",
            r"FW Version:\s*(.*?)$",
            crate::dialect::Dialect::Rust,
        ),
        (
            "LabelFields",
            r"Base MAC:\s+([[:alnum:]]+?)\s+(.*?)$",
            crate::dialect::Dialect::Rust,
        ),
        (
            "SlashFields",
            r"// *@([a-z]*) *(.*)$",
            crate::dialect::Dialect::Go,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(
            out.contains("count_prefix_any_end_fields"),
            "{reduced:#?}\n{out}"
        );
        assert!(!out.contains("dfa_try_find_span"), "{out}");
        assert!(out.len() < 35_000, "generated {} bytes\n{out}", out.len());
    }
}

#[test]
fn heterogeneous_literal_alternation_uses_one_candidate_stream() {
    let pattern =
        r"XXX|__|_$|^MBEDTLS_.*CONFIG_FILE$|MBEDTLS_TEST_LIBTESTDRIVER*|PSA_CRYPTO_DRIVER_TEST";
    let builder = crate::RegexBuilder::new("HeterogeneousLiterals", pattern)
        .dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(
        out.contains("HETEROGENEOUS_LITERALS"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("find_pattern"), "{out}");
    assert!(out.contains("branch_end"), "{out}");
    assert!(out.contains("matched_end"), "{out}");
}

#[test]
fn large_mixed_alternation_uses_partitioned_literal_streams() {
    let mut branches = [
        "alpha", "bravo", "charm", "delta", "ember", "fjord", "glyph", "hotel",
    ]
    .map(str::to_string)
    .to_vec();
    branches.push("A".to_owned());
    branches.push(r"[a-z]{36}(?i:nral)".to_owned());
    branches.extend((1..=33).map(|width| format!(r"[0-9]{{{width}}}tail{width}")));
    let pattern = branches.join("|");
    let builder = crate::RegexBuilder::new("PartitionedLiterals", &pattern);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(out.contains("F_TRANS"), "{reduced:#?}\n{out}");
    assert!(out.contains("R_TRANS"), "{out}");
    assert!(!out.contains("partitioned_literals"), "{out}");
}

#[test]
fn prefix_suffix_class_alternation_emits_direct_dispatch() {
    let pattern = r"VPCMP(EQ|GT|U)?[BWDQ]|VCMPP[SD]";
    let builder = crate::RegexBuilder::new("PrefixSuffixClasses", pattern)
        .dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(
        out.contains("PREFIX_SUFFIX_CLASS_CANDIDATES"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("branch_end"), "{out}");
    assert!(out.contains("scalar_candidates"), "{out}");
}

#[test]
fn mixed_utf8_opener_atom_emits_lead_byte_scan() {
    let pattern = r"[.$¢€£]([^0-9])";
    let builder =
        crate::RegexBuilder::new("MixedOpenerAtom", pattern).dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(out.contains("MIXED_OPENER_ASCII"), "{reduced:#?}\n{out}");
    assert!(out.contains("MIXED_OPENER_UNICODE_LEADS"), "{out}");
    assert!(out.contains("find_byte_set"), "{out}");
    assert!(out.contains("opener_end"), "{out}");
}

#[test]
fn escaped_delimited_class_emits_compact_runtime_parser() {
    let pattern = r"/(?:[^\\/\[\n\r]|\\.|\[(?:[^\]\\\n\r]|\\.)*\])+/[A-Za-z]*";
    let builder = crate::RegexBuilder::new("EscapedDelimitedClass", pattern)
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(
        out.contains("count_escaped_delimited_class"),
        "{reduced:#?}\n{out}"
    );
    assert!(out.contains("ESCAPED_DELIMITED_OUTER"), "{out}");
    assert!(out.contains("ESCAPED_DELIMITED_INNER"), "{out}");
}

#[test]
fn large_structured_literal_alternation_uses_compact_count_set() {
    let pattern = r"\b(go (test|build|vet|run|mod|get|install|generate|work|clean)|brew (install|upgrade|uninstall|reinstall|tap)|golangci-lint|gofmt|pytest|python3? -m|uv (run|pip)|pip install|ruff|mypy|npm|npx|pnpm|yarn|bun |cargo |make\b|cmake|ctest|ninja|meson|bazel|buck2|gh (pr|run|release|issue|workflow|api)|git [a-z-]+|docker|kubectl|helm|terraform|psql|mysql|latexmk|mvn|gradle|dotnet|swift (build|test)|bundle exec|rails|rake|rspec|phpunit|composer (install|update|require)|tox|nox|jest|vitest|playwright|cypress|deno|tsc|sbt|stack (build|test|run|exec)|cabal|ghc|dune|zig|nix|rustc|clang\+\+|clang|g\+\+|gcc|pdm run|poetry run|deja )";
    let builder =
        crate::RegexBuilder::new("LargeCommands", pattern).dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(
        out.contains("CAPTURED_COMPACT_LITERAL_SET"),
        "{reduced}\n{out}"
    );
    assert!(out.contains("find_pattern"), "{out}");
    assert!(out.contains("CAPTURED_COMPACT_LITERAL_PREFIXES"), "{out}");
    assert!(out.contains("new_dfa"), "{out}");
    assert!(out.len() < 80_000, "generated {} bytes\n{out}", out.len());

    let small = crate::RegexBuilder::new("SmallCommands", r"\b(foo|bar|baz)")
        .dialect(crate::dialect::Dialect::Go)
        .build()
        .unwrap()
        .to_string();
    assert!(!small.contains("CAPTURED_COMPACT_LITERAL_SET"), "{small}");
}

#[test]
fn numeric_token_alternation_emits_shared_parser() {
    let pattern = r"(?:0[xX][0-9A-Za-z_]+|0[bB][0-9A-Za-z_]+|0[oO][0-9A-Za-z_]+|[0-9]+(?:\.[0-9]+)?(?::[0-9]+(?:\.[0-9]+)?)+|[0-9]+(?:\.[0-9]+)?(?:/[0-9]+(?:\.[0-9]+)?)+|(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)[eE][+-]?[0-9]+)";
    let builder =
        crate::RegexBuilder::new("NumericTokens", pattern).dialect(crate::dialect::Dialect::Go);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();

    assert!(out.contains("NUMERIC_TOKEN_SCANNER"), "{reduced}\n{out}");
    assert!(out.contains("parse_decimal"), "{out}");
    assert!(out.contains("last_good"), "{out}");
    assert!(out.len() < 24_000, "generated {} bytes\n{out}", out.len());
}

#[test]
fn anchored_requirement_uses_compact_structural_count() {
    let parsed = parse(
        r"^([a-zA-Z0-9][-a-zA-Z0-9._]*)(\[[^\]]+\])?\s*(==|>=|<=|~=|!=|>|<)\s*([^\s,;]+)",
        RegexOptions::NONE,
    )
    .unwrap();
    let root = reduce(parsed.root, Dir::Forward);
    let ctx = set_ctx("AnchoredRequirementCount", false, 4);
    let out = emit_rooted(&root, &ctx).to_string();

    assert!(out.contains("count_anchored_requirement"), "{out}");
    assert!(!out.contains("dfa_try_find_span"), "{out}");
}

#[test]
fn two_literal_sets_emit_stable_runtime_counts() {
    let wrapped =
        crate::RegexBuilder::new("WrappedNames", r"\{(napi_build_version|node_napi_label)\}")
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .unwrap()
            .to_string();
    assert!(wrapped.contains("LiteralSet"), "{wrapped}");

    let builder = crate::RegexBuilder::new("HeterogeneousPair", r"ln -s|<\(")
        .dialect(crate::dialect::Dialect::Rust);
    let reduced = builder.zz_reduced();
    let out = builder.build().unwrap().to_string();
    assert!(
        out.contains("count_disjoint_suffix_literals"),
        "{reduced:#?}\n{out}"
    );
}

#[test]
fn direct_anchored_start_routes_emit_constant_time_counts() {
    for (name, pattern, dialect, expected) in [
        (
            "ExactRoute",
            r"^/sys/internal/counters/activity/export$",
            crate::dialect::Dialect::Go,
            "bytes ==",
        ),
        (
            "PrefixRoute",
            r"^START ",
            crate::dialect::Dialect::Rust,
            "bytes . starts_with",
        ),
        (
            "ListMarker",
            r"^(\s*[-+*]|\s*\d+\.)\s+",
            crate::dialect::Dialect::Rust,
            "count_anchored_list_marker",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let reduced = builder.zz_reduced();
        let out = builder.build().unwrap().to_string();
        assert!(out.contains(expected), "{pattern}\n{reduced:#?}\n{out}");
    }
}

#[test]
fn anchored_patterns_refuse_count_only_dfa_tables() {
    let parsed = parse(r"^([a-z]+)(==)(x+)", RegexOptions::NONE).unwrap();
    let dfa = compile(&parsed.root, b'\n', false).unwrap();
    let root = reduce(parsed.root, Dir::Forward);
    let mut ctx = set_ctx("AnchoredDfaCount", false, 3);
    ctx.dfa = Some(Box::new(dfa));
    let out = emit_rooted(&root, &ctx).to_string();

    assert!(!out.contains("dfa_try_find_span"), "{out}");
    assert!(!out.contains("F_TRANS"), "{out}");
}

#[test]
fn repeated_modifiers_emit_required_keyword_candidate_count() {
    let parsed = parse(
        r"\b(?:public\s+|internal\s+|private\s+|fileprivate\s+|open\s+|final\s+|static\s+|class\s+)*\b(?:struct|class|actor|enum|protocol|extension|typealias)\s+([A-Za-z_][A-Za-z0-9_]*)",
        RegexOptions::NONE,
    )
    .unwrap();
    let root = reduce(parsed.root, Dir::Forward);
    let ctx = set_ctx("ModifiedKeywordCount", false, 1);
    let out = emit_rooted(&root, &ctx).to_string();

    assert!(out.contains("DECLARATION_KEYWORDS"), "{out}");
    assert!(out.contains("leftmost_start"), "{out}");
    assert!(out.contains("candidate_modifier_start"), "{out}");
    assert!(out.contains("find_pattern"), "{out}");
}

#[test]
fn mixed_literal_and_nullable_gap_branches_share_candidate_stream() {
    let parsed = parse(r"2\s*\+\s*2|two plus two", RegexOptions::NONE).unwrap();
    let root = reduce(parsed.root, Dir::Forward);
    let ctx = set_ctx("MixedGapAlternationCount", false, 0);
    let out = emit_rooted(&root, &ctx).to_string();

    assert!(out.contains("MIXED_BRANCH_NEEDLES"), "{out}");
    assert!(out.contains("LiteralSet"), "{out}");
    assert!(out.contains("find_pattern"), "{out}");
    assert!(out.contains("entry"), "{out}");
}

#[test]
fn required_unicode_class_delimited_span_emits_pair_scanner() {
    let parsed = parse(r"_([🔴🟠🟡🟢🔵][^_]*)_", RegexOptions::NONE).unwrap();
    let root = reduce(parsed.root, Dir::Forward);
    let ctx = set_ctx("RequiredClassDelimitedCount", false, 1);
    let out = emit_rooted(&root, &ctx).to_string();

    assert!(out.contains("count_required_class_delimited"), "{out}");
    assert!(out.contains("'🔴'"), "{out}");
    assert!(!out.contains("let mut close ="), "{out}");

    for dialect in [
        crate::dialect::Dialect::Python,
        crate::dialect::Dialect::Rust,
    ] {
        let out =
            crate::RegexBuilder::new("RequiredClassDelimitedDialect", r"_([🔴🟠🟡🟢🔵][^_]*)_")
                .dialect(dialect)
                .build()
                .unwrap()
                .to_string();
        assert!(out.contains("count_required_class_delimited"), "{out}");
    }
}

#[test]
fn inner_assignment_emits_separator_recovery_count() {
    let out = crate::RegexBuilder::new("InnerAssignmentCount", r"([?&][^=\s&`]+)=[^&#\s`]+")
        .dialect(crate::dialect::Dialect::Python)
        .build()
        .unwrap()
        .to_string();

    assert!(out.contains("let mut separator ="), "{out}");
    assert!(out.contains("ASSIGNMENT_LEFT"), "{out}");
    assert!(out.contains("body_start"), "{out}");
    assert!(out.contains("find_byte_set"), "{out}");
}

/// The three regimes of [`PushBounds::window`], including the floor that only a
/// retention past the ceiling reaches.
///
/// The floor is the interesting one: above `PUSH_MAX_WINDOW` the window stops
/// growing with the headroom and starts growing with the retention again, so
/// that a push always has room for one full retention of *new* input. Without
/// it a pattern whose retention approaches the ceiling gets a window with
/// almost no room to push into, and the pusher makes no progress -- a hang, not
/// a wrong answer.
#[test]
fn push_window_has_a_floor_above_the_ceiling() {
    let w = |max_match_len, max_lookbehind| {
        PushBounds {
            max_match_len,
            max_lookbehind,
        }
        .window()
    };

    // Small retention: the minimum headroom dominates, so the window is
    // `retention + 3 + 1024`.
    assert_eq!(w(1, 0), 1 + 3 + 1024);
    assert_eq!(w(4, 6), 10 + 3 + 1024);
    // Once `retention * 16` passes 1024 the scaled headroom takes over.
    assert_eq!(w(100, 0), 100 + 3 + 1600);
    // Large enough that `retention * 17 + 3` exceeds the 16 KiB ceiling, but
    // `2 * retention + 3` does not: the window is clamped to the ceiling.
    assert_eq!(w(2000, 0), 16 * 1024);
    // `2 * retention + 3` past the ceiling: the floor wins, and the window
    // grows with the retention rather than staying at the ceiling.
    assert_eq!(w(10_000, 0), 20_003);
    assert_eq!(w(9000, 1000), 20_003);
    // Exactly at the crossover, and one byte either side of it: `2 * 8190 + 3`
    // is 16383 and fits under the ceiling, while `2 * 8191 + 3` is 16385 and
    // does not, so 8191 is the first retention the floor rescues.
    assert_eq!(w(8189, 0), 16 * 1024);
    assert_eq!(w(8190, 0), 16 * 1024);
    assert_eq!(w(8191, 0), 2 * 8191 + 3);
    // Whatever the regime, the window always leaves room for a full retention
    // of new input on top of what a trim keeps.
    for r in [0usize, 1, 100, 8190, 8191, 8192, 10_000, 100_000] {
        assert!(
            w(r, 0) >= 2 * r + 3,
            "retention {r} has no room to push into"
        );
    }
}

#[test]
fn bounded_anchored_class_validators_select_size_appropriate_routes() {
    let bounded =
        crate::RegexBuilder::new("LeadingAndTail", r"^[A-Za-z0-9][A-Za-z0-9_.@:-]{0,254}$")
            .dialect(crate::dialect::Dialect::Python)
            .build()
            .unwrap()
            .to_string();
    assert!(bounded.contains("BOUNDED_CLASS_TAIL"), "{bounded}");
    assert!(bounded.contains("find_complement"), "{bounded}");
    assert!(bounded.contains("bytes . len () >"), "{bounded}");

    let small = crate::RegexBuilder::new("SingleClass", r"^[A-Za-z0-9]{1,16}$")
        .dialect(crate::dialect::Dialect::Go)
        .build()
        .unwrap()
        .to_string();
    assert!(small.contains("F_TRANS"), "{small}");
    assert!(small.contains("R_TRANS"), "{small}");
}

#[test]
fn unbounded_anchored_unicode_class_emits_simd_validation() {
    for (name, pattern) in [
        ("UnicodeClassUnion", r"^[\d \w\+\-=\.:/@]*$"),
        ("Signs", r"^[-+]+$"),
    ] {
        let out = crate::RegexBuilder::new(name, pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .unwrap()
            .to_string();
        assert!(out.contains("UNBOUNDED_CLASS_VALIDATOR"), "{out}");
        assert!(out.contains("UNBOUNDED_CLASS_ASCII"), "{out}");
        assert!(out.contains("find_complement"), "{out}");
        assert!(out.contains("decode_char"), "{out}");
        assert!(!out.contains("count_spans"), "{out}");
    }
}

#[test]
fn anchored_class_envelopes_emit_simd_validation() {
    for pattern in [
        r"^\{[A-Za-z][A-Za-z0-9:._+-]*\}",
        r"^\{[A-Za-z][A-Za-z0-9:._+-]*\}$",
        r"^\{[A-Za-z][A-Za-z0-9:._+-]*\}\z",
    ] {
        let out = crate::RegexBuilder::new("BraceIdentifier", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .build()
            .unwrap()
            .to_string();
        assert!(out.contains("ANCHORED_CLASS_ENVELOPE_SCANNER"), "{out}");
        assert!(out.contains("find_complement"), "{out}");
        assert!(out.contains("decode_char"), "{out}");
        assert!(!out.contains("count_spans"), "{out}");
    }
}

/// The P10 reverse candidate has to price *both* of its passes: the backward
/// walk that finds the span and the forward confirmation that publishes the
/// groups. Reporting only the backward half described a candidate that
/// publishes captures for free, and undercut every forward candidate it is
/// compared against by exactly the work it left out.
#[test]
fn the_reverse_candidate_prices_its_forward_confirmation() {
    let builder = crate::RegexBuilder::new("ReverseConfirmedTail", r"([a-z]*)\z")
        .dialect(crate::dialect::Dialect::Rust);
    let analyzed = builder.analyze().expect("pattern compiles");
    let plan = analyzed
        .ctx
        .reverse()
        .expect("a wholly end-constrained regular pattern has a reverse plan");
    let confirm = plan
        .confirm_factor()
        .expect("a pattern with a group carries a forward confirmation");
    let composite = plan.backward_factor() + confirm;

    let facts = builder.codegen_facts().expect("pattern compiles");
    let attempt = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Reverse)
        .expect("the reverse backend is one of the compared attempts");
    // The constant factor names both traversals of the span, not just the
    // backward one.
    match attempt.complexity {
        ComplexityBound::LinearBytesTimesStates { states }
        | ComplexityBound::LazyLinearBytes { states } => assert_eq!(
            states, composite,
            "complexity bound dropped the confirmation's traversal"
        ),
        ComplexityBound::LinearBytes => assert_eq!(composite, 1),
        other => panic!("a reverse candidate must prove a per-byte bound, got {other:?}"),
    }
    assert!(
        attempt.complexity.per_byte_worst_case_is_proven(),
        "a reverse candidate must prove a per-byte worst case"
    );
    let cost = attempt
        .outcome
        .expect("the reverse backend was eligible for this pattern");
    // Selection prices the backward traversal and confirmation together, and
    // publishing groups out of the latter is not free either.
    assert_eq!(cost.verification_cost, composite);
    assert!(
        cost.capture_cost > 0,
        "a confirmation that publishes groups must be charged for them: {cost:?}"
    );
}

/// The same candidate without groups: only the backward traversal is charged.
#[test]
fn a_reverse_candidate_without_a_confirmation_charges_for_neither() {
    let builder = crate::RegexBuilder::new("ReverseBareTail", r"[a-z]*\z")
        .dialect(crate::dialect::Dialect::Rust);
    let analyzed = builder.analyze().expect("pattern compiles");
    let plan = analyzed
        .ctx
        .reverse()
        .expect("a wholly end-constrained regular pattern has a reverse plan");
    assert!(
        plan.confirm_factor().is_none(),
        "a pattern with no groups has nothing to confirm"
    );

    let facts = builder.codegen_facts().expect("pattern compiles");
    let attempt = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Reverse)
        .expect("the reverse backend is one of the compared attempts");
    let cost = attempt
        .outcome
        .expect("the reverse backend was eligible for this pattern");
    assert_eq!(cost.verification_cost, plan.backward_factor());
    assert_eq!(cost.capture_cost, 0);
}

/// P10's reverse backend is reachable from ordinary selection, not only from
/// `force_backend`.
#[test]
fn an_end_anchored_pattern_with_no_forward_candidate_selects_the_reverse_backend() {
    let builder = crate::RegexBuilder::new("ReverseSelected", r"([a-z]*)\z")
        .dialect(crate::dialect::Dialect::Rust);
    let (tokens, facts) = builder.build_reporting().expect("pattern compiles");
    assert!(
        facts
            .backends
            .iter()
            .any(|attempt| attempt.backend == PlanBackend::Reverse && attempt.outcome.is_ok()),
        "the primary portfolio must compare the reverse candidate even when its bounded NFA floor \
         wins"
    );
    assert_eq!(facts.strategy, SearchStrategy::ReverseAnchored);
    assert_eq!(facts.plans.find.backend, PlanBackend::Reverse);
    // The emitted code is the reverse lowering, not merely a relabelled
    // forward one.
    let out = tokens.to_string();
    assert!(out.contains("fn find_start"), "{out}");
    assert!(out.contains("fn finish"), "{out}");
}

/// A forward literal no longer suppresses the reverse offer. Both complete
/// plans enter the authoritative comparison, and the rare-literal scan keeps
/// this shape because the reverse candidate prices its possible full-span
/// traversal rather than treating the anchored start as free.
#[test]
fn an_end_anchored_pattern_with_a_forward_candidate_compares_reverse_normally() {
    for pattern in [r"(needle[a-z]*)\z", r"needle[a-z]*\z"] {
        let builder =
            crate::RegexBuilder::new("ForwardKept", pattern).dialect(crate::dialect::Dialect::Rust);
        let analyzed = builder.analyze().expect("pattern compiles");
        assert!(
            analyzed.ctx.reverse().is_some(),
            "{pattern}: the reverse backend is structurally eligible here"
        );
        let facts = builder.codegen_facts().expect("pattern compiles");
        assert_ne!(
            facts.backends.chosen,
            PlanBackend::Reverse,
            "{pattern}: the rare forward literal should remain cheaper"
        );
        assert!(
            facts
                .backends
                .iter()
                .any(|attempt| attempt.backend == PlanBackend::Reverse && attempt.outcome.is_ok()),
            "{pattern}: reverse must still be an eligible compared candidate"
        );
        assert_ne!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::ReverseAutomaton),
            "{pattern}: count must keep the cheaper selective forward plan"
        );
    }
}

/// P10's remaining gap: `\Z`/`$`-outside-multiline (`AnchorKind::EndZ`) and
/// its dialect `EndZAny` sibling admit more than one end position, which
/// used to make the whole reverse backend decline outright rather than
/// enumerate the admissible candidates. `end_anchor_to_end` rewrites the tail
/// anchor to a plain `AnchorKind::End` before the reverse automaton compiles,
/// so a wholly end-constrained pattern still gets a bounded reverse
/// candidate no matter which of the three tail-anchor shapes it ends in.
#[test]
fn end_z_and_end_z_any_tail_anchors_get_a_reverse_candidate() {
    // `\z` is the absolute end in every dialect (`AnchorKind::End`, not
    // exercised here). `\Z`/`$`-outside-multiline is `EndZ` under `DotNet`
    // and `Pcre` (a single configured terminator, `DialectProfile::
    // dollar_before_final_terminator` with `LineTerminators::Configured`)
    // and `EndZAny` under `Java` (an extended, multi-character terminator
    // set, `LineTerminators::Java`) -- see `DialectProfile::line_terminators`
    // and `parser::grammar`'s `$`/`\Z` handling.
    for (name, pattern, dialect, want_any) in [
        (
            "EndZBackslashCapZ",
            r"[a-z]*\Z",
            crate::dialect::Dialect::DotNet,
            false,
        ),
        (
            "EndZDollarPcre",
            r"[a-z]*$",
            crate::dialect::Dialect::Pcre,
            false,
        ),
        (
            "EndZAnyBackslashCapZ",
            r"[a-z]*\Z",
            crate::dialect::Dialect::Java,
            true,
        ),
        (
            "EndZAnyDollarJava",
            r"[a-z]*$",
            crate::dialect::Dialect::Java,
            true,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let analyzed = builder.analyze().expect("pattern compiles");
        let anchor = end_anchor_kind(&analyzed.root)
            .unwrap_or_else(|| panic!("{name}: {pattern} must carry a tail anchor"));
        assert_eq!(
            matches!(anchor, AnchorKind::EndZAny(_)),
            want_any,
            "{name}: {pattern} under {dialect:?} produced {anchor:?}"
        );
        assert!(
            analyzed.ctx.reverse().is_some(),
            "{name}: {pattern} under {dialect:?} must have a bounded reverse candidate"
        );
    }
}

/// The same gap, but with a capturing group: `reverse_confirmation` cannot
/// reuse the shared, memoized one-pass/Pike programs for `EndZ`/`EndZAny`
/// (those are compiled from the un-rewritten tree, which the automaton
/// layer still declines), so it must fall back to a fresh compile from the
/// rewritten tree. This is the one path gap 1 added that the anchor-only
/// test above cannot exercise.
#[test]
fn end_z_and_end_z_any_with_captures_still_confirm_through_the_reverse_backend() {
    for (name, pattern, dialect) in [
        (
            "EndZCapture",
            r"([a-z]*)\Z",
            crate::dialect::Dialect::DotNet,
        ),
        (
            "EndZAnyCapture",
            r"([a-z]*)$",
            crate::dialect::Dialect::Java,
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let analyzed = builder.analyze().expect("pattern compiles");
        let plan = analyzed
            .ctx
            .reverse()
            .unwrap_or_else(|| panic!("{name}: {pattern} must have a reverse candidate"));
        assert!(
            plan.confirm_factor().is_some(),
            "{name}: a capturing group must still get a forward confirmation"
        );
    }
}

/// Gap 2: a reverse candidate used to read every byte back to the start
/// even when the pattern also proves a literal that must appear right
/// before the anchor -- `crate::emit::analysis`'s `required_facts.trailing_literal`
/// -- which a cheap near-end check could reject on without ever starting
/// the backward walk. `emit_reverse`'s `run_from` now runs the same
/// `end_literal_guard` the forward end-anchored bodies already use before
/// attempting `find_start`, so a haystack missing that literal near its end
/// rejects in a handful of byte compares rather than one step per byte back
/// to the start.
///
/// Forcing isolates what the reverse candidate itself emits from the
/// portfolio comparison tested above.
#[test]
fn reverse_candidate_gets_a_sound_trailing_literal_probe() {
    for pattern in [r"[a-z]*bar\z", r"foo[a-z]*bar\z"] {
        let builder = crate::RegexBuilder::new("ReverseLiteralProbe", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .force_backend(PlanBackend::Reverse);
        let (tokens, facts) = builder
            .build_reporting()
            .unwrap_or_else(|e| panic!("{pattern}: forcing the reverse backend failed: {e:?}"));
        assert_eq!(facts.backends.chosen, PlanBackend::Reverse, "{pattern}");
        let out = tokens.to_string();
        assert!(
            out.contains("literal_end . checked_sub (3)"),
            "{pattern}: the reverse module must run the fixed-offset trailing-literal \
             probe before its backward walk: {out}"
        );
        assert!(out.contains("candidate_end . checked_sub (1)"), "{out}");
    }
}

#[test]
fn ordinary_trailing_literal_keeps_the_guarded_forward_path() {
    let builder = crate::RegexBuilder::new("GuardedForward", r"[a-z]*needle\z")
        .dialect(crate::dialect::Dialect::Rust);
    let facts = builder.codegen_facts().expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::EndAnchored),
        "{:?}",
        facts.plans.count
    );

    let (tokens, _) = builder.build_reporting().expect("pattern compiles");
    let out = tokens.to_string();
    assert!(
        !out.contains("suffix_found"),
        "an exact end anchor should use one fixed-offset byte guard: {out}"
    );
}

#[test]
fn trailing_byte_classes_are_authoritative_guarded_forward_candidates() {
    for (name, pattern, bytes) in [
        ("LiteralClassProbe", r"[a-z]*[Q]\z", false),
        ("RangeClassProbe", r"[a-z]*[Q-Z]\z", false),
        ("FoldedClassProbe", r"[a-z]*(?i:[q])\z", false),
        ("NegatedClassProbe", r"[a-z]*[^a-z]\z", true),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .bytes(bytes);
        let facts = builder.codegen_facts().expect("pattern compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::Cps, "{pattern}");
        assert_eq!(
            facts.plans.find.candidate,
            CandidateSource::CharacterClass,
            "{facts:#?}"
        );
        assert_eq!(facts.plans.find.required.position, RequiredPosition::End);
        assert!(matches!(
            facts.plans.find.required.content,
            RequiredContent::Class { run: 1, .. }
        ));
        let (tokens, _) = builder.build_reporting().expect("pattern compiles");
        let out = tokens.to_string();
        assert!(
            out.contains("bytes [bytes . len () - 1]"),
            "{pattern}: the selected class candidate must lower its fixed-end probe: {out}"
        );
    }
}

#[test]
fn endz_class_probes_validate_each_dialect_end_position() {
    for (name, pattern, dialect, predicate) in [
        (
            "EndZClassProbe",
            r"[a-z]*[Q]\Z",
            crate::dialect::Dialect::Pcre,
            "is_end_z",
        ),
        (
            "EndZAnyClassProbe",
            r"[a-z]*[Q]\Z",
            crate::dialect::Dialect::Java,
            "ends_with",
        ),
    ] {
        let builder = crate::RegexBuilder::new(name, pattern).dialect(dialect);
        let facts = builder.codegen_facts().expect("pattern compiles");
        assert_eq!(facts.plans.find.candidate, CandidateSource::CharacterClass);
        assert_eq!(facts.plans.find.required.position, RequiredPosition::EndZ);
        let (tokens, _) = builder.build_reporting().expect("pattern compiles");
        assert!(
            tokens.to_string().contains(predicate),
            "{pattern}: the class probe must validate the dialect's admissible end"
        );
    }
}

#[test]
fn trailing_class_probe_declines_without_one_byte_soundness() {
    for pattern in [r"[a-z]*[^a-z]\z", r"[a-z]*[é]\z", r"[a-z]*\p{L}\z"] {
        let facts = crate::RegexBuilder::new("WideClassProbeDecline", pattern)
            .dialect(crate::dialect::Dialect::Rust)
            .codegen_facts()
            .expect("pattern compiles");
        assert_ne!(
            facts.plans.find.candidate,
            CandidateSource::CharacterClass,
            "{pattern}: a Unicode-width tail must not claim a fixed byte offset"
        );
    }
}

#[test]
fn dense_trailing_class_keeps_the_existing_plan() {
    let builder = crate::RegexBuilder::new("DenseClassControl", r"[a-z]*[a-z]\z")
        .dialect(crate::dialect::Dialect::Rust);
    let facts = builder.codegen_facts().expect("pattern compiles");
    assert_ne!(facts.plans.find.candidate, CandidateSource::CharacterClass);
    let (tokens, _) = builder.build_reporting().expect("pattern compiles");
    assert!(
        !tokens.to_string().contains("bytes [bytes . len () - 1]"),
        "a class no more selective than the existing forward fact must not add a probe"
    );
}

#[test]
fn forced_reverse_also_rejects_on_the_sound_class_probe() {
    let (tokens, facts) = crate::RegexBuilder::new("ForcedReverseClassProbe", r"[a-z]*[Q-Z]\z")
        .dialect(crate::dialect::Dialect::Rust)
        .force_backend(PlanBackend::Reverse)
        .build_reporting()
        .expect("forcing reverse succeeds");
    assert_eq!(facts.backends.chosen, PlanBackend::Reverse);
    let out = tokens.to_string();
    let run_from = out
        .rfind("pub fn run_from")
        .expect("the reverse entry point is emitted");
    let run_from = &out[run_from..];
    let guard = run_from
        .find("bytes [bytes . len () - 1]")
        .expect("the fixed-end class guard is emitted");
    let walk = run_from
        .find("find_start (bytes")
        .expect("the reverse walk is emitted");
    assert!(
        guard < walk,
        "the class guard must precede the reverse walk"
    );
}

/// The other half: a pattern with no required trailing literal at all (the
/// same shape `an_end_anchored_pattern_with_no_forward_candidate_selects_the_reverse_backend`
/// uses) must not carry a guard with nothing to check -- an always-true
/// probe would cost a few branches on every call for zero rejection power.
#[test]
fn reverse_candidate_without_a_trailing_literal_carries_no_probe() {
    let builder = crate::RegexBuilder::new("ReverseNoLiteralProbe", r"[a-z]*\z")
        .dialect(crate::dialect::Dialect::Rust)
        .force_backend(PlanBackend::Reverse);
    let (tokens, facts) = builder
        .build_reporting()
        .expect("forcing the reverse backend on a bare end-anchored pattern must succeed");
    assert!(
        facts
            .backends
            .iter()
            .any(|attempt| attempt.backend == PlanBackend::Reverse && attempt.outcome.is_ok()),
        "the primary portfolio must compare the reverse candidate"
    );
    let out = tokens.to_string();
    assert!(
        !out.contains("suffix_found"),
        "a pattern with no required trailing literal must not carry the probe: {out}"
    );
}

/// Gap 3: the general end-anchored `count()` fallback used to re-scan the
/// haystack from byte zero with the forward continuation-passing engine even
/// when a bounded reverse candidate was available for the very same
/// pattern. When `opts.reverse()` succeeds, `RegexCountBody::EndAnchored`'s
/// `run_from(bytes, 0)` call is replaced with
/// `RegexCountBody::EndAnchoredReverse`'s call into a sibling module built
/// from `emit_reverse_count`, so `count()` pays for one backward walk
/// instead of one forward-from-zero attempt.
///
/// The ambiguous unbounded prefix is the kind of shape whose old generic
/// end-count fallback could rescan forward from byte zero. Ordinary planning
/// must now expose a bounded reverse route for both the primary operation and
/// count, regardless of whether count reaches it through the primary reverse
/// module or its own `ReverseAutomaton` candidate.
#[test]
fn end_anchored_count_routes_through_the_reverse_backend_when_available() {
    let builder = crate::RegexBuilder::new("CountReverseRouted", r"(?:a|aa)*\z")
        .dialect(crate::dialect::Dialect::Rust);
    let analyzed = builder.analyze().expect("pattern compiles");
    assert!(
        analyzed.ctx.reverse().is_some(),
        "the reverse backend must be structurally eligible for this pattern"
    );
    let facts = builder.codegen_facts().expect("pattern compiles");
    assert!(
        facts
            .backends
            .iter()
            .any(|attempt| attempt.backend == PlanBackend::Reverse && attempt.outcome.is_ok()),
        "the primary portfolio must compare the reverse candidate"
    );
    assert!(
        matches!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Reverse | CountKernel::ReverseAutomaton)
        ),
        "count must select a reverse candidate as its authoritative plan: {:?}",
        facts.plans.count
    );
    assert_ne!(facts.plans.count.candidate, CandidateSource::EveryPosition);

    let (tokens, _) = builder.build_reporting().expect("pattern compiles");
    let out = tokens.to_string();
    assert!(
        out.contains("find_start"),
        "count() must execute a reverse walk rather than the forward-from-zero fallback: {out}"
    );
}

#[test]
fn p12_probe_remaining_count_fixtures() {
    for pattern in [
        r"; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\s{0,5}|\s{0,5})Build",
        r"(?:foo)?bar[0-9]+",
        r"((?:a|aa)+)z",
        r"(foo|bar)[a-z]+",
        r"[a-z]+@[a-z]+",
        r"(?:foo.*bar)",
        r"",
        r"a*",
        r"(a*)*",
    ] {
        let facts = crate::RegexBuilder::new("Probe", pattern)
            .bytes(true)
            .unicode(false)
            .codegen_facts()
            .expect("pattern compiles");
        eprintln!(
            "{pattern:?}: {:?} {:?}",
            facts.plans.count.backend,
            facts.operations.count().backends
        );
    }
}

/// The other half of gap 3: with the reverse candidate structurally
/// unavailable (`heuristics(false)` disables it, the same switch
/// `reverse_attempt` itself checks), `count()` must fall back to the
/// original `RegexCountBody::EndAnchored` body rather than emit a module it
/// cannot use.
#[test]
fn end_anchored_count_falls_back_without_a_reverse_candidate() {
    let builder = crate::RegexBuilder::new("CountReverseUnavailable", r"x+needle[a-z]*\z")
        .dialect(crate::dialect::Dialect::Rust)
        .heuristics(false);
    let analyzed = builder.analyze().expect("pattern compiles");
    assert!(
        analyzed.ctx.reverse().is_none(),
        "heuristics(false) must disable the reverse candidate, matching reverse_attempt's own guard"
    );

    let (tokens, _) = builder.build_reporting().expect("pattern compiles");
    let out = tokens.to_string();
    assert!(
        !out.contains("_end_count"),
        "count() must not reference the reverse-backed module when no reverse candidate exists: {out}"
    );
}

#[test]
fn an_end_anchored_alternative_emits_a_constant_time_final_class_guard() {
    let (tokens, facts) = crate::RegexBuilder::new("ExtensionFilter", r".+\.(yaml|md)$")
        .dialect(crate::dialect::Dialect::Rust)
        .bytes(true)
        .unicode(false)
        .build_reporting()
        .expect("pattern compiles");

    assert_eq!(facts.plans.count.anchor, AnchorPlan::End);
    let end_count = facts
        .operations
        .count()
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::CountKernel(CountKernel::EndAnchored))
        .expect("the selected end-count lowering is reported");
    assert_eq!(end_count.complexity, ComplexityBound::LinearBytes);
    let out = tokens.to_string();
    assert!(
        out.contains("impl_regex ! (@ ltr_span_memo"),
        "the public count method must call the selected count lowering: {out}"
    );
    let final_guard = out
        .find("bytes [bytes . len () - 1]")
        .expect("count checks the final byte");
    let required_scan = out
        .find("run_forward")
        .expect("the ordinary forward scan remains as a fallback");
    assert!(
        final_guard < required_scan,
        "the constant-time rejection must precede the linear scan: {out}"
    );
}

#[test]
fn an_end_z_final_class_guard_checks_both_legal_match_ends() {
    let tokens = crate::RegexBuilder::new("FinalNewline", r".+(x|\n)$")
        .dialect(crate::dialect::Dialect::Pcre)
        .bytes(true)
        .unicode(false)
        .build()
        .expect("pattern compiles")
        .to_string();

    assert!(tokens.contains("bytes [bytes . len () - 1]"), "{tokens}");
    assert!(tokens.contains("bytes . len () - 1 - 1"), "{tokens}");
    assert!(
        tokens.contains("bytes . last () == :: core :: option :: Option :: Some (& 10)"),
        "{tokens}"
    );
}

#[test]
fn an_ambiguous_end_count_carries_the_runtime_matchers_bound() {
    let builder = crate::RegexBuilder::new("AmbiguousEndCount", r"(a|aa)*b$")
        .dialect(crate::dialect::Dialect::Rust)
        .bytes(true)
        .unicode(false);
    let analyzed = builder.analyze().expect("pattern compiles");
    let expected = CpsWorkBound::of(&analyzed.root).complexity();
    assert!(
        !expected.per_byte_worst_case_is_proven(),
        "the ordinary runtime matcher does not prove a linear end-count bound"
    );

    let facts = builder.codegen_facts().expect("pattern compiles");
    let attempt = facts
        .operations
        .count()
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::CountKernel(CountKernel::EndAnchored))
        .expect("the matcher-backed end-count lowering is compared");
    assert_eq!(attempt.complexity, expected);
    assert_ne!(attempt.complexity, ComplexityBound::LinearBytes);
}

#[test]
fn an_end_guard_does_not_cross_a_variable_width_captured_prefix() {
    let builder = crate::RegexBuilder::new("CapturedSuffix", r"X(a*b)$")
        .dialect(crate::dialect::Dialect::Rust)
        .bytes(true)
        .unicode(false);
    let analyzed = builder.analyze().expect("pattern compiles");
    assert_eq!(
        analyzed.ctx.required_facts.trailing_literal.as_deref(),
        Some("b")
    );

    let tokens = builder
        .force_backend(PlanBackend::Reverse)
        .build()
        .expect("pattern compiles")
        .to_string();
    assert!(
        tokens.contains("checked_sub (1)") && tokens.contains("(98 ..= 98)"),
        "the reverse probe must check only the proven final byte: {tokens}"
    );
    assert!(
        !tokens.contains("b\"Xb\""),
        "the reverse probe must not cross the variable-width capture: {tokens}"
    );
}

#[test]
fn a_simple_delimited_span_selects_the_linear_count_lowering() {
    for (name, pattern, dialect) in [
        ("QuotedSpan", r#""[^"]*""#, crate::dialect::Dialect::Rust),
        (
            "AtomicQuotedSpan",
            r#"(?>"[^"]*")"#,
            crate::dialect::Dialect::Pcre,
        ),
        (
            "CapturedQuotedSpan",
            r#"("[^"]*")"#,
            crate::dialect::Dialect::Rust,
        ),
        (
            "NestedWrappedQuotedSpan",
            r#"(?>(("[^"]*")))"#,
            crate::dialect::Dialect::Pcre,
        ),
    ] {
        let (tokens, facts) = crate::RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .build_reporting()
            .expect("pattern compiles");

        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(CountKernel::Record)
        );
        let selected = facts
            .operations
            .count()
            .backends
            .iter()
            .find(|attempt| attempt.outcome.is_ok())
            .expect("count has a selected lowering");
        assert_eq!(selected.complexity, ComplexityBound::LinearBytes);

        let count = tokens
            .to_string()
            .split("pub fn count")
            .last()
            .expect("the matcher emits count")
            .to_owned();
        assert!(
            count.contains("count_delimited (bytes"),
            "the count operation should use delimiter scans for {pattern}: {count}"
        );
        assert!(
            !count.contains("count_delimited_fields"),
            "the generic field validator should not win for {pattern}: {count}"
        );
    }
}

#[test]
fn delimiter_count_declines_classes_with_extra_exclusions() {
    for builder in [
        crate::RegexBuilder::new("UnicodeExtraExclusion", r#""[^"é]*""#),
        crate::RegexBuilder::new("AtomicUnicodeExtraExclusion", r#"(?>"[^"é]*")"#)
            .dialect(crate::dialect::Dialect::Pcre),
        crate::RegexBuilder::new("ByteExtraExclusion", r#""[^"\x80]*""#)
            .bytes(true)
            .unicode(false),
        crate::RegexBuilder::new("CapturedByteExtraExclusion", r#"("[^"\x80]*")"#)
            .bytes(true)
            .unicode(false),
    ] {
        let tokens = builder.build().expect("pattern compiles").to_string();
        let count = tokens
            .split("pub fn count")
            .last()
            .expect("the matcher emits count");
        assert!(
            !count.contains("count_delimited (bytes"),
            "the byte delimiter kernel cannot validate the extra exclusion: {count}"
        );
    }
}

#[test]
fn a_hybrid_dfa_count_uses_a_rare_mandatory_byte_guard() {
    let (tokens, facts) = crate::RegexBuilder::new(
        "CandidateDense",
        r"; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\s{0,5}|\s{0,5})Build",
    )
    .bytes(true)
    .unicode(false)
    .build_reporting()
    .expect("pattern compiles");

    assert_eq!(facts.strategy, SearchStrategy::Dfa);
    assert_eq!(facts.plans.find.backend, PlanBackend::Dfa);
    assert_eq!(facts.plans.count.backend, PlanBackend::Dfa);
    let out = tokens.to_string();
    assert!(
        out.contains("impl_regex ! (@ ltr_span_memo"),
        "the public count method must call the guarded count lowering: {out}"
    );
    let count = out
        .split("pub fn count")
        .last()
        .expect("the matcher emits count");
    let guard = count
        .find("contains_byte")
        .expect("count checks its rare mandatory byte");
    let dfa = count
        .find("count_spans")
        .expect("count falls through to the hybrid DFA span finder");
    assert!(
        guard < dfa,
        "the mandatory-byte rejection must precede the DFA walk: {count}"
    );
    assert!(count.contains("59u8"), "the mandatory byte is ';': {count}");
}

/// A forced backend's portfolio entry is priced by that backend's own
/// candidate, not by the pattern's forward selection score. The two answer
/// different questions -- what this attempt would run at, versus which
/// candidate the pattern's own analysis chose -- and reporting the second as
/// the first made `backends.chosen`'s entry describe a candidate the forced
/// lowering never priced.
#[test]
fn a_forced_backends_portfolio_entry_is_priced_by_its_own_candidate() {
    let builder = crate::RegexBuilder::new("ForcedNfaCost", "needle")
        .dialect(crate::dialect::Dialect::Rust)
        .force_backend(PlanBackend::Nfa);
    let analyzed = builder.analyze().expect("pattern analyzes");
    let expected = crate::emit::regex::nfa_plan_candidate(
        analyzed
            .ctx
            .nfa()
            .expect("the forced Pike backend is structurally eligible"),
    )
    .cost;
    let facts = builder.codegen_facts().expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    let attempt = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Nfa)
        .expect("the forced backend records its own attempt");
    let cost = attempt.outcome.expect("the force took effect");
    // The Pike-VM floor scans every position with no candidate filter, which
    // is what its candidate is scored as.
    assert_eq!(cost, expected);
    // The pattern's own selection is a literal scan, which is a different
    // (and cheaper) candidate -- and is still what `score` reports, so the
    // top-level compatibility surface is unchanged.
    assert_eq!(facts.score, analyzed_selection("ForcedNfaCost", "needle"));
    assert_ne!(
        facts.score, cost,
        "the portfolio must not report the pattern's forward selection as the forced \
         backend's own price"
    );
    // Each operation prices its own candidate rather than copying the
    // top-level compatibility score.
    let find = facts.operations.find().backends;
    let find_cost = find
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Nfa)
        .and_then(|attempt| attempt.outcome.ok())
        .expect("find reports the forced Pike candidate");
    assert!(
        find_cost.total < cost.total,
        "the operation-specific anchored candidate should be cheaper than the \
         top-level unfiltered compatibility candidate"
    );
}

/// The pattern's own selected-candidate score, for the assertion above.
fn analyzed_selection(name: &str, pattern: &str) -> PlanScore {
    crate::RegexBuilder::new(name, pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .analyze()
        .expect("pattern compiles")
        .ctx
        .required_facts
        .selection
}

#[test]
fn a_count_suffix_calls_its_sibling_helper_module() {
    let (tokens, _) = crate::RegexBuilder::new(
        "OptionalPrefixSuffix",
        r"(?s)(.+ )?(?<preview>([a-z0-9]+-)+)?(?<chapter>[1-9][0-9]*)(?<section>[0-9a-z_.]*)( .*)?$",
    )
    .dialect(crate::dialect::Dialect::Rust)
    .build_reporting()
    .expect("pattern compiles");
    let out = tokens.to_string();

    assert!(
        out.contains("self :: __regexity_optionalprefixsuffixcountonly :: is_match"),
        "the count operation must call its sibling helper module: {out}"
    );
    assert!(
        !out.contains("super :: __regexity_optionalprefixsuffixcountonly :: is_match"),
        "the count operation must not escape the matcher module: {out}"
    );
}

#[test]
fn a_non_ascii_byte_literal_set_uses_a_raw_byte_prefilter() {
    let builder = crate::RegexBuilder::new(
        "HighByteDates",
        r"[\xFF](?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve)",
    )
    .bytes(true);
    let (tokens, facts) = builder.build_reporting().expect("pattern compiles");

    assert_eq!(facts.strategy, SearchStrategy::Literal);
    assert_eq!(facts.plans.find.backend, PlanBackend::Literal);
    let out = tokens.to_string();
    assert!(
        out.contains(r#"Substring :: new (b"\xFF")"#),
        "byte-mode literals must use their raw-byte encoding: {out}"
    );
    assert!(
        !out.contains(r#"b"\xC3\xBF""#),
        "byte-mode literals must not be UTF-8 encoded: {out}"
    );
}

#[test]
fn scoped_case_modifier_reroutes_without_an_exact_byte_prefilter() {
    let builder =
        crate::RegexBuilder::new("ScopedCaseModifierSuffix", r"((?-i:c{3}|\B\p{Lu})|(?:a)+)b")
            .dialect(crate::dialect::Dialect::Python)
            .case_insensitive(true);
    let (tokens, facts) = builder.build_reporting().expect("pattern compiles");
    let out = tokens.to_string();

    assert_eq!(facts.strategy, SearchStrategy::None);
    assert!(
        !out.contains("contains_byte (bytes , from , 98u8)"),
        "a folded required literal cannot use an exact-byte rejection guard: {out}"
    );
}

/// P14: `bounded_floor`'s admission test used to be "is any polynomial degree
/// provable at all", so a chained-ambiguity pattern with a genuine work bound
/// still selected the continuation-passing matcher unconditionally. It must
/// keep doing so once a memo table actually protects the ambiguity driving
/// the degree -- rerouting a memo-protected candidate to the Pike floor would
/// be the identical over-eager-floor regression `emitted_cps_is_bounded`'s
/// own docs record costing `rebar/noqa-real` 604x.
#[test]
fn a_memo_protected_polynomial_degree_keeps_the_continuation_passing_matcher() {
    let pattern = r".*a.*b";
    let node = parse(pattern, RegexOptions::NONE).unwrap().root;
    assert_eq!(
        crate::emit::CpsWorkBound::of(&node),
        crate::emit::CpsWorkBound::Polynomial { degree: 3 }
    );
    let facts = crate::RegexBuilder::new("MemoProtected", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .codegen_facts()
        .expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert!(
        facts.memoized,
        "a degree-three chained-ambiguity pattern is exactly the shape the \
         memo-placement pass exists to protect"
    );
}

/// P14: a *finite* loop whose body can partition the same span combinatorially
/// many ways (variable width, `has_bounded_partition_ambiguity`) is now folded
/// into [`CpsWorkBound::Unbounded`], so the primary matcher's own safety floor
/// reroutes it exactly like the unbounded general-loop shape it already
/// covered -- this is the "loop nesting"/"candidate count" gap P14 names.
#[test]
fn a_bounded_partition_ambiguous_loop_reroutes_through_the_pike_floor() {
    // Eight two-letter branches over a {20,60} repeat give the eager DFA tier
    // a state count past its budget (so it declines and drops out of the
    // portfolio entirely), while the variable-width partition ambiguity
    // (`has_bounded_partition_ambiguity`) still makes `CpsWorkBound::of`
    // report `Unbounded` -- so this is the one shape in this gap that also
    // exercises the floor end to end, rather than only the analysis.
    let pattern = r"\A(?:ab|ba|bc|cb|cd|dc|de|ed){20,60}z\z";
    let node = parse(pattern, RegexOptions::NONE).unwrap().root;
    assert_eq!(
        crate::emit::CpsWorkBound::of(&node),
        CpsWorkBound::Unbounded
    );
    let facts = crate::RegexBuilder::new("BoundedPartition", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .codegen_facts()
        .expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    let attempt = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Cps)
        .expect("the declined continuation-passing attempt is still reported");
    assert_eq!(attempt.outcome, Err(BackendDecline::UnboundedWorstCase));
}

/// The fixed-width counterpart of the test above: a finite loop whose body
/// cannot vary in width but still offers more than one way to match it
/// ([`has_unproven_bounded_loop`]) reroutes identically.
#[test]
fn a_bounded_fixed_width_ambiguous_loop_reroutes_through_the_pike_floor() {
    let pattern = r"\A(?:(a.)|(.a)){4,8}b\z";
    let node = parse(pattern, RegexOptions::NONE).unwrap().root;
    assert_eq!(
        crate::emit::CpsWorkBound::of(&node),
        CpsWorkBound::Unbounded
    );
    let facts = crate::RegexBuilder::new("BoundedFixedWidth", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .codegen_facts()
        .expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    let attempt = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Cps)
        .expect("the declined continuation-passing attempt is still reported");
    assert_eq!(attempt.outcome, Err(BackendDecline::UnboundedWorstCase));
}

/// P14 (requirement 1): a *bare polynomial* degree (not
/// [`CpsWorkBound::Unbounded`]) above the linear baseline reroutes the shared
/// primary route -- `is_match`/`find`/`captures` and everything that answers
/// through the same chosen backend -- to the Pike-VM floor exactly as the
/// unbounded-ambiguity shape already does, because
/// [`ComplexityBound::PolynomialBytes`] never satisfies any operation's
/// [`ComplexityFloor::ProvenPerByte`] at *any* degree (see
/// `ComplexityBound::per_byte_worst_case_is_proven`) -- the real per-operation
/// floor this reroute is gated by, not a `degree <= 2` heuristic.
/// `(?:a|b).*c` is unanchored (so [`CpsWorkBound::of`]'s baseline is 2), has
/// no chained ambiguity beyond that baseline (so its degree is exactly 2,
/// bare -- neither memoized nor eligible for a haystack-size band, see the
/// banded-dispatch test below for a pattern where that band *does* pay), and
/// is small enough that no eager DFA/prefilter tier intercepts it first, so
/// [`CpsWorkBound::of`]'s degree is what reaches [`PlanBackend::Cps`]'s
/// declined attempt unmodified.
#[test]
fn a_quadratic_primary_find_and_captures_reroutes_to_the_pike_floor() {
    let pattern = r"(?:a|b).*c";
    let node = parse(pattern, RegexOptions::NONE).unwrap().root;
    assert_eq!(
        crate::emit::CpsWorkBound::of(&node),
        CpsWorkBound::Polynomial { degree: 2 }
    );
    let facts = crate::RegexBuilder::new("QuadraticPrimaryReroute", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .codegen_facts()
        .expect("pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert!(
        !facts.memoized,
        "no ambiguity point needed placing here -- the reroute itself is \
         what bounds this pattern, not a memo table"
    );
    let cps_attempt = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Cps)
        .expect("the declined continuation-passing attempt is still reported");
    assert_eq!(cps_attempt.outcome, Err(BackendDecline::UnboundedWorstCase));
    assert_eq!(
        cps_attempt.complexity,
        ComplexityBound::PolynomialBytes { degree: 2 }
    );
    // `find` and `captures` both answer through the shared primary route, so
    // both must have rerouted identically -- neither one's own
    // `ComplexityFloor::ProvenPerByte` admits a bare polynomial either.
    assert_eq!(facts.operations.find().plan.backend, PlanBackend::Nfa);
    assert_eq!(
        facts.operations.find().floor,
        ComplexityFloor::ProvenPerByte
    );
    assert_eq!(facts.operations.captures().plan.backend, PlanBackend::Nfa);
    assert_eq!(
        facts.operations.captures().floor,
        ComplexityFloor::ProvenPerByte
    );
    assert!(!facts.operations.find().dispatch.banded);
}

/// P14 (requirement 1's exemption): [`RegexOperation::Anchored`] alone may
/// keep [`ComplexityFloor::ProvenPolynomial`], because it attempts exactly
/// one caller-supplied position rather than searching for one (see
/// `RegexOperation::complexity_floor`'s docs) -- so its own operation plan
/// and portfolio must stay independent of whatever this floor reroutes the
/// shared *search* route to. Same pattern as the reroute test above, which
/// is exactly the point: `find`/`captures` reroute to `Nfa` while `anchored`
/// is untouched, proving the exemption is a genuine architectural
/// independence rather than merely "this pattern never triggers the floor".
#[test]
fn an_anchored_operation_keeps_its_own_plan_through_a_primary_reroute() {
    let pattern = r"(?:a|b).*c";
    let facts = crate::RegexBuilder::new("AnchoredExemptFromReroute", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .codegen_facts()
        .expect("pattern compiles");
    // The primary route did reroute -- otherwise this test would not be
    // exercising the exemption at all.
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert_eq!(facts.operations.find().plan.backend, PlanBackend::Nfa);
    // `anchored` did not follow it.
    assert_eq!(facts.operations.anchored().plan.backend, PlanBackend::Cps);
    assert_eq!(
        facts.operations.anchored().floor,
        ComplexityFloor::ProvenPolynomial
    );
    assert!(!facts.operations.anchored().dispatch.banded);
    assert_eq!(
        facts
            .operations
            .anchored()
            .dispatch
            .iter()
            .next()
            .map(|arm| arm.backend),
        Some(PlanBackend::Cps)
    );
    // `RegexOperation::Anchored`'s own attempt is untouched by the reroute's
    // synthetic `Cps -> Err(UnboundedWorstCase)` entry: it never compared
    // against that decline in the first place.
    let anchored_attempt = facts
        .operations
        .anchored()
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Cps)
        .expect("anchored's own Cps attempt is reported");
    assert!(anchored_attempt.outcome.is_ok());
}

/// P14 (requirement 2): a bare polynomial degree may still keep
/// [`PlanBackend::Cps`] over a *bounded* haystack-size band when
/// [`CpsWorkBound::work_bound`] proves that band's maximum length bounds this
/// candidate's total work no worse than the Pike floor's own worst case
/// there (P13's `plan_regimes`/`BandCandidate` admission,
/// `banded_primary_dispatch`) -- rather than flooring every haystack length
/// to the Pike program the way the unbanded reroute above does. `c{300}`
/// inflates the Pike program's own state count (and so its per-byte worst
/// case) well past what `(?:a|b).*c{300}` needs anywhere near
/// [`SHORT_BAND_MAX_LEN`], which is what makes the short band worth a
/// generated branch for this pattern where it was not for the plain
/// `(?:a|b).*c` above.
#[test]
fn a_bounded_small_haystack_arm_dispatches_and_hands_off_above_the_band() {
    let pattern = r"(?:a|b).*c{300}";
    let node = parse(pattern, RegexOptions::NONE).unwrap().root;
    assert_eq!(
        crate::emit::CpsWorkBound::of(&node),
        CpsWorkBound::Polynomial { degree: 2 }
    );
    let (tokens, facts) = crate::RegexBuilder::new("BandedPrimaryArm", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .build_reporting()
        .expect("pattern compiles");
    let dispatch = facts.operations.find().dispatch;
    assert!(
        dispatch.banded,
        "the short band's Pike-VM ceiling ({} states over {SHORT_BAND_MAX_LEN} \
         bytes) must be provably worse than CPS's own degree-2 ceiling there \
         for this pattern to be worth a generated branch",
        facts
            .backends
            .iter()
            .find(|attempt| attempt.backend == PlanBackend::Nfa)
            .map_or(0, |attempt| match attempt.complexity {
                ComplexityBound::LinearBytesTimesStates { states } => states,
                _ => 0,
            })
    );
    assert_eq!(dispatch.arm_count(), 2);
    let mut arms = dispatch.iter();
    let short = arms.next().expect("short arm");
    assert_eq!(short.band, SizeBand::Short);
    assert_eq!(short.backend, PlanBackend::Cps);
    assert_eq!(short.max_len, Some(SHORT_BAND_MAX_LEN));
    let long = arms.next().expect("long arm");
    assert_eq!(long.band, SizeBand::Long);
    assert_eq!(long.backend, PlanBackend::Nfa);
    assert_eq!(long.max_len, None);
    // The reported top-level `backends.chosen` still names the unbounded
    // band's own winner -- it is the band-independent answer -- while the
    // emitted tokens actually generate both arms and a compile-time length
    // compare between them, which is what "dispatches, then hands off above
    // the band" means operationally rather than only in the facts.
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    let out = tokens.to_string();
    assert!(
        out.contains(&format!("{} u8", SHORT_BAND_MAX_LEN))
            || out.contains(&SHORT_BAND_MAX_LEN.to_string()),
        "the generated dispatch must branch on the short band's compile-time \
         threshold: {out}"
    );
    assert!(
        out.contains("Short") && out.contains("Long"),
        "both banded arms must be spliced into the emitted module: {out}"
    );
}

/// P14 (requirement 4, memo scope): [`bounded_floor`]'s memo exemption
/// (`CpsWorkBound::Polynomial { .. } if facts.memoized => return None`) is
/// only sound because the placed memo table's *scope* already covers every
/// candidate retry the ambiguity can drive, not merely the one search call
/// that first placed it -- `emit_regex`'s own `run_from` declares
/// `let mut memo = Memo::new(...)` once, *before* the start-position loop,
/// and reuses it across every retried start (see that declaration's own doc
/// comment: "The memo outlives the start-position loop on purpose"). A memo
/// table scoped per-attempt instead would let an unanchored ambiguous search
/// redo the same suffix's failed work at every start position it retries --
/// exactly the quadratic-in-retries blowup a per-call table would reintroduce
/// -- so this asserts the shape of what is emitted rather than only
/// restating the claim: the declaration must precede, not sit inside, the
/// retry loop that calls `entry`/`run_forward`.
#[test]
fn memo_scope_covers_every_candidate_retry_not_just_the_first() {
    let pattern = r".*a.*b";
    let facts = crate::RegexBuilder::new("MemoScopeCoversRetries", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .codegen_facts()
        .expect("pattern compiles");
    assert!(
        facts.memoized,
        "this degree-three pattern must have placed a memo point"
    );
    let tokens = crate::RegexBuilder::new("MemoScopeCoversRetriesTokens", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .build()
        .expect("pattern compiles")
        .to_string();
    let memo_decl = tokens
        .find("Memo :: new")
        .expect("a memo table is declared for a memoized pattern");
    let run_forward = tokens
        .find("run_forward")
        .expect("the start-position retry loop is emitted");
    assert!(
        memo_decl < run_forward,
        "the memo table must be declared before the retry loop that reuses \
         it across every candidate start position, not inside or after it: \
         {tokens}"
    );
}

/// P14 (requirement 4, recursion depth): native CPS recursion depth is
/// bounded independently of haystack length only for the loop shapes
/// `emit::emitter::loops` can drive by iteration or an explicit frame stack
/// (see `regress_loop_stack_depth.rs`/`regress_frame_stack_loop.rs`'s
/// integration coverage over a megabyte-scale haystack, and this crate's own
/// `Trail`/`Rollback`-based drivers). For the one shape that cannot be
/// flattened -- an *unbounded* loop whose body has a genuine choice point
/// [`has_choice_point`] declares unresolved (ambiguous branches of different
/// widths, so re-entry truly has a second answer with no arithmetic walk-back
/// to replace the frame) -- native recursion depth *would* be proportional to
/// haystack length, which is exactly the
/// [`crate::emit::analysis::has_unproven_general_loop`] shape
/// [`CpsWorkBound::Unbounded`] exists to name and this floor exists to
/// reroute. `^(?:a|ab)+$` is that shape: unlike `^(?:ab|ac)+$` (whose common
/// prefix and single-character tail let `reduce` fold the alternation into
/// `a[bc]`, a choice-free class the floor never needs to touch), `a` and `ab`
/// differ in width as well as content, so no such fold applies and the
/// ambiguity survives reduction -- proving the floor's reroute is reached by
/// an actual native-recursion hazard rather than by a shape reduction had
/// already made moot.
#[test]
fn an_unfoldable_ambiguous_unbounded_loop_reroutes_so_recursion_stays_bounded() {
    let foldable = r"^(?:ab|ac)+$";
    let node = parse(foldable, RegexOptions::NONE).unwrap().root;
    let reduced = reduce(node, Dir::Forward);
    assert_eq!(
        crate::emit::CpsWorkBound::of(&reduced),
        CpsWorkBound::Polynomial { degree: 1 },
        "reduce folds this pattern's alternation into a choice-free class, \
         so it never reaches the floor at all -- the contrast the next \
         pattern needs"
    );

    let pattern = r"^(?:a|ab)+$";
    let node = parse(pattern, RegexOptions::NONE).unwrap().root;
    let reduced = reduce(node, Dir::Forward);
    assert_eq!(
        crate::emit::CpsWorkBound::of(&reduced),
        CpsWorkBound::Unbounded,
        "`a` and `ab` differ in width, so no class fold applies and the \
         choice point genuinely survives reduction"
    );
    let facts = crate::RegexBuilder::new("UnfoldableAmbiguousLoop", pattern)
        .dialect(crate::dialect::Dialect::Rust)
        .codegen_facts()
        .expect("pattern compiles");
    assert_eq!(
        facts.backends.chosen,
        PlanBackend::Nfa,
        "a native recursion depth proportional to haystack length must be \
         floored to the Pike-VM's O(bytes x states) walk instead"
    );
    let cps_attempt = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Cps)
        .expect("the declined continuation-passing attempt is still reported");
    assert_eq!(cps_attempt.outcome, Err(BackendDecline::UnboundedWorstCase));
}
