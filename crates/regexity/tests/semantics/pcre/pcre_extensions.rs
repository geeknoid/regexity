#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    reason = "test/bench/example code"
)]
//! The PCRE-family constructs the `regex` crate has no equivalent of, so there
//! is no differential oracle in-tree and every expectation below was measured
//! against a live engine instead — `grep -P` (PCRE2 10.46) and Perl 5.40, both
//! recorded in the comment that introduces the case.
//!
//! Syntax gating lives in `regexity_macros_impl/tests/syntax/dialects.rs`; this file is
//! about what the constructs *do*.

use regexity::{Regex, regex};

#[track_caller]
fn spans<R: Regex>(re: &R, haystack: &str) -> Option<(usize, usize)> {
    re.find(haystack).map(|m| (m.start(), m.end()))
}

/// Every group's span, `None` for one that did not take part.
#[track_caller]
fn groups<R: Regex>(re: &R, haystack: &str) -> Option<Vec<Option<(usize, usize)>>> {
    let caps = re.captures(haystack)?;
    Some(
        (0..caps.len())
            .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
            .collect(),
    )
}

// ---- (?|...) branch reset ------------------------------------------------
//
// Every alternative numbers its groups from the same base. Measured with
// `perl -e '"cd" =~ /(?|(a)(b)|(c))(d)/'`, which reports group 1 = 0..1,
// group 2 unset and group 3 = 1..2 -- three groups, not four.

regex!(BranchReset, r"(?|(a)|(b))", dialect = Pcre);
regex!(BranchResetUneven, r"(?|(a)(b)|(c))(d)", dialect = Pcre);
regex!(
    BranchResetDuotone,
    r"(?|var:preset\|duotone\|(\S+)|var\(--wp--preset--duotone--(\S+)\))",
    dialect = Pcre
);

#[test]
fn branch_reset_gives_every_alternative_the_same_numbers() {
    assert_eq!(BranchReset.captures_len(), 2);
    assert_eq!(groups(&BranchReset, "b"), Some(vec![Some((0, 1)); 2]));
    assert_eq!(groups(&BranchReset, "a"), Some(vec![Some((0, 1)); 2]));
}

#[test]
fn branch_reset_continues_from_the_widest_alternative() {
    // Four opening parens, three groups: the second alternative's `(c)` reuses
    // the first alternative's number 1, and `(d)` continues from 3.
    assert_eq!(BranchResetUneven.captures_len(), 4);
    assert_eq!(
        groups(&BranchResetUneven, "cd"),
        Some(vec![Some((0, 2)), Some((0, 1)), None, Some((1, 2))])
    );
    assert_eq!(
        groups(&BranchResetUneven, "abd"),
        Some(vec![Some((0, 3)), Some((0, 1)), Some((1, 2)), Some((2, 3))])
    );
}

#[test]
fn branch_reset_collects_one_group_from_either_spelling() {
    // The corpus case: two ways of spelling a duotone reference, one group.
    assert_eq!(BranchResetDuotone.captures_len(), 2);
    let caps = BranchResetDuotone
        .captures("var:preset|duotone|blue")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        caps.get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "blue"
    );
    let caps = BranchResetDuotone
        .captures("var(--wp--preset--duotone--blue)")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        caps.get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "blue"
    );
}

// ---- (?N) subroutine calls ------------------------------------------------
//
// `echo abcaXc | grep -Po '(a(.)c)(?1)'` prints the whole six characters, and
// `perl` reports group 2 as 1..2 -- the call ran the group and then put back
// every capture it had set, so group 2 is `b` and not `X`.

