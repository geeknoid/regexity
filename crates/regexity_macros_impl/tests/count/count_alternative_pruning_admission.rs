//! Admission must affect the actual public Count entry, not unused helper text.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{CodegenFacts, PlanBackend, RegexBuilder, RegexOperation};

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn emitted(builder: RegexBuilder) -> (String, CodegenFacts) {
    let (tokens, facts) = builder
        .build_reporting()
        .expect("admission fixture compiles");
    (tokens.to_string(), facts)
}

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
fn count_bodies(source: &str) -> Vec<&str> {
    source
        .match_indices("pub fn count (")
        .map(|(start, _)| {
            let start = start + source[start..].find('{').expect("Count body");
            let mut depth = 0;
            for (offset, character) in source[start..].char_indices() {
                match character {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            return &source[start..=start + offset];
                        }
                    }
                    _ => {}
                }
            }
            panic!("unterminated Count entry")
        })
        .collect()
}

#[test]
fn disjoint_optional_affixes_reduce_only_actual_default_count_literals() {
    let reduced = |builder| {
        let (source, _) = emitted(builder);
        let selected = count_bodies(&source).iter().any(|body| {
            body.contains("INDEPENDENT_LITERAL_0") && !body.contains("Substring :: new (b\"-")
        });
        (selected, source)
    };
    for pattern in [r"-?(?:alpine|willow|maple)", r"-?(?:spruce|fir)-?"] {
        let (selected, source) = reduced(RegexBuilder::new("OptionalAffixCount", pattern));
        assert!(selected, "{pattern}: {source}");
    }
    let pattern = r"-?(?:alpine|willow|maple)";
    for builder in [
        RegexBuilder::new("OptionalAffixCount", pattern).heuristics(false),
        RegexBuilder::new("OptionalAffixCount", pattern).bytes(true),
        RegexBuilder::new("OptionalAffixCount", pattern).force_backend(PlanBackend::Cps),
        RegexBuilder::new("OptionalAffixCount", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("OptionalAffixCount", r"-?(?:scat|cat)"),
        RegexBuilder::new("OptionalAffixCount", r"-?(?:a-b|c-d)"),
        RegexBuilder::new("OptionalAffixCount", r"-?(?:alpine|willow|maple)\b"),
        RegexBuilder::new("OptionalAffixCount", r"-(?:alpine|willow|maple)"),
    ] {
        let (selected, source) = reduced(builder);
        assert!(!selected, "{source}");
    }
}

#[test]
fn repeated_unicode_prefix_counts_check_independent_required_classes() {
    let guarded = |builder| {
        let (source, _) = emitted(builder);
        count_bodies(&source)
            .iter()
            .any(|body| body.contains("REQUIRED_CLASS_LEADS"))
    };
    for pattern in [
        r"(?:αβ|γδ)+\s*[:]*\s+(\d+(?:-\d+)?)",
        r"(?:αβ|γδε?)+\s*[:]*\s+(\d+(?:-\d+)?)",
    ] {
        assert!(guarded(RegexBuilder::new("UnicodeClassGuard", pattern)));
    }
    let pattern = r"(?:αβ|γδ)+\s+\d+";
    for builder in [
        RegexBuilder::new("UnicodeClassGuard", pattern).heuristics(false),
        RegexBuilder::new("UnicodeClassGuard", pattern).dialect(Dialect::Go),
        RegexBuilder::new("UnicodeClassGuard", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("UnicodeClassGuard", r"(?:αβ|γδ)*\s*\d*"),
        RegexBuilder::new("UnicodeClassGuard", r"(?:ab|cd)+\s+\d+"),
    ] {
        assert!(!guarded(builder));
    }
}

#[test]
fn mixed_anchor_count_guards_reuse_the_implied_single_literal() {
    let single_guard = |builder| {
        let (source, _) = emitted(builder);
        let selected = count_bodies(&source).iter().any(|body| {
            body.contains("static REQUIRED_LITERAL :")
                && body.contains("Substring :: new_count_prefix")
                && body.contains("find_with_probe")
                && !body.contains("static REQUIRED_LITERALS :")
        });
        (selected, source)
    };
    for pattern in [r"^if | if ", r"^go | go "] {
        let (selected, source) = single_guard(RegexBuilder::new("MixedAnchorGuard", pattern));
        assert!(selected, "{pattern:?}: {:?}", count_bodies(&source));
    }
    let pattern = r"^if | if ";
    for builder in [
        RegexBuilder::new("MixedAnchorGuard", pattern).heuristics(false),
        RegexBuilder::new("MixedAnchorGuard", pattern).bytes(true),
        RegexBuilder::new("MixedAnchorGuard", pattern).dialect(Dialect::Go),
        RegexBuilder::new("MixedAnchorGuard", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("MixedAnchorGuard", r"^if | else "),
    ] {
        let (selected, source) = single_guard(builder);
        assert!(!selected, "{:?}", count_bodies(&source));
    }
}

#[test]
fn ascii_identifier_tails_skip_words_only_in_positive_boundary_counts() {
    let skips_words = |builder| {
        let (source, _) = emitted(builder);
        count_bodies(&source).iter().any(|body| {
            body.contains("fn count_ascii_word_tail")
                && body.contains("count_ascii_word_tail (bytes)")
        })
    };
    let pattern = r"\b[A-Za-z_][A-Za-z0-9_.]*\b";
    assert!(skips_words(RegexBuilder::new("AsciiTail", pattern)));
    assert!(skips_words(RegexBuilder::new(
        "AsciiTail",
        r"\b[A-Za-z_][A-Za-z0-9_.-]*\b",
    )));
    for builder in [
        RegexBuilder::new("AsciiTail", pattern).heuristics(false),
        RegexBuilder::new("AsciiTail", pattern).bytes(true),
        RegexBuilder::new("AsciiTail", pattern).dialect(Dialect::Java),
        RegexBuilder::new("AsciiTail", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("AsciiTail", r"\b[A-Za-z_][A-Za-z0-9_.]*\B"),
        RegexBuilder::new("AsciiTail", r"\b[A-Za-z_][A-Za-z_.]*\b"),
        RegexBuilder::new("AsciiTail", r"\b[A-Za-z_][A-Za-z0-9_.\x{a1}]*\b"),
    ] {
        assert!(!skips_words(builder));
    }
}

#[test]
fn repeated_whitespace_prefixes_bind_the_dfa_candidate_pair() {
    let guarded = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("COUNT_START_PAIR . get_or_init"))
    };
    for pattern in [
        r"( {2,})(?: [+*{?]|[^+*{?]|$)",
        r"(\t{3,})(?:\t[+?]|[^+?]|$)",
    ] {
        let (source, _) = emitted(RegexBuilder::new("WhitespacePair", pattern));
        assert!(guarded(&source), "{pattern:?}: {:?}", count_bodies(&source));
    }
    let pattern = r"( {2,})(?: [+*{?]|[^+*{?]|$)";
    for builder in [
        RegexBuilder::new("WhitespacePair", pattern).heuristics(false),
        RegexBuilder::new("WhitespacePair", pattern).bytes(true),
        RegexBuilder::new("WhitespacePair", pattern).dialect(Dialect::JavaScript),
        RegexBuilder::new("WhitespacePair", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("SingleSpace", r"( +)(?: [+*{?]|[^+*{?]|$)"),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn delimited_numeric_word_prefixes_bind_the_short_literal_guard() {
    let guarded = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("short_numeric_literal_prefix_present (bytes)"))
    };
    for pattern in [r"\.layers\.(\d+)\.", r"\.blocks\.(\d+)\."] {
        let (source, _) = emitted(RegexBuilder::new("NumericWord", pattern));
        assert!(guarded(&source), "{pattern:?}: {:?}", count_bodies(&source));
    }
    let pattern = r"\.layers\.(\d+)\.";
    for builder in [
        RegexBuilder::new("NumericWord", pattern).heuristics(false),
        RegexBuilder::new("NumericWord", pattern).bytes(true),
        RegexBuilder::new("NumericWord", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("OptionalDigits", r"\.layers\.(\d*)\."),
        RegexBuilder::new("DifferentSuffix", r"\.layers\.(\d+):"),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn required_whitespace_phrases_bind_the_short_context_guard() {
    let guarded = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("short_whitespace_marker_present (bytes)"))
    };
    for pattern in [
        r#""([^"]+)"\s+is not valid\s+"([^"]+)""#,
        r#""([^"]+)"\s+cannot be used\s+"([^"]+)""#,
    ] {
        let (source, _) = emitted(RegexBuilder::new("WhitespacePhrase", pattern));
        assert!(guarded(&source), "{pattern:?}: {:?}", count_bodies(&source));
    }
    let pattern = r#""([^"]+)"\s+is not valid\s+"([^"]+)""#;
    for builder in [
        RegexBuilder::new("WhitespacePhrase", pattern).heuristics(false),
        RegexBuilder::new("WhitespacePhrase", pattern).bytes(true),
        RegexBuilder::new("WhitespacePhrase", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("OptionalSpace", r#""([^"]+)"\s*is not valid\s+"([^"]+)""#),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn ascii_fenced_fields_bind_the_direct_counter() {
    let direct = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("count_ascii_fenced_field (bytes)"))
    };
    for pattern in [
        r"<D:href>([^<]*)</D:href>",
        r"<D:displayname>([^<]*)</D:displayname>",
        r"<chatusr>([^<]+)</chatusr>",
        r"<<x<<([^<]*)</>",
    ] {
        let (source, _) = emitted(RegexBuilder::new("FencedField", pattern));
        assert!(direct(&source), "{pattern:?}: {:?}", count_bodies(&source));
    }
    let pattern = r"<D:href>([^<]*)</D:href>";
    for builder in [
        RegexBuilder::new("FencedField", pattern).heuristics(false),
        RegexBuilder::new("FencedField", pattern).bytes(true),
        RegexBuilder::new("FencedField", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("BoundedFence", r"<D:href>([^<]{0,8})</D:href>"),
        RegexBuilder::new("WiderMinimum", r"<D:href>([^<]{2,})</D:href>"),
        RegexBuilder::new("MultipleExcluded", r"<D:href>([^<>]*)</D:href>"),
    ] {
        let (source, _) = emitted(builder);
        assert!(!direct(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn folded_field_separators_bind_the_short_pair_guard() {
    let guarded = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("short_delimited_separator_present (bytes)"))
    };
    for pattern in [
        r#"(?i)"areaPhoneId"\s*:\s*"\+([0-9]+)""#,
        r##"(?i)"accountId"\s*:\s*"#[0-9]+""##,
    ] {
        let (source, _) = emitted(RegexBuilder::new("FoldedField", pattern));
        assert!(guarded(&source), "{:?}", count_bodies(&source));
    }
    let pattern = r#"(?i)"areaPhoneId"\s*:\s*"\+([0-9]+)""#;
    for builder in [
        RegexBuilder::new("FoldedField", pattern).heuristics(false),
        RegexBuilder::new("FoldedField", pattern).bytes(true),
        RegexBuilder::new("FoldedField", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("NoPair", r#"(?i)"areaPhoneId"\s*:\s*"[0-9]+""#),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn folded_punctuation_prefixes_gate_short_dfa_guards() {
    let gated = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("if bytes . len () > 256 { { let bytes = & bytes [count_start ..] ;")
        })
    };
    for pattern in [r"(?i)<title>(.*?)</title>", r"(?i)<tr[^>]*>(.*?)</tr>"] {
        let (source, _) = emitted(RegexBuilder::new("FoldedTag", pattern));
        assert!(gated(&source), "{:?}", count_bodies(&source));
    }
    for builder in [
        RegexBuilder::new("ShortFoldedPrefix", r"(?i)<t[dh][^>]*>(.*?)</t[dh]>"),
        RegexBuilder::new("MixedFoldedPrefix", r"(?i)<t0>(.*?)</t0>"),
        RegexBuilder::new("FoldedTag", r"(?i)<title>(.*?)</title>").heuristics(false),
        RegexBuilder::new("FoldedTag", r"(?i)<title>(.*?)</title>").bytes(true),
        RegexBuilder::new("FoldedTag", r"(?i)<title>(.*?)</title>")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
    ] {
        let (source, _) = emitted(builder);
        assert!(!gated(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn greedy_line_delimiters_bind_the_line_pair_counter() {
    let accelerated = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("count_greedy_line_pairs (bytes)"))
    };
    for pattern in [r"\|(?P<var>.*)\|", r"\[(.*)\]"] {
        let (source, _) = emitted(RegexBuilder::new("LinePair", pattern));
        assert!(accelerated(&source), "{:?}", count_bodies(&source));
    }
    for builder in [
        RegexBuilder::new("LinePair", r"\|(.*)\|").heuristics(false),
        RegexBuilder::new("LinePair", r"\|(.*)\|").bytes(true),
        RegexBuilder::new("LinePair", r"\|(.*)\|")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("LinePair", r"\|(.+)\|"),
        RegexBuilder::new("LinePair", r"\|(.*?)\|"),
        RegexBuilder::new("LinePair", r"(?s)\|(.*)\|"),
    ] {
        let (source, _) = emitted(builder);
        assert!(!accelerated(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn sparse_narrow_prefixes_bind_the_cached_window_guard() {
    let accelerated = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("let required_first"))
    };
    for pattern in [r"\b[45]\d{2}\b", r"\b[67]\d{3}\b"] {
        let (source, _) = emitted(RegexBuilder::new("SparsePrefix", pattern));
        assert!(accelerated(&source), "{:?}", count_bodies(&source));
    }
    for builder in [
        RegexBuilder::new("SparsePrefix", r"\b[45]\d{2}\b").heuristics(false),
        RegexBuilder::new("SparsePrefix", r"\b[45]\d{2}\b").bytes(true),
        RegexBuilder::new("SparsePrefix", r"\b[45]\d{2}\b")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("SparsePrefix", r"\b[45]\d\b"),
        RegexBuilder::new("SparsePrefix", r"\b[45][ab]{2}\b"),
        RegexBuilder::new("SparsePrefix", r"\b[45][a-f][g-l]\b"),
    ] {
        let (source, _) = emitted(builder);
        assert!(!accelerated(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn unbounded_boundary_class_suffix_binds_the_required_predecessor_guard() {
    let accelerated = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("class_suffix_possible"))
    };
    for pattern in [r"\b\d+d\b", r"\b[a-c]+xyz\b"] {
        let (source, _) = emitted(RegexBuilder::new("Suffix", pattern));
        assert!(accelerated(&source), "{:?}", count_bodies(&source));
    }
    for builder in [
        RegexBuilder::new("Suffix", r"\b\d+d\b").heuristics(false),
        RegexBuilder::new("Suffix", r"\b\d+d\b").bytes(true),
        RegexBuilder::new("Suffix", r"\b\d+d\b")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("Suffix", r"\b\d*d\b"),
        RegexBuilder::new("Suffix", r"\b\d{1,8}d\b"),
        RegexBuilder::new("Suffix", r"\b([A-Z0-9_]+)_\b"),
    ] {
        let (source, _) = emitted(builder);
        assert!(!accelerated(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn positive_prefix_fields_bind_the_required_marker_guard() {
    let accelerated = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("end_marker_possible"))
    };
    for pattern in [r"SRCFG\d+: (.*)$", r"STATE[a-z]+=> (.*)$"] {
        let (source, _) = emitted(RegexBuilder::new("Record", pattern));
        assert!(accelerated(&source), "{:?}", count_bodies(&source));
    }
    for builder in [
        RegexBuilder::new("Record", r"SRCFG\d+: (.*)$").heuristics(false),
        RegexBuilder::new("Record", r"SRCFG\d+: (.*)$").bytes(true),
        RegexBuilder::new("Record", r"SRCFG\d+: (.*)$")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("Record", r"SRCFG\d*: (.*)$"),
        RegexBuilder::new("Record", r"SRCFG(.*)$"),
    ] {
        let (source, _) = emitted(builder);
        assert!(!accelerated(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn folded_fixed_word_records_bind_the_reverse_word_scanner() {
    let pattern = r"(?i)TABLESPACE\s+(\w+)\s*$";
    let accelerated = |source: &str| {
        source.contains("fn reverse_word_start")
            && count_bodies(source)
                .iter()
                .any(|body| body.contains("reverse_end_word_matches"))
    };
    let (source, _) = emitted(RegexBuilder::new("Record", pattern));
    assert!(accelerated(&source), "{:?}", count_bodies(&source));
    for builder in [
        RegexBuilder::new("Record", pattern).heuristics(false),
        RegexBuilder::new("Record", pattern).bytes(true),
        RegexBuilder::new("Record", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("Record", r"TABLESPACE\s+(\w+)\s*$"),
    ] {
        let (source, _) = emitted(builder);
        assert!(!accelerated(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn greedy_whitespace_records_bind_the_first_literal_prefix_guard() {
    let pattern = r"^\s*.*\s+from\s+(\S+)\s+lookup\s+(\S+)\s*$";
    let accelerated = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("record_prefix_possible"))
    };
    let (source, _) = emitted(RegexBuilder::new("Record", pattern));
    assert!(accelerated(&source), "{:?}", count_bodies(&source));
    for builder in [
        RegexBuilder::new("Record", pattern).heuristics(false),
        RegexBuilder::new("Record", pattern).bytes(true),
        RegexBuilder::new("Record", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("Record", r"^\s*from\s+(\S+)\s+lookup\s+(\S+)\s*$"),
        RegexBuilder::new("Record", r"^\s*.*\s+f\s+(\S+)\s+lookup\s+(\S+)\s*$"),
    ] {
        let (source, _) = emitted(builder);
        assert!(!accelerated(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn terminal_keyword_boundaries_bind_the_literal_boundary_counter() {
    let accelerated = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("END_BOUNDARY_LITERALS")
                && body.contains("count_terminal_keyword_literals")
        })
    };
    for pattern in [
        r"(?:let|const)\b",
        r"(?:var|interface|enum)\b",
        r"(let|const)\b",
    ] {
        let (source, _) = emitted(RegexBuilder::new("Keywords", pattern));
        assert!(accelerated(&source), "{:?}", count_bodies(&source));
    }
    for builder in [
        RegexBuilder::new("Keywords", r"(?:let|const)\b").heuristics(false),
        RegexBuilder::new("Keywords", r"(?:let|const)\b").bytes(true),
        RegexBuilder::new("Keywords", r"(?:let|const)\b")
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("Keywords", r"\b(?:let|const)\b"),
        RegexBuilder::new("Keywords", r"let\b"),
        RegexBuilder::new("Keywords", r"(?i)(?:let|const)\b"),
        RegexBuilder::new("Keywords", r"(?:let|const)\B"),
    ] {
        let (source, _) = emitted(builder);
        assert!(!accelerated(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn sparse_unicode_punctuation_uses_the_actual_run_start_scanner() {
    let pattern = r"[,\x{ff0c};\x{ff1b}\x{3001}\r\n]+";
    let accelerated = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("count_sparse_unicode_class_runs"))
    };
    let (source, _) = emitted(RegexBuilder::new("Punctuation", pattern));
    assert!(accelerated(&source), "{:?}", count_bodies(&source));
    for builder in [
        RegexBuilder::new("Punctuation", pattern).heuristics(false),
        RegexBuilder::new("Punctuation", r"[,\xe3\x80\x81;]+").bytes(true),
        RegexBuilder::new("Punctuation", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("Punctuation", r"\s+"),
        RegexBuilder::new("Punctuation", r"(?i:[ks])+"),
        RegexBuilder::new("Punctuation", r"[,\x{ff0c}][,\x{ff0c};]*"),
    ] {
        let (source, _) = emitted(builder);
        assert!(!accelerated(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn shared_punctuation_openers_preserve_short_pair_guards() {
    let pattern = r"\[GNUPG:] (GOODSIG|BADSIG|EXPSIG|EXPKEYSIG|REVKEYSIG|ERRSIG) ([0-9A-F]+) ";
    let guarded = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("count_fixed_field_sequences")
                && body.contains("contains_byte (bytes , 0 , 91u8)")
                && body.contains("bytes . len () > 256")
                && body.contains("find_pair_sparse")
        })
    };
    for dialect in [Dialect::Rust, Dialect::Go] {
        let (source, _) = emitted(RegexBuilder::new("Status", pattern).dialect(dialect));
        assert!(guarded(&source), "{:?}", count_bodies(&source));
    }
    for builder in [
        RegexBuilder::new("Status", pattern).heuristics(false),
        RegexBuilder::new("Status", pattern).bytes(true),
        RegexBuilder::new("Status", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("Status", r"(?:alpha|beta) ([0-9A-F]+) "),
        RegexBuilder::new("Status", r"(?:\[ONE\]|\[TWO\]) ([0-9A-F]+) "),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn fixed_openers_reject_impossible_single_short_candidates() {
    let pattern = r"@yield\s+(\S+) (iff?|when|in case of|in the case of) ";
    let guarded = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("count_fixed_opener_field_sequences")
                && body.contains("bytes . starts_with (b\"@yield\")")
                && body.contains("bytes . get (6usize) . is_none_or")
                && body.contains("bytes [1 ..] . contains (& 64u8)")
        })
    };
    let (source, _) = emitted(RegexBuilder::new("ShortOpener", pattern));
    assert!(guarded(&source), "{:?}", count_bodies(&source));
    for builder in [
        RegexBuilder::new("ShortOpener", pattern).heuristics(false),
        RegexBuilder::new("ShortOpener", pattern).bytes(true),
        RegexBuilder::new("ShortOpener", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("ShortOpener", r"@yield\s*(\S+) (iff?|when) "),
        RegexBuilder::new("ShortOpener", r"@yield[\w-]+ (iff?|when) "),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn complete_field_literals_precede_independent_numeric_separator_contexts() {
    let pattern = r"([^:]+):rows=([0-9]+)-([0-9]+|\*)";
    let confirms_field = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("new_for_confirmation (& [b\":rows=\"")
                && body.contains("bytes . get (end)")
                && !body.contains("start . checked_sub")
        })
    };
    for dialect in [Dialect::Rust, Dialect::Java] {
        let (source, _) =
            emitted(RegexBuilder::new("NumericFieldContext", pattern).dialect(dialect));
        assert!(confirms_field(&source), "{:?}", count_bodies(&source));
    }
    for builder in [
        RegexBuilder::new("NumericFieldContext", pattern).heuristics(false),
        RegexBuilder::new("NumericFieldContext", pattern).bytes(true),
        RegexBuilder::new("NumericFieldContext", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("NumericFieldContext", r"([^:]+):rows=(\d+)-(\d+|\*)"),
        RegexBuilder::new("NumericFieldContext", r"([^:]+):rows=([A-Z]+)-([A-Z]+|\*)"),
    ] {
        let (source, _) = emitted(builder);
        assert!(!confirms_field(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn literal_class_line_tails_preserve_dense_dfa_and_scan_sparse_prefixes() {
    let pattern = r"(read|has)\p{Lu}.*";
    let accelerated = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("count_literal_class_lines"))
    };
    for pattern in [pattern, r"(?s)(read|has)\p{Lu}.*"] {
        let (source, _) = emitted(RegexBuilder::new("ClassLines", pattern));
        let body = count_bodies(&source)
            .into_iter()
            .find(|body| body.contains("count_literal_class_lines"))
            .expect("test fixture must compile or produce the expected match");
        assert!(
            body.contains("count_original_literal_class_lines"),
            "{body}"
        );
        let original = source
            .split("fn count_original_literal_class_lines")
            .nth(1)
            .expect("test fixture must compile or produce the expected match")
            .split("fn count_literal_class_lines")
            .next()
            .expect("test fixture must compile or produce the expected match");
        assert!(original.contains("count_f_find_end"), "{original}");
    }
    for builder in [
        RegexBuilder::new("ClassLines", pattern).heuristics(false),
        RegexBuilder::new("ClassLines", r"(read|has)[A-Z].*").bytes(true),
        RegexBuilder::new("ClassLines", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("ClassLines", r"(ab|abc)\p{Lu}.*"),
        RegexBuilder::new("ClassLines", r"(rêad|has)\p{Lu}.*"),
        RegexBuilder::new("ClassLines", r"(read|has)\b\p{Lu}.*"),
        RegexBuilder::new("ClassLines", r"(read|has)\p{Lu}.*?"),
        RegexBuilder::new("ClassLines", r"(read|has)\p{Lu}.*$"),
        RegexBuilder::new("ClassLines", r"(read|has|owns|takes)\p{Lu}.*"),
    ] {
        let (source, _) = emitted(builder);
        assert!(!accelerated(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn greedy_surrounded_literal_sets_count_once_per_matching_line() {
    let pattern = r".*:(alpine|birch|cedar|dogwood):.*";
    let accelerated = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("count_greedy_literal_alternative_lines"))
    };
    for pattern in [pattern, r"(?s).*:(alpine|birch|cedar|dogwood):.*"] {
        let (source, _) = emitted(RegexBuilder::new("AlternativeLines", pattern));
        assert!(accelerated(&source), "{:?}", count_bodies(&source));
        let body = count_bodies(&source)
            .into_iter()
            .find(|body| body.contains("count_greedy_literal_alternative_lines"))
            .expect("test fixture must compile or produce the expected match");
        assert!(
            body.find("contains_byte").is_some_and(|guard| {
                guard
                    < body
                        .find("count_greedy_literal_alternative_lines")
                        .expect("test fixture must compile or produce the expected match")
            }),
            "{body}"
        );
    }
    let (source, _) = emitted(RegexBuilder::new("DecoratedLines", r".*[#@]--[#@].*"));
    let body = count_bodies(&source)
        .into_iter()
        .find(|body| body.contains("count_greedy_literal_alternative_lines"))
        .expect("test fixture must compile or produce the expected match");
    assert!(
        body.find("bytes . len () >").is_some_and(|dispatch| {
            dispatch
                < body
                    .find("count_greedy_literal_alternative_lines")
                    .expect("test fixture must compile or produce the expected match")
        }),
        "{body}"
    );
    assert!(body.contains("count_f_find_end"), "{body}");
    for builder in [
        RegexBuilder::new("AlternativeLines", pattern).heuristics(false),
        RegexBuilder::new("AlternativeLines", pattern).bytes(true),
        RegexBuilder::new("AlternativeLines", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("AlternativeLines", r".*?:(alpine|birch|cedar|dogwood):.*"),
        RegexBuilder::new("AlternativeLines", r".*:(alpine|birch|cedar|dogwood):.*?"),
        RegexBuilder::new(
            "AlternativeLines",
            r"(?i).*:(alpine|birch|cedar|dogwood):.*",
        ),
        RegexBuilder::new("AlternativeLines", r".*:(alpine|birch|cedar|dogwood\n):.*"),
        RegexBuilder::new("AlternativeLines", r".*:(alpine|birch|cedar|dogwood):.+"),
        RegexBuilder::new("AlternativeLines", r".*:(?>a|ab|abc|abcd)c:.*").dialect(Dialect::Pcre),
        RegexBuilder::new(
            "AlternativeLines",
            r"(?s:.*):(alpine|birch|cedar|dogwood):.*",
        ),
    ] {
        let (source, _) = emitted(builder);
        assert!(!accelerated(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn disjoint_optional_prefixes_skip_sparse_class_candidates() {
    let pattern = r"\[*([BCDFIJSZ]|L[^;]*;)";
    let accelerated = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("count_optional_prefix_candidates"))
    };
    let (source, _) = emitted(RegexBuilder::new("Descriptors", pattern));
    assert!(accelerated(&source), "{:?}", count_bodies(&source));
    for builder in [
        RegexBuilder::new("Descriptors", pattern).heuristics(false),
        RegexBuilder::new("Descriptors", pattern).bytes(true),
        RegexBuilder::new("Descriptors", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
        RegexBuilder::new("Descriptors", r"B*([BCDFIJSZ]|L[^;]*;)"),
        RegexBuilder::new("Descriptors", r"\[*([BCDFIJSZ]|\bL[^;]*;)"),
        RegexBuilder::new("Descriptors", r"\[*([BCDFIJSZé]|L[^;]*;)"),
        RegexBuilder::new("NumericVersions", r"v?([0-9]+)(\.[0-9]+)?"),
        RegexBuilder::new("NumericLines", r"\s*[0-9]+\s*(.*)"),
        RegexBuilder::new(
            "DecimalNumbers",
            r"[-+]?(\.[0-9]+|[0-9]+(\.[0-9]*)?)([eE][-+]?[0-9]+)?",
        ),
    ] {
        let (source, _) = emitted(builder);
        assert!(!accelerated(&source), "{:?}", count_bodies(&source));
    }
}

#[test]
fn large_fixed_field_alternations_count_from_complete_openers() {
    let pattern = r"app\.|core\.(data|tasks|pipes)\.|vm\.internal\.|net\.service\.(events|logging|workers).|net.storage.codec.Reader|net\.bridge\.|net\.tests\.|net\.cache\.(listeners|store|notifications\.entry)\.|io\.server\.|io\.client\.|args\.|net.storage.tests.RegionStateTest\.";
    let (source, _) =
        emitted(RegexBuilder::new("LargeMixedLiterals", pattern).dialect(Dialect::Rust));
    assert!(
        count_bodies(&source)
            .iter()
            .any(|body| body.contains("count_fixed_scalar_alternative_end")),
        "{:?}",
        count_bodies(&source)
    );
    for builder in [
        RegexBuilder::new("LargeMixedLiterals", pattern).heuristics(false),
        RegexBuilder::new("LargeMixedLiterals", pattern).bytes(true),
        RegexBuilder::new("LargeMixedLiterals", pattern)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
    ] {
        let (source, _) = emitted(builder);
        assert!(
            count_bodies(&source)
                .iter()
                .all(|body| !body.contains("count_fixed_scalar_alternative_end")),
            "{:?}",
            count_bodies(&source)
        );
    }
    let (source, _) = emitted(RegexBuilder::new(
        "VariableFieldAlternatives",
        r"(?<kind>alpha|beta|gamma|delta|epsilon|zeta|eta|theta|iota|kappa|lambda)\.(?:png|jpe?g)",
    ));
    assert!(
        count_bodies(&source)
            .iter()
            .all(|body| !body.contains("count_fixed_field_sequences")),
        "{:?}",
        count_bodies(&source)
    );
}

#[test]
fn long_boundary_alternatives_reuse_the_complete_prefix_filter() {
    let pattern = r"(?i)\b(?:localstack|127\.3\.5\.7|\[::2\])(?::\d+)?\b";
    let guarded = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("count_filtered_prefix (bytes)"))
    };
    let (source, _) =
        emitted(RegexBuilder::new("BoundaryEndpoints", pattern).dialect(Dialect::Rust));
    assert!(guarded(&source), "{source}");
    assert!(
        count_bodies(&source)
            .iter()
            .any(|body| body.contains("count_short_or_ascii (bytes)")),
        "{source}"
    );
    for builder in [
        RegexBuilder::new("BoundaryEndpoints", pattern)
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("BoundaryEndpoints", pattern)
            .dialect(Dialect::Rust)
            .bytes(true),
        RegexBuilder::new("BoundaryEndpoints", pattern).dialect(Dialect::Go),
        RegexBuilder::new(
            "BoundaryEndpoints",
            r"\b(?:localstack|127\.3\.5\.7|\[::2\])\b",
        )
        .dialect(Dialect::Rust),
        RegexBuilder::new("BoundaryEndpoints", pattern)
            .dialect(Dialect::Rust)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{source}");
    }
}

#[test]
fn fixed_fields_allow_one_required_class_before_the_literal_anchor() {
    let fixed = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("count_fixed_field_sequences"))
    };
    for (pattern, expected) in [
        (r"[^z]Widget<Q([^:<]*):", true),
        (r"[A-F]Packet/([^/;]*);", true),
        (r"[A-F]Packet/([^/;]{2,});", true),
        (r"\slabel-key=([^=|]+)\|", true),
        (r"[A-F]Packet/([^;]*);", false),
        (r"[A-F]+Packet/([^/;]*);", false),
        (r"[A-F]?Packet/([^/;]*);", false),
        (r"[^z]Widget<Q([^:<]*?):", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("ClassPrefixField", pattern).dialect(Dialect::Rust));
        assert_eq!(fixed(&source), expected, "{pattern}: {source}");
    }
    for builder in [
        RegexBuilder::new("ClassPrefixField", r"[^z]Widget<Q([^:<]*):")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("ClassPrefixField", r"[^z]Widget<Q([^:<]*):")
            .dialect(Dialect::Rust)
            .bytes(true),
        RegexBuilder::new("ClassPrefixField", r"[^z]Widget<Q([^:<]*):").dialect(Dialect::Go),
    ] {
        let (source, _) = emitted(builder);
        assert!(!fixed(&source), "{source}");
    }
    let (source, facts) = emitted(
        RegexBuilder::new("ClassPrefixField", r"[^z]Widget<Q([^:<]*):")
            .dialect(Dialect::Rust)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
    );
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    assert!(!fixed(&source), "{source}");
}

#[test]
fn captured_numeric_pairs_use_the_capture_erased_token_lowering() {
    let numeric = |source: &str| {
        count_bodies(source)
            .iter()
            .any(|body| body.contains("count_numeric_token_sequences"))
    };
    for (pattern, expected) in [
        (r"#(\d+:\d+)", true),
        (r"!((\d+)/(\d+))", true),
        (r"#(\d+:\d+)?", false),
        (r"#(\d+:\d+)/\d+", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("CapturedNumeric", pattern).dialect(Dialect::Rust));
        assert_eq!(numeric(&source), expected, "{pattern}: {source}");
        assert_eq!(
            count_bodies(&source)
                .iter()
                .any(|body| body.contains("fn count_numeric_context")),
            expected,
            "{pattern}: {source}"
        );
    }
    for builder in [
        RegexBuilder::new("CapturedNumeric", r"#(\d+:\d+)")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("CapturedNumeric", r"#(\d+:\d+)")
            .dialect(Dialect::Rust)
            .bytes(true),
        RegexBuilder::new("CapturedNumeric", r"#(\d+:\d+)").dialect(Dialect::Go),
    ] {
        let (source, _) = emitted(builder);
        assert!(!numeric(&source), "{source}");
    }
    let (source, facts) = emitted(
        RegexBuilder::new("CapturedNumeric", r"#(\d+:\d+)")
            .dialect(Dialect::Rust)
            .force_operation_backend(RegexOperation::Count, PlanBackend::Dfa),
    );
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    assert!(!numeric(&source), "{source}");
}

#[test]
fn short_delimited_records_require_nonnullable_unicode_numeric_fields() {
    let guarded = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("bytes . len () >= 16 && bytes . len () <= 64")
                && body.contains("return count_short_delimited_numeric (bytes)")
                && body.contains("count_delimited_fields")
        })
    };
    for (pattern, expected) in [
        (r"@([^!]+)!([^!]+)!(\d+)!", true),
        (r"#([^~]+)~(\d+)~([^~]+)~", true),
        (r"@([^!]+)!(\d+)!", false),
        (r"@([^!]+)!([^!]+)!(\d*)!", false),
        (r"@([^!]+)!([^!]+)!([0-9]+)!", false),
        (r"@([^!]+)!([^!]+)!(\w+)!", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("NumericDelimited", pattern).dialect(Dialect::Rust));
        assert_eq!(guarded(&source), expected, "{pattern}: {source}");
    }
    for builder in [
        RegexBuilder::new("NumericDelimited", r"@[^!]+![^!]+!\d+!")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("NumericDelimited", r"@[^!]+![^!]+!\d+!")
            .dialect(Dialect::Rust)
            .bytes(true),
        RegexBuilder::new("NumericDelimited", r"@[^!]+![^!]+!\d+!").dialect(Dialect::Go),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{source}");
    }
    let (source, facts) = emitted(
        RegexBuilder::new("NumericDelimited", r"@[^!]+![^!]+!\d+!")
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa),
    );
    assert_eq!(facts.operations.find().backends.chosen, PlanBackend::Dfa);
    assert!(!guarded(&source), "{source}");
}

#[test]
fn short_multifield_numeric_records_require_a_possible_field_byte() {
    let guarded = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("bytes . len () >= 64 && bytes . len () <= 128")
                && body.contains("return count_short_multifield_numeric (bytes)")
                && body.contains("count_numeric_token_sequences")
        })
    };
    for (pattern, expected) in [
        (r"packet\d+/\d+/\d+", true),
        (r"worker=(\d+) elapsed=(\d+) total=(\d+)", true),
        (r"packet\d+/\d+", false),
        (r"packet\d*/\d+/\d+", false),
        (r"packet\d+(?:/\d+/\d+)?", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("NumericFields", pattern).dialect(Dialect::Rust));
        assert_eq!(guarded(&source), expected, "{pattern}: {source}");
    }
    for builder in [
        RegexBuilder::new("NumericFields", r"packet\d+/\d+/\d+")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("NumericFields", r"packet\d+/\d+/\d+")
            .dialect(Dialect::Rust)
            .bytes(true),
        RegexBuilder::new("NumericFields", r"packet\d+/\d+/\d+").dialect(Dialect::Go),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{source}");
    }
    let (source, facts) = emitted(
        RegexBuilder::new("NumericFields", r"packet\d+/\d+/\d+")
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa),
    );
    assert_eq!(facts.operations.find().backends.chosen, PlanBackend::Dfa);
    assert!(!guarded(&source), "{source}");
}

#[test]
fn numeric_records_reject_absent_long_openers_after_separator_probe() {
    let guarded = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("bytes . len () > 256")
                && body.contains("count_long (bytes)")
                && body.contains("count_numeric_token_sequences")
        }) && source.contains("new_count_prefix")
            && source.contains("contains (bytes , 0)")
            && source.contains("scan_to (bytes , 0 , & [")
    };
    for (pattern, expected) in [
        (r"release\d+\.\d+", true),
        (r"events=\d+ side=\d+", true),
        (r"release\d+\.\d+\.\d+", false),
        (r"release\d+(?:\.\d+)?", false),
        (r"release\d+next\d+", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("NumericSeparator", pattern).dialect(Dialect::Rust));
        assert_eq!(guarded(&source), expected, "{pattern}: {source}");
    }
    for builder in [
        RegexBuilder::new("NumericSeparator", r"release\d+\.\d+")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("NumericSeparator", r"release\d+\.\d+")
            .dialect(Dialect::Rust)
            .bytes(true),
        RegexBuilder::new("NumericSeparator", r"release\d+\.\d+").dialect(Dialect::Go),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{source}");
    }
    let (source, facts) = emitted(
        RegexBuilder::new("NumericSeparator", r"release\d+\.\d+")
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa),
    );
    assert_eq!(facts.operations.find().backends.chosen, PlanBackend::Dfa);
    assert!(!guarded(&source), "{source}");
}

#[test]
fn short_repeated_openers_reject_missing_delimiter_pairs() {
    let guarded = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("bytes . len () <= 64")
                && body.contains("short_delimited_opener_present (bytes)")
                && body.contains("count_delimited_fields")
        })
    };
    for (pattern, expected) in [
        (r"##([^:!#]+):([^:!#]+)!!", true),
        (r"%%([^:;%]+);([^:;%]+)::", true),
        (r"##([^:!#]+)!!", false),
        (r"#!([^:!#]+):([^:!#]+)!!", false),
        (r"aa([^:!a]+):([^:!a]+)!!", false),
        (r"##([^:!#]*):([^:!#]+)!!", false),
        (r"##([^:!#]{1,3}):([^:!#]+)!!", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("RepeatedOpener", pattern).dialect(Dialect::Rust));
        assert_eq!(guarded(&source), expected, "{pattern}: {source}");
    }
    for builder in [
        RegexBuilder::new("RepeatedOpener", r"##[^:!#]+:[^:!#]+!!")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("RepeatedOpener", r"##[^:!#]+:[^:!#]+!!")
            .dialect(Dialect::Rust)
            .bytes(true),
        RegexBuilder::new("RepeatedOpener", r"##[^:!#]+:[^:!#]+!!").dialect(Dialect::Go),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{source}");
    }
    let (source, facts) = emitted(
        RegexBuilder::new("RepeatedOpener", r"##[^:!#]+:[^:!#]+!!")
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa),
    );
    assert_eq!(facts.operations.find().backends.chosen, PlanBackend::Dfa);
    assert!(!guarded(&source), "{source}");
}

#[test]
fn short_delimited_fields_require_the_middle_literal_pair() {
    let guarded = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("bytes . len () <= 32")
                && body.contains("short_delimited_middle_present (bytes)")
                && body.contains("count_two_delimited_fields")
        })
    };
    for (pattern, expected) in [
        (r"#([^~]+)~:(/[^!]*)!", true),
        (r"!([^;]+);=(#[^?]*)\?", true),
        (r"#([^~]+)~([^!]*)!", false),
        (r"#([^~]+)~:([^!]*)!", true),
        (r"#([^~]+)~(/[^!]*)!", true),
        (r"#([^~]*)~:(/[^!]*)!", false),
        (r"#([^~]+)~ab(/[^!]*)!", false),
        (r"#([^~]+)~é(/[^!]*)!", false),
        (r"#(.+)~:(/[^!]*)!", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("PairedFields", pattern).dialect(Dialect::Rust));
        assert_eq!(guarded(&source), expected, "{pattern}: {source}");
    }
    for builder in [
        RegexBuilder::new("PairedFields", r"#[^~]+~:/[^!]*!")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("PairedFields", r"#[^~]+~:/[^!]*!")
            .dialect(Dialect::Rust)
            .bytes(true),
        RegexBuilder::new("PairedFields", r"#[^~]+~:/[^!]*!").dialect(Dialect::Go),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{source}");
    }
    let (source, facts) = emitted(
        RegexBuilder::new("PairedFields", r"#[^~]+~:/[^!]*!")
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa),
    );
    assert_eq!(facts.operations.find().backends.chosen, PlanBackend::Dfa);
    assert!(!guarded(&source), "{source}");
}

#[test]
fn short_multifield_counts_check_the_opener_before_other_literals() {
    let guarded = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("bytes . len () >= 64 && bytes . len () <= 128")
                && body.contains("short_fixed_prefix_present (bytes)")
                && body.contains("count_fixed_ascii_field_sequences")
        })
    };
    for (pattern, expected) in [
        (
            r"\[WARN\] \[[a-z0-9]+:[a-z0-9]+ \{trace: [a-z0-9]+\}\]",
            true,
        ),
        (r"NOTICE [a-z]+#[0-9]+ ticket=[A-Z]+!", true),
        (r"NOTICE [a-z]+#[0-9]+", false),
        (r"N [a-z]+#[0-9]+ ticket=[A-Z]+!", false),
        (r"NOTICE \w+#[0-9]+ ticket=[A-Z]+!", false),
    ] {
        let (source, _) = emitted(RegexBuilder::new("ShortRecord", pattern).dialect(Dialect::Rust));
        assert_eq!(guarded(&source), expected, "{pattern}: {source}");
    }
    for builder in [
        RegexBuilder::new("ShortRecord", r"NOTICE [a-z]+#[0-9]+ ticket=[A-Z]+!")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("ShortRecord", r"NOTICE [a-z]+#[0-9]+ ticket=[A-Z]+!")
            .dialect(Dialect::Rust)
            .bytes(true),
        RegexBuilder::new("ShortRecord", r"NOTICE [a-z]+#[0-9]+ ticket=[A-Z]+!")
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{source}");
    }
}

#[test]
fn nullable_ascii_fields_use_short_counts_and_long_opener_guards() {
    let guarded = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("bytes . len () < 2")
                && body.contains("bytes . len () <= 32")
                && body.contains("bytes . len () > 256")
                && body.contains("return count_short_nullable_field (bytes)")
                && body.contains("count_fixed_single_fields")
        })
    };
    for (pattern, expected) in [
        (r"#([1-6:]*)z", true),
        (r"!([b-f,]*)q", true),
        (r"#([1-6:]+)z", false),
        (r"##([1-6:]*)z", false),
        (r"#([1-6:]*)zz", false),
        (r"#([1-6z]*)z", false),
        (r"#([1-6#]*)z", false),
        (r"#(\d*)z", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("NullableField", pattern).dialect(Dialect::Rust));
        assert_eq!(guarded(&source), expected, "{pattern}: {source}");
    }
    for builder in [
        RegexBuilder::new("NullableField", r"#([1-6:]*)z")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("NullableField", r"#([1-6:]*)z")
            .dialect(Dialect::Rust)
            .bytes(true),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{source}");
    }
    let (source, facts) = emitted(
        RegexBuilder::new("NullableField", r"#[1-6:]*z")
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa),
    );
    assert_eq!(facts.operations.find().backends.chosen, PlanBackend::Dfa);
    assert!(!guarded(&source), "{source}");
}

#[test]
fn disjoint_class_literal_counts_reuse_the_first_start_position() {
    for (pattern, expected) in [
        (r"(4|never|off)", true),
        (r"(7|maybe|out)", true),
        (r"(4|never)", false),
        (r"([4-7]|never|off)", false),
        (r"(4|never|ever)", false),
        (r"[;]|tag\(|@load", false),
        (r"(x|never|off)", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("DisjointStarts", pattern).dialect(Dialect::Rust));
        assert_eq!(
            count_bodies(&source).iter().any(|body| {
                body.contains("count_disjoint_class_literals (& bytes [start ..])")
                    && body.contains("count_disjoint_class_literals_short (bytes)")
            }),
            expected,
            "{pattern}: {source}"
        );
    }
}

#[test]
fn expanded_optional_literal_sets_require_their_mandatory_tail_byte() {
    let guarded = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("bytes [.. 16] . iter () . fold")
                && body.contains("contains_byte (bytes , 0 ,")
        })
    };
    for (pattern, expected) in [
        (r"logs?[ /]?tag(a|root)", true),
        (r"taps?[ .]?end(u|mark)", true),
        (r"logs?tag(a|root)", false),
        (r"logs{1,2}[ /]?tag(a|root)", false),
        (r"ab?[bc]?b(b|abbaba)", false),
        (r"(?i)logs?[ /]?tag(a|root)", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("OptionalFields", pattern).dialect(Dialect::Rust));
        assert_eq!(guarded(&source), expected, "{pattern}: {source}");
    }
    for builder in [
        RegexBuilder::new("OptionalFields", r"logs?[ /]?tag(a|root)")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("OptionalFields", r"logs?[ /]?tag(a|root)")
            .dialect(Dialect::Rust)
            .bytes(true),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{source}");
    }
    let (source, facts) = emitted(
        RegexBuilder::new("OptionalFields", r"logs?[ /]?tag(?:a|root)")
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa),
    );
    assert_eq!(facts.operations.find().backends.chosen, PlanBackend::Dfa);
    assert!(!guarded(&source), "{source}");
}

#[test]
fn numeric_records_check_short_prefix_context_and_long_required_bytes() {
    let guarded = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("fn count_short_numeric_prefix")
                && body.contains("bytes . len () > 256")
                && body.contains("scan_to (bytes , 0 , & [")
        })
    };
    for (pattern, expected) in [
        (r"node[0-9]+/p/[0-9]+/s/[0-9]+", true),
        (r"task[0-9]+:x:[0-9]+:y:[0-9]+", true),
        (r"n[0-9]+/p/[0-9]+/s/[0-9]+", false),
        (r"node[0-9]*/p/[0-9]+/s/[0-9]+", false),
        (r"node\d+/p/\d+/s/\d+", false),
        (r"node[0-9]+/[0-9]+/[0-9]+", false),
        (r"node[0-9]+(?:/p/[0-9]+)?", false),
        (r"node(?:extra)?[0-9]+/p/[0-9]+/s/[0-9]+", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("NumericRecord", pattern).dialect(Dialect::Rust));
        assert_eq!(guarded(&source), expected, "{pattern}: {source}");
    }
    for builder in [
        RegexBuilder::new("NumericRecord", r"node[0-9]+/p/[0-9]+/s/[0-9]+")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("NumericRecord", r"node[0-9]+/p/[0-9]+/s/[0-9]+")
            .dialect(Dialect::Rust)
            .bytes(true),
        RegexBuilder::new("NumericRecord", r"node[0-9]+/p/[0-9]+/s/[0-9]+")
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa),
        RegexBuilder::new("NumericRecord", r"node[0-9]+/p/[0-9]+/s/[0-9]+").dialect(Dialect::Go),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{source}");
    }
}