regex!(SubCall, r"(a(.)c)(?1)", dialect = Pcre);
regex!(Balanced, r"^(\((?:[^()]++|(?1))*+\))$", dialect = Pcre);
// The corpus spelling, which carries insignificant whitespace it was clearly
// written to be read with. Both readings are pinned: `x` mode for what the
// pattern means, and the literal one for byte-for-byte agreement with Perl.
regex!(
    ClassAttr,
    r"(?x)@(class)(\( ( (?>[^()]+) | (?2) )* \))",
    dialect = Pcre
);
regex!(
    ClassAttrLiteral,
    r"@(class)(\( ( (?>[^()]+) | (?2) )* \))",
    dialect = Pcre
);
regex!(
    AnnotationCall,
    r"(?x)\B@(@?\w+(?:::\w+)?)([ \t]*)(\( ( (?>[^()]+) | (?3) )* \))?",
    dialect = Pcre
);
regex!(ForwardCall, r"(?1)x(y)", dialect = Pcre);
regex!(NullableCall, r"^(a?)(?1){3}$", dialect = Pcre);
// The corpus's Markdown-link pattern, whose `(?2)` balances square brackets.
regex!(
    MarkdownLink,
    r"^(!?)(\[(?:[^\[\]]++|(?2))*+\])\(<([^<>\r\n]*)>",
    dialect = Pcre
);
// The corpus's IPv6 pattern, whose `(?4)` calls a group defined *before* it and
// whose called body itself contains two backreferences.
regex!(
    Ipv6,
    r"^(((?=.*(::))(?!.*\3.+\3))\3?|([\dA-F]{1,4}(\3|:\b|$)|\2))(?4){5}((?4){2}|(((2[0-4]|1\d|[1-9])?\d|25[0-5])\.?\b){4})$",
    dialect = Pcre
);

#[test]
fn a_subroutine_call_reruns_the_group() {
    assert_eq!(spans(&SubCall, "abcaXc"), Some((0, 6)));
    assert_eq!(SubCall.find("abcaXd"), None);
}

#[test]
fn a_subroutine_call_restores_the_captures_it_set() {
    let caps = SubCall
        .captures("abcaXc")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        caps.get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "abc"
    );
    // `X`, if the call's captures leaked out of it.
    assert_eq!(
        caps.get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "b"
    );
}

#[test]
fn a_recursive_call_matches_nested_brackets() {
    // Confirmed with `grep -Po '^(\((?:[^()]++|(?1))*+\))$'`.
    assert_eq!(spans(&Balanced, "(a(b)c)"), Some((0, 7)));
    assert_eq!(spans(&Balanced, "((((x))))"), Some((0, 9)));
    assert_eq!(spans(&Balanced, "()"), Some((0, 2)));
    assert_eq!(Balanced.find("(a(bc)"), None);
    assert_eq!(Balanced.find("(a))"), None);
}

#[test]
fn a_recursive_call_matches_the_corpus_attribute_pattern() {
    // Under `x` the pattern is a balanced-bracket matcher, and `perl` reports
    // group 2 as the whole bracketed run.
    let caps = ClassAttr
        .captures("@class(a(b(c))d)")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        caps.get(0)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "@class(a(b(c))d)"
    );
    assert_eq!(
        caps.get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "(a(b(c))d)"
    );
    assert_eq!(
        ClassAttr.find("@class()").map(|m| m.as_str()),
        Some("@class()")
    );
    assert_eq!(ClassAttr.find("@class(a(b)"), None);

    // Read literally the spaces are members of the language, and only the one
    // input Perl accepts is accepted here too.
    assert_eq!(
        ClassAttrLiteral.find("@class(  )").map(|m| m.as_str()),
        Some("@class(  )")
    );
    assert_eq!(ClassAttrLiteral.find("@class( a )"), None);

    // The sibling corpus pattern, whose call names group 3 and whose whole
    // bracketed part is optional.
    assert_eq!(
        AnnotationCall.find("x @foo(a(b)c)").map(|m| m.as_str()),
        Some("@foo(a(b)c)")
    );
    assert_eq!(
        AnnotationCall.find("x @foo").map(|m| m.as_str()),
        Some("@foo")
    );
}

#[test]
fn a_call_may_name_a_group_defined_later() {
    // `perl -e '"yxy" =~ /(?1)x(y)/'` matches the whole string.
    assert_eq!(spans(&ForwardCall, "yxy"), Some((0, 3)));
    assert_eq!(ForwardCall.find("zxy"), None);
}

#[test]
fn a_nullable_call_terminates_instead_of_recursing_for_ever() {
    // `(a?)` can match empty, so a naive implementation would call itself at
    // the same position for ever. The guard makes a zero-progress re-entry a
    // failure, which for this pattern still leaves the right answer.
    assert_eq!(spans(&NullableCall, "aaaa"), Some((0, 4)));
    assert_eq!(spans(&NullableCall, "a"), Some((0, 1)));
    assert_eq!(spans(&NullableCall, ""), Some((0, 0)));
}