#[test]
fn ordered_optional_delimiters_use_prefix_scanning_only_on_long_inputs() {
    let guarded = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("static OPTIONAL_DELIMITER_FINDER")
                && body.contains("count_fixed_routes")
                && body.contains("bytes . len () > 256")
        })
    };
    for (pattern, expected) in [
        (r"/svc/items/?", true),
        (r":topic/path:?", true),
        (r"/topics/entry#?", false),
        (r"(?:/svc/items/|/svc/items)", true),
        (r"/svc/items/??", false),
        (r"(?:/svc/items|/svc/items/)", false),
        (r"(?i)/svc/items/?", false),
        (r"/svc/items/x?", false),
        (r"/a/?", false),
        (r"/svc/items/+", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("OptionalDelimiter", pattern).dialect(Dialect::Rust));
        assert_eq!(guarded(&source), expected, "{pattern}: {source}");
    }
    for builder in [
        RegexBuilder::new("OptionalDelimiter", r"/svc/items/?")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("OptionalDelimiter", r"/svc/items/?")
            .dialect(Dialect::Rust)
            .bytes(true),
        RegexBuilder::new("OptionalDelimiter", r"/svc/items/?")
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{source}");
    }
}

#[test]
fn numeric_literal_contexts_require_two_following_class_bytes_on_long_inputs() {
    let guarded = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("static LONG_NUMERIC_CONTEXT_FIRST")
                && body.contains("find_pair_sparse")
                && body.contains("let end = end + 1")
        })
    };
    for (pattern, expected) in [
        (r"\b(37|42)(\d{2})\d{4}(?:\.\d+)?\b", true),
        (r"\b(57|68)[0-9]{3}(?:/[0-9]+)?\b", true),
        (r"\b(37|42)\d(?:\.\d+)?\b", false),
        (r"\b37\d{2}(?:\.\d+)?\b", false),
        (r"\b(37|426)\d{2}(?:\.\d+)?\b", false),
        (r"\b(37|42)\w{2}(?:\.\d+)?\b", false),
        (r"\b(37|42)\d{0,2}(?:\.\d+)?\b", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("NumericLiteralContext", pattern).dialect(Dialect::Rust));
        assert_eq!(guarded(&source), expected, "{pattern}: {source}");
    }
    for (mode, builder) in [
        RegexBuilder::new("NumericLiteralContext", r"\b(37|42)\d{2}(?:\.\d+)?\b")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("NumericLiteralContext", r"\b(37|42)\d{2}(?:\.\d+)?\b")
            .dialect(Dialect::Rust)
            .bytes(true),
        RegexBuilder::new(
            "NumericLiteralContext",
            r"(?-u:\b)(?:37|42)[0-9]{2}(?:\.[0-9]+)?(?-u:\b)",
        )
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Dfa),
    ]
    .into_iter()
    .enumerate()
    {
        let (source, facts) = emitted(builder);
        if mode == 2 {
            assert_eq!(facts.operations.find().backends.chosen, PlanBackend::Dfa);
        }
        assert!(!guarded(&source), "mode {mode}: {source}");
    }
}

#[test]
fn numeric_tokens_cache_long_mandatory_suffixes_after_separator_rejection() {
    let guarded = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("count_numeric_token_sequences")
                && body.contains("static NUMERIC_SUFFIX_FINDER")
                && body.contains("scan_to")
                && body.contains("bytes . len () > 256")
        })
    };
    for (pattern, expected) in [
        (r"release[0-9]+/[0-9]+ done", true),
        (r"build[0-9]+#[0-9]+ ready", true),
        (r"q[0-9]+/[0-9]+ done", false),
        (r"release[0-9]+/[0-9]+ ok", false),
        (r"release[0-9]+ done", false),
        (r"release[0-9]+(?:/[0-9]+)? done", false),
        (r"release[0-9]+/[0-9]+(?: done)?", false),
        (r"release\d+/\d+ done", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("NumericSuffix", pattern).dialect(Dialect::Rust));
        assert_eq!(guarded(&source), expected, "{pattern}: {source}");
    }
    for builder in [
        RegexBuilder::new("NumericSuffix", r"release[0-9]+/[0-9]+ done")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("NumericSuffix", r"release[0-9]+/[0-9]+ done")
            .dialect(Dialect::Rust)
            .bytes(true),
        RegexBuilder::new("NumericSuffix", r"release[0-9]+/[0-9]+ done")
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{source}");
    }
}