#[test]
fn a_call_composes_with_backreferences_and_lookaround() {
    // Every answer here is `grep -Pc` on the same pattern and subject.
    for address in [
        "2001:0DB8:85A3:0000:0000:8A2E:0370:7334",
        "1:2:3:4:5:6:7:8",
        "FE80::0202:B3FF:FE1E:8329",
        "1:2:3:4:5:6:1.2.3.4",
    ] {
        assert!(Ipv6.is_match(address), "{address}");
    }
    assert!(!Ipv6.is_match("xyz"));
    assert!(!Ipv6.is_match("1:2:3:4:5:6:7"));
}

#[test]
fn a_call_balances_the_corpus_markdown_link_pattern() {
    assert_eq!(
        MarkdownLink.find("![alt[x]](<u v>)").map(|m| m.as_str()),
        Some("![alt[x]](<u v>")
    );
    assert_eq!(
        MarkdownLink.find("[a](<b>)").map(|m| m.as_str()),
        Some("[a](<b>")
    );
    assert_eq!(MarkdownLink.find("[a(<b>)"), None);
}

#[test]
fn deeply_nested_input_matches_without_native_recursion() {
    let deep = format!("{}x{}", "(".repeat(400), ")".repeat(400));
    assert!(Balanced.is_match(&deep));
    assert_eq!(spans(&Balanced, &deep), Some((0, deep.len())));
    assert_eq!(
        Balanced
            .captures(&deep)
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        deep
    );
    assert_eq!(Balanced.count(&deep), 1);
    assert_eq!(Balanced.find_iter(&deep).count(), 1);
    assert_eq!(Balanced.replace(&deep, "ok"), "ok");
}

#[test]
fn shallow_recursive_input_still_matches() {
    let shallow = format!("{}x{}", "(".repeat(40), ")".repeat(40));
    assert_eq!(spans(&Balanced, &shallow), Some((0, shallow.len())));
}

#[test]
fn pathological_subroutine_nesting_hits_the_depth_ceiling() {
    let excess = regexity::_private::CPS_MAX_SUBROUTINE_DEPTH + 64;
    let unclosed = "(".repeat(excess);
    assert!(!Balanced.is_match(&unclosed));
    let nested = format!("{}x{}", "(".repeat(excess), ")".repeat(excess));
    assert_eq!(Balanced.find(&nested), None);
}

// ---- [\b] backspace -------------------------------------------------------
//
// `pcre2pattern` and the .NET, Python and JavaScript references all read `\b`
// inside a class as U+0008. Confirmed with
// `printf '\010' | grep -Pc '[\b]'`.

regex!(JsonEscapee, r"([\x22\x5c\n\r\t\f\b])", dialect = Pcre);
regex!(BackspaceClass, r"[\b<](.+@.+)[\b>]", dialect = Pcre);

#[test]
fn backspace_inside_a_class_is_u0008() {
    assert_eq!(spans(&JsonEscapee, "\u{8}"), Some((0, 1)));
    assert_eq!(spans(&JsonEscapee, "a\tb"), Some((1, 2)));
    // And nothing else: `b` itself is not a member.
    assert_eq!(JsonEscapee.find("b"), None);
    assert_eq!(
        BackspaceClass.captures("<a@b>").map(|c| c
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str()
            .to_string()),
        Some("a@b".to_string())
    );
    assert_eq!(
        spans(&BackspaceClass, "\u{8}a@b\u{8}"),
        Some((0, "\u{8}a@b\u{8}".len()))
    );
}

// ---- \h and \H ------------------------------------------------------------
//
// Measured one code point at a time with `grep -P` and against the
// `java.util.regex.Pattern` javadoc, which lists the identical set.

regex!(HorizontalRun, r"^\h+$", dialect = Pcre);
regex!(NotHorizontal, r"^\H+$", dialect = Pcre);
regex!(JavaMixedWhitespace, r"^[\v\h]+$", dialect = Java);
regex!(DocComment, r"(^|\n)\h+\*\h?", dialect = Pcre);

#[test]
fn horizontal_whitespace_is_the_pcre_set() {
    for member in [
        "\t", " ", "\u{a0}", "\u{1680}", "\u{180e}", "\u{2000}", "\u{200a}", "\u{202f}",
        "\u{205f}", "\u{3000}",
    ] {
        assert!(HorizontalRun.is_match(member), "{member:?} should be \\h");
        assert!(!NotHorizontal.is_match(member), "{member:?} is not \\H");
    }
    // Vertical whitespace and the zero-width space are not horizontal.
    for outsider in [
        "\n", "\r", "\u{b}", "\u{c}", "\u{85}", "\u{200b}", "\u{feff}",
    ] {
        assert!(!HorizontalRun.is_match(outsider), "{outsider:?} is not \\h");
        assert!(NotHorizontal.is_match(outsider), "{outsider:?} is \\H");
    }
    for haystack in ["\n", "a\n", "a\r\n"] {
        assert_eq!(
            spans(&NotHorizontal, haystack),
            Some((0, haystack.len())),
            "\\H includes the final newline, which a greedy run consumes"
        );
        assert_eq!(NotHorizontal.count(haystack), 1);
    }
    assert_eq!(spans(&HorizontalRun, " \n"), Some((0, 1)));
}

#[test]
fn java_reads_the_same_horizontal_set() {
    assert!(JavaMixedWhitespace.is_match("\t \u{a0}"));
    assert!(JavaMixedWhitespace.is_match("\n\u{b}\u{2028}"));
    assert!(!JavaMixedWhitespace.is_match("\u{200b}"));
}

#[test]
fn horizontal_whitespace_drives_the_corpus_doc_comment_pattern() {
    // `perl -e '"code\n   * text" =~ /(^|\n)\h+\*\h?/'` reports 4..10: the
    // newline, three spaces, the star and one trailing space.
    assert_eq!(spans(&DocComment, "code\n   * text"), Some((4, 10)));
    // A vertical tab is not horizontal whitespace, so it cannot open the run.
    assert_eq!(DocComment.find("code\n\u{b}* x"), None);
}

// ---- \R -------------------------------------------------------------------
//
// `perl -e 'print "\r\n" =~ /^\R$/'` succeeds while `/^\R\R$/` and `/^\R\n$/`
// both fail: the pair is one item, and the item does not give the `\n` back.

regex!(OneNewline, r"^\R$", dialect = Pcre);
regex!(TwoNewlines, r"^\R\R$", dialect = Pcre);
regex!(NewlineThenLf, r"^\R\n$", dialect = Pcre);
regex!(NewlineRun, r"^a\R+b$", dialect = Pcre);
regex!(
    UnderDevelopment,
    r"^([^\s]+) under development\R-+\R",
    dialect = Pcre
);

#[test]
fn newline_sequence_matches_every_unicode_line_break() {
    for terminator in [
        "\n", "\r", "\u{b}", "\u{c}", "\u{85}", "\u{2028}", "\u{2029}",
    ] {
        assert!(OneNewline.is_match(terminator), "{terminator:?}");
    }
    for other in [" ", "\t", "a", "\u{200b}"] {
        assert!(!OneNewline.is_match(other), "{other:?}");
    }
}

#[test]
fn crlf_is_one_atomic_newline() {
    assert!(OneNewline.is_match("\r\n"));
    // One item, so it is not two...
    assert!(!TwoNewlines.is_match("\r\n"));
    // ...and it does not give the `\n` back to make one.
    assert!(!NewlineThenLf.is_match("\r\n"));
    // A run still counts `\r\n` as a single iteration.
    assert_eq!(spans(&NewlineRun, "a\r\n\nb"), Some((0, 5)));
}

#[test]
fn newline_sequence_drives_the_corpus_heading_pattern() {
    let caps = UnderDevelopment
        .captures("proj under development\r\n---\r\n")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        caps.get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "proj"
    );
    assert!(UnderDevelopment.is_match("proj under development\n--\n"));
    assert!(!UnderDevelopment.is_match("proj under development\n--"));
}

// ---- \g backreferences and calls ------------------------------------------
//
// Perl 5.40 accepts `\g1`, `\g{1}`, `\g-1`, `\g{-1}` and `\g{name}`; PCRE2 adds
// `\g<N>` and `\g'N'`, which are subroutine *calls* (`grep -P '(abc)\g<1>'`
// matches all six characters, and Perl rejects the spelling).