#[test]
fn numeric_tokens_reject_missing_mandatory_separator_pairs() {
    let guarded = |source: &str| {
        count_bodies(source).iter().any(|body| {
            body.contains("count_numeric_token_sequences")
                && body.contains("static REQUIRED_PAIR_FIRST")
                && body.contains("bytes . len () > 256")
        })
    };
    for (pattern, expected) in [
        (r"q[0-9]+:[0-9]+", true),
        (r"m[0-9]+/[0-9]+ done", true),
        (r"release[0-9]+/[0-9]+ done", false),
        (r"q[0-9]+(?::[0-9]+)?", false),
        (r"q[0-9]+:?[0-9]+", false),
        (r"q[0-9]+:[0-9]*", false),
        (r"q\d+:\d+", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("NumericSeparator", pattern).dialect(Dialect::Rust));
        assert_eq!(guarded(&source), expected, "{pattern}: {source}");
    }
    for builder in [
        RegexBuilder::new("NumericSeparator", r"q[0-9]+:[0-9]+")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("NumericSeparator", r"q[0-9]+:[0-9]+")
            .dialect(Dialect::Rust)
            .bytes(true),
        RegexBuilder::new("NumericSeparator", r"q[0-9]+:[0-9]+")
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa),
    ] {
        let (source, _) = emitted(builder);
        assert!(!guarded(&source), "{source}");
    }
}