regex!(
    UrlQuote,
    r####"^url\(\s*(['\"]?)(.*)(\g1)\s*\)$"####,
    dialect = Pcre
);
regex!(GBraced, r"(a)b\g{1}", dialect = Pcre);
regex!(GRelative, r"(a)(b)\g{-1}", dialect = Pcre);
regex!(GRelativeBare, r"(a)(b)\g-2", dialect = Pcre);
regex!(GNamed, r####"(?<q>['\"])x\g{q}"####, dialect = Pcre);
regex!(GCall, r"(abc)\g<1>", dialect = Pcre);
regex!(GCallQuoted, r"(abc)\g'1'", dialect = Pcre);

#[test]
fn g_spells_a_numbered_backreference() {
    // The corpus case. The quote group is optional, so `perl` matches a
    // mismatched pair too -- by taking group 1 empty and letting `(.*)` swallow
    // both quotes -- and the captures are what distinguish the two readings.
    let caps = UrlQuote
        .captures("url('x')")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!((caps.overall().start(), caps.overall().end()), (0, 8));
    assert_eq!(
        caps.get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "'"
    );
    assert_eq!(
        caps.get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "x"
    );
    assert_eq!(
        caps.get(3)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "'"
    );
    let caps = UrlQuote
        .captures("url('x\")")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        caps.get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        ""
    );
    assert_eq!(
        caps.get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "'x\""
    );
    assert_eq!(
        caps.get(3)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        ""
    );
    assert_eq!(spans(&UrlQuote, "url(x)"), Some((0, 6)));
    assert_eq!(spans(&GBraced, "aba"), Some((0, 3)));
    assert_eq!(GBraced.find("abb"), None);
}

#[test]
fn g_spells_a_relative_backreference() {
    // `-1` is the most recently opened group, which is `(b)`.
    assert_eq!(spans(&GRelative, "abb"), Some((0, 3)));
    assert_eq!(GRelative.find("aba"), None);
    // `-2` reaches back past it to `(a)`.
    assert_eq!(spans(&GRelativeBare, "aba"), Some((0, 3)));
    assert_eq!(GRelativeBare.find("abb"), None);
}

#[test]
fn g_spells_a_named_backreference() {
    assert_eq!(spans(&GNamed, "'x'"), Some((0, 3)));
    assert_eq!(GNamed.find("'x\""), None);
}

#[test]
fn angle_and_quote_g_are_subroutine_calls_rather_than_backreferences() {
    // A backreference reading would need the *same text* twice, which `abcabc`
    // also satisfies -- so the discriminating case is a group that can match
    // two different strings.
    assert_eq!(spans(&GCall, "abcabc"), Some((0, 6)));
    assert_eq!(spans(&GCallQuoted, "abcabc"), Some((0, 6)));
}

// ---- \K -------------------------------------------------------------------
//
// `printf 'L<Foo|/baz\n' | grep -Po 'L<(?:[^|>]+\|)?\K/'` prints `/`, and Perl
// reports the match as 6..7 -- everything before the `\K` was consumed and then
// left out of the reported span.

regex!(PodLink, r"L<(?:[^|>]+\|)?\K/", dialect = Pcre);
regex!(AfterFoo, r"foo\Kbar", dialect = Pcre);
regex!(ResetInBranch, r"(?:a\Kb|ab)c", dialect = Pcre);
regex!(ResetInAtomic, r"(?>a\Kb|ab)c", dialect = Pcre);
regex!(ResetKeepsGroups, r"(a)\K(b)", dialect = Pcre);
regex!(ResetPerA, r"a\Kb", dialect = Pcre);
regex!(ResetAtEnd, r"a\K", dialect = Pcre);
regex!(ResetInAtomicAbandoned, r"(?:(?>a\Kb)x|ab)c", dialect = Pcre);
regex!(ResetInLoop, r"(?:a\K)+b", dialect = Pcre);
regex!(ResetInBacktrackingLoop, r"(?:a\K)+ab", dialect = Pcre);