#[test]
fn bounded_ascii_classes_count_complete_greedy_runs() {
    for (pattern, expected) in [
        (r"[g-m2-7]{3,11}", true),
        (r"[A-Za-z]{2,19}", true),
        (r"[g-m2-7]{0,11}", false),
        (r"[g-m2-7]{3,11}?", false),
        (r"\w{3,11}", false),
        (r"[g-m2-7]{3,11}q", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("BoundedClass", pattern).dialect(Dialect::Rust));
        assert_eq!(
            count_bodies(&source)
                .iter()
                .any(|body| body.contains("static BOUNDED_RUN")),
            expected,
            "{pattern}: {source}"
        );
    }
    for builder in [
        RegexBuilder::new("BoundedClass", r"[g-m2-7]{3,11}")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("BoundedClass", r"[g-m2-7]{3,11}")
            .dialect(Dialect::Rust)
            .bytes(true),
        RegexBuilder::new("BoundedClass", r"[g-m2-7]{3,11}")
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa),
    ] {
        let (source, _) = emitted(builder);
        assert!(!source.contains("static BOUNDED_RUN"), "{source}");
    }
}

#[test]
fn fixed_width_small_classes_search_for_the_complete_run() {
    for (pattern, expected) in [
        (r"[b-g1-8]{32}", true),
        (r"[b-g1-8]{31}", true),
        (r"[b-g1-8]{33}", false),
        (r"[b-g1-8]{31}q", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("FixedClassRun", pattern).dialect(Dialect::Rust));
        assert_eq!(
            count_bodies(&source)
                .iter()
                .any(|body| body.contains("run . find_run (bytes")),
            expected,
            "{pattern}: {source}"
        );
    }
}

#[test]
fn fixed_field_pair_retries_check_the_mandatory_opener_before_scanner_setup() {
    for (pattern, opener, expected) in [
        (r"#[A-Za-z_-]*\.settings", 35, true),
        (r"~[A-Za-z-]*\.records", 126, true),
        (r"##[A-Za-z_-]*\.settings", 35, false),
        (r"#?[A-Za-z_-]*\.settings", 35, false),
        (r"#[A-Za-z_-]*\.settings|~[A-Za-z-]*\.records", 35, false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("FixedFieldRetry", pattern).dialect(Dialect::Rust));
        let opener = format!("scan_to(bytes,0,&[{opener}u8])<bytes.len()");
        let guarded = count_bodies(&source).iter().any(|body| {
            let body: String = body.split_whitespace().collect();
            let Some(opener) = body.find(&opener) else {
                return false;
            };
            body.find("scan_to(").is_some_and(|scan| scan < opener)
                && body
                    .find("staticREQUIRED_PAIR_FIRST")
                    .is_some_and(|scanner| opener < scanner)
        });
        assert_eq!(guarded, expected, "{pattern}: {source}");
    }
}

#[test]
fn repeated_delimiter_runs_require_a_complete_run_before_sparse_counting() {
    for (pattern, expected) in [
        (r"!!+", true),
        (r"\t\t+", true),
        (r"!{3,}", true),
        (r"tt+", false),
        (r"!+", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("DelimiterRuns", pattern).dialect(Dialect::Rust));
        assert_eq!(
            count_bodies(&source)
                .iter()
                .any(|body| body.contains("static REQUIRED_RUN")),
            expected,
            "{pattern}: {source}"
        );
    }
    for builder in [
        RegexBuilder::new("DelimiterRuns", r"!!+")
            .dialect(Dialect::Rust)
            .heuristics(false),
        RegexBuilder::new("DelimiterRuns", r"!!+")
            .dialect(Dialect::Rust)
            .bytes(true),
        RegexBuilder::new("DelimiterRuns", r"!!+").dialect(Dialect::Go),
    ] {
        let (source, _) = emitted(builder);
        assert!(!source.contains("static REQUIRED_RUN"), "{source}");
    }
}