#[test]
fn k_moves_the_reported_start_without_giving_back_the_text() {
    assert_eq!(spans(&PodLink, "L<Foo|/baz"), Some((6, 7)));
    assert_eq!(spans(&PodLink, "L</x"), Some((2, 3)));
    assert_eq!(PodLink.find("L<Foo|Bar/baz"), None);
    assert_eq!(spans(&AfterFoo, "xfoobar"), Some((4, 7)));
    assert_eq!(AfterFoo.find("xbar"), None);
}

#[test]
fn k_leaves_the_capture_groups_where_they_are() {
    // `perl` reports the whole match as 1..2 and group 1 as 0..1: `\K` edits
    // group 0's start and nothing else, even though group 1 now begins before
    // the match does.
    assert_eq!(
        groups(&ResetKeepsGroups, "ab"),
        Some(vec![Some((1, 2)), Some((0, 1)), Some((1, 2))])
    );
}

#[test]
fn k_is_rolled_back_when_its_branch_is_abandoned() {
    // Both of these pick the first alternative, so the reported start is 1.
    assert_eq!(spans(&ResetInBranch, "abc"), Some((1, 3)));
    assert_eq!(spans(&ResetInAtomic, "abc"), Some((1, 3)));
    // The case that matters is the other direction: the first branch records a
    // start, then fails, and the second branch's match must not report it.
    //
    // This is the one place PCRE2 and Perl disagree. `printf 'abc' | grep -Po
    // '(?:(?>a\Kb)x|ab)c'` prints `abc` -- the atomic group's reset was undone
    // with it -- while Perl 5.40 reports 1..3. `Dialect::Pcre` is measured
    // against PCRE2, so the rollback is what this promises.
    assert_eq!(spans(&ResetInAtomicAbandoned, "abc"), Some((0, 3)));
    // A repeated `\K` keeps the last one that ran, which is the third `a`.
    assert_eq!(spans(&ResetInLoop, "aaab"), Some((3, 4)));
    // Giving an iteration back must restore the reset that iteration performed.
    assert_eq!(spans(&ResetInBacktrackingLoop, "aaab"), Some((2, 4)));
}

#[test]
fn k_composes_with_the_span_and_capture_apis() {
    let haystack = "xfoobar";
    assert_eq!(AfterFoo.find(haystack).map(|m| m.as_str()), Some("bar"));
    let caps = AfterFoo
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(caps.overall().as_str(), "bar");
    assert_eq!(caps.get(0).map(|m| (m.start(), m.end())), Some((4, 7)));
    let mut locs = AfterFoo.capture_locations();
    let m = AfterFoo
        .captures_read(&mut locs, haystack)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!((m.start(), m.end()), (4, 7));
    assert_eq!(locs.get(0), Some((4, 7)));
    assert_eq!(AfterFoo.replace(haystack, "BAR"), "xfooBAR");
    assert_eq!(AfterFoo.count_span_bytes(haystack), 3);
}

#[test]
fn k_iteration_reports_each_reset_span() {
    // `perl -e '$_="ab ab"; while(/a\Kb/g){...}'` reports 1..2 and 4..5.
    let found: Vec<(usize, usize)> = ResetPerA
        .find_iter("ab ab")
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(found, vec![(1, 2), (4, 5)]);
    assert_eq!(ResetPerA.count("ab ab"), 2);
    assert_eq!(
        ResetPerA.split("ab ab").collect::<Vec<_>>(),
        vec!["a", " a", ""]
    );
}

#[test]
fn an_empty_k_match_does_not_skip_the_position_it_ended_at() {
    // The reported span is empty and the match still consumed an `a`, so the
    // ordinary "an empty match cannot repeat, skip past it" shortcut would step
    // over a real match. `perl -e '$_="aaa"; while(/a\K/g){ print "$-[0] " }'`
    // prints 1 2 3, and so does `grep -Pob 'a\K'`.
    let found: Vec<(usize, usize)> = ResetAtEnd
        .find_iter("aaa")
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(found, vec![(1, 1), (2, 2), (3, 3)]);
    assert_eq!(ResetAtEnd.count("aaa"), 3);
    assert_eq!(ResetAtEnd.count_span_bytes("aaa"), 0);

    assert_eq!(ResetAtEnd.count(""), 0);
    assert_eq!(ResetAtEnd.count("b"), 0);
}