#[test]
fn fixed_ascii_fields_reject_dense_delimiterless_prefixes() {
    for (pattern, expected) in [
        (r"nopr-[0-9a-zA-Z_-]{19}", true),
        (r"nopr:[0-9a-f]{23}", true),
        (r"nopr[0-9a-zA-Z_-]{19}", false),
        (r"nopr-[0-9a-zA-Z_-]+", false),
        (r"nopr-\w{19}", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("FixedAsciiField", pattern).dialect(Dialect::Rust));
        assert_eq!(
            count_bodies(&source)
                .iter()
                .any(|body| body.contains("scan_to (bytes")),
            expected,
            "{pattern}: {source}"
        );
    }
}

#[test]
fn repeated_start_delimiters_probe_the_first_required_pair() {
    for (pattern, expected) in [
        (r":\d+:q[c-f]+", true),
        (r"!\d+:q[c-f]+", false),
        (r":[0-9]+:q[c-f]+", true),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("RepeatedDelimiter", pattern).dialect(Dialect::Rust));
        assert!(
            count_bodies(&source)
                .iter()
                .any(|body| body.contains("next_required")),
            "{pattern}: {source}"
        );
        assert_eq!(
            source.contains("fn first_opening_required"),
            expected,
            "{pattern}: {source}"
        );
    }
}

#[test]
fn mandatory_short_literals_precede_broad_horizontal_space_searches() {
    for pattern in [r"(\S[ \t\x0B\f\r]+)(in\s+)", r"(\S[ \t\r]+)(via\s+)"] {
        let (source, _) =
            emitted(RegexBuilder::new("LiteralBeforeSpace", pattern).dialect(Dialect::Rust));
        let body = count_bodies(&source)
            .into_iter()
            .find(|body| body.contains("count_f_find_end"))
            .expect("live table Count entry");
        assert!(body.contains("REQUIRED_LITERAL"), "{pattern}: {body}");
        assert!(
            body.find("REQUIRED_LITERAL")
                .expect("test fixture must compile or produce the expected match")
                < body
                    .find("COUNT_REQUIRED_CLASS")
                    .expect("test fixture must compile or produce the expected match"),
            "{pattern}: {body}"
        );
        assert!(body.contains("bytes . len () > 256"), "{pattern}: {body}");
        assert!(body.contains("bytes . len () <= 256"), "{pattern}: {body}");
        assert!(
            body.contains("bytes . len () < MIN_LEN"),
            "{pattern}: {body}"
        );
    }
}

fn builder(pattern: &str) -> RegexBuilder {
    RegexBuilder::new("Heldout", pattern)
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Nfa)
}

#[test]
fn anchored_assignment_uses_class_runs_and_preserves_generic_fallbacks() {
    let pattern =
        r#"^(\s*)(?:bind\s*\[\s*)?['"]?([A-Za-z_][A-Za-z0-9_]*)['"]?\s*(?:,|=>|=|:)\s*(.*)$"#;
    let (source, _) = emitted(RegexBuilder::new("RangeAssignment", pattern).dialect(Dialect::Rust));
    let body = count_bodies(&source)
        .into_iter()
        .find(|body| body.contains("assignment_valid_at"))
        .expect("live assignment Count entry");
    assert!(source.contains("ASSIGNMENT_REST . run_end"), "{source}");
    assert!(source.contains("ASSIGNMENT_SPACE . run_end"), "{source}");
    assert!(
        !body.contains("count_anchored_optional_assignment"),
        "{body}"
    );
    for (dialect, pattern) in [
        (Dialect::Python, pattern.to_owned()),
        (Dialect::Rust, pattern.replace("A-Za-z_", "A-Za-z_β")),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("GenericAssignment", &pattern).dialect(dialect));
        assert!(!count_bodies(&source).is_empty(), "{source}");
        assert!(!source.contains("ASSIGNMENT_REST"), "{source}");
    }
}

#[test]
fn nested_folded_start_literals_accelerate_mixed_start_contexts() {
    let pattern = r"(?i)(^zip(\([^)]*\))?!?:|\bzip(s|ped)?\b|\bjet ?zip\b|\bjotzip\b)";
    let (source, _) =
        emitted(RegexBuilder::new("NestedFoldedStarts", pattern).dialect(Dialect::Rust));
    assert!(
        count_bodies(&source)
            .iter()
            .any(|body| body.contains("ascii_count_f_find_end")),
        "{source}"
    );
    let walker = source
        .split("fn ascii_count_f_walk")
        .nth(1)
        .expect("live ASCII Count walker")
        .split("fn ascii_count_f_find_end")
        .next()
        .expect("ASCII Count walker body");
    assert!(walker.contains("START_LITERALS"), "{walker}");
    assert!(walker.contains("CiTeddy"), "{walker}");
    let unrelated = r"(?i)(^zip(\([^)]*\))?!?:|\bzoop(s|ped)?\b|\bjet ?zap\b|\bjotzap\b)";
    let (source, _) =
        emitted(RegexBuilder::new("UnrelatedFoldedStarts", unrelated).dialect(Dialect::Rust));
    assert!(!source.contains("START_LITERALS"), "{source}");
}

#[test]
fn natural_timeout_family_selects_span_and_calls_ordered_survivors() {
    // The dense start set now selects the table primary naturally, so the
    // Pike primary that owns the span count is pinned here.
    let (source, facts) = emitted(builder(r"[A-Za-z]+/[A-Za-z]+|all"));
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert_eq!(facts.plans.count.backend, PlanBackend::Span);
    let bodies = count_bodies(&source);
    assert!(!bodies.is_empty());
    assert!(
        bodies
            .iter()
            .any(|body| body.contains("SURVIVING_LITERALS") && body.contains(". count (bytes)")),
        "{source}"
    );
}

#[test]
fn forced_live_count_entries_preserve_literal_order_and_guard_before_iteration() {
    for pattern in [
        r"[a-z]+/[a-z]+|a|aa",
        r"[a-z]+/[a-z]+|a|baa|b",
        r"[a-z]+/[a-z]+|ab|[0-9]+/[0-9]+|b",
        r"([a-z]+/[a-z]+)|(a)|(aa)|b",
    ] {
        let (source, facts) = emitted(builder(pattern));
        assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
        let body = count_bodies(&source)
            .into_iter()
            .find(|body| body.contains("SURVIVING_LITERALS"))
            .expect("live survivor Count entry");
        assert!(body.contains("contains_byte"), "{pattern}: {body}");
        assert!(body.contains("LiteralSet :: new"), "{pattern}: {body}");
        assert!(body.contains(". count (bytes)"), "{pattern}: {body}");
        assert!(
            body.find("contains_byte").expect("proof")
                < body.find("SURVIVING_LITERALS").expect("survivors")
        );
        if pattern.ends_with("|a|aa") {
            assert!(body.contains("[\"a\" , \"aa\"]"), "{body}");
        }
    }
}

#[test]
fn absence_without_a_common_proof_or_nonempty_exact_survivors_declines() {
    for pattern in [
        r"[a-z]+/[a-z]+|a|[0-9]+:[0-9]+",
        r"[a-z]+/?|ab",
        r"[^/]+|ab",
        r"[a-z]+/[a-z]+||ab",
        r"[a-z]+/[a-z]+|a*|b",
        r"[a-z]+/[a-z]+|(?i:all)",
        r"(?i:k)+|all",
    ] {
        let (source, _) = emitted(builder(pattern));
        assert!(
            !source.contains("SURVIVING_LITERALS"),
            "unsound admission: {pattern}"
        );
    }
}

#[test]
fn disabled_heuristics_and_byte_modes_do_not_emit_survivor_guard() {
    for candidate in [
        builder(r"[a-z]+/[a-z]+|a|aa").heuristics(false),
        builder(r"[a-z]+/[a-z]+|a|aa").bytes(true),
    ] {
        let (source, _) = emitted(candidate);
        assert!(!source.contains("SURVIVING_LITERALS"), "{source}");
    }
}

#[test]
fn stateful_dialect_exclusions_decline_instead_of_disappearing_from_suite() {
    for pattern in [r"(a)\1|b", r"a\K|b"] {
        let (source, _) = emitted(RegexBuilder::new("Stateful", pattern).dialect(Dialect::Pcre));
        assert!(!source.contains("SURVIVING_LITERALS"), "{pattern}");
    }
    for pattern in [r"(?=a)a|b", r"(?>a|ab)c|x"] {
        assert!(
            RegexBuilder::new("RustRejects", pattern)
                .dialect(Dialect::Rust)
                .build()
                .is_err(),
            "Rust must reject {pattern}"
        );
        emitted(RegexBuilder::new("PcreAccepts", pattern).dialect(Dialect::Pcre));
    }
}

#[test]
fn existing_class_run_guard_is_still_called_from_count() {
    let (source, facts) = emitted(builder(r"(?:[a-z]=[0-9]|[a-z])+"));
    assert_eq!(facts.plans.count.backend, PlanBackend::Span);
    assert!(
        count_bodies(&source)
            .iter()
            .any(|body| body.contains("count_class_runs") && body.contains("contains_byte"))
    );
}

#[test]
fn general_mandatory_ascii_absence_returns_zero_in_live_count() {
    let (source, facts) = emitted(builder(r"[a-z]+/[0-9]+"));
    assert_eq!(facts.plans.count.backend, PlanBackend::Span);
    assert!(
        count_bodies(&source).iter().any(|body| {
            (body.contains("contains_byte") || body.contains("scan_to"))
                && body.contains("return 0")
        }),
        "{source}"
    );
}

#[test]
fn mandatory_small_classes_filter_long_literal_candidates_but_optional_classes_do_not() {
    for (pattern, expected) in [
        (r"\b(?:WARN|WARNING|WARNCODE)[_-][A-Z0-9_]{2,}\b", true),
        (r"\b(?:WARN|WARNING|WARNCODE)[_-]?[A-Z0-9_]{2,}\b", false),
    ] {
        let (source, _) = emitted(RegexBuilder::new("NarrowClass", pattern).dialect(Dialect::Rust));
        let guarded = count_bodies(&source)
            .iter()
            .any(|body| body.contains("bytes . len () > 256") && body.contains("scan_to (bytes"));
        assert_eq!(guarded, expected, "{pattern}: {:?}", count_bodies(&source));
    }
}

#[test]
fn keyword_continuation_guard_is_bound_to_count_and_declines_nullable_tails() {
    for (pattern, expected) in [
        (r"\b(?:VAT|TIN)\s*[:#]?\s*(?:EU)?\d{2,9}\b", true),
        (r"developer\s+mode|dan\s+mode|jailbreak", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("KeywordFollow", pattern).dialect(Dialect::Rust));
        let body = count_bodies(&source)
            .into_iter()
            .find(|body| body.contains("count_keyword_phrase_sequences"))
            .expect("live keyword-phrase Count");
        assert_eq!(
            body.contains("BRANCH_KEYWORD_PHRASES , :: core :: option :: Option :: Some"),
            expected,
            "{pattern}: {body}"
        );
    }
}

#[test]
fn folded_boundary_count_discards_only_nonmatching_optional_prefix_words() {
    for (pattern, reduced) in [
        (r"(?i)\b(?:Notice-)?KTS\b", true),
        (r"(?i)\b(?:Entry/)?QZX\b", true),
        (r"(?i)\b(?:KTS-)?KTS\b", false),
        (r"(?i)\b(?:KTS-extra-)?KTS\b", false),
        (r"(?i)\b(?:Entry_)?QZX\b", false),
        (r"(?i)\b(?:Notice-)?KTS\B", false),
    ] {
        let (source, _) =
            emitted(RegexBuilder::new("OptionalWord", pattern).dialect(Dialect::Rust));
        let bodies = count_bodies(&source);
        if reduced {
            assert!(
                bodies.iter().any(|body| {
                    body.contains("count_folded_suffix_nonempty (bytes)")
                        && !body.contains("FoldedBoundaryLiteralSet")
                        && !body.to_ascii_lowercase().contains("notice-")
                        && !body.to_ascii_lowercase().contains("entry/")
                }),
                "{pattern}: {bodies:?}"
            );
            assert!(source.contains("FOLDED_SUFFIX_PROBE . find_pairs_where"));
            assert!(source.contains("eq_ignore_ascii_case"));
            continue;
        }
        let Some(body) = bodies
            .iter()
            .find(|body| body.contains("FoldedBoundaryLiteralSet :: new"))
        else {
            assert!(!bodies.is_empty(), "{pattern}: {bodies:?}");
            continue;
        };
        let initializer = body
            .split("FoldedBoundaryLiteralSet :: new")
            .nth(1)
            .expect("folded initializer")
            .split("])")
            .next()
            .expect("literal list");
        assert_eq!(initializer.matches('"').count(), 4, "{pattern}: {body}");
    }
}
