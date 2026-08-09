//! Parser smoke tests: validate tree shapes for representative patterns.

use crate::ast::{AnchorKind, BoundaryKind, INFINITE, LoopKind, Node, SingleUnit};
// Only the `unicode-script` polarity test uses these.
use crate::builder::regex_options::RegexOptions;
#[cfg(feature = "unicode-script")]
use crate::char_class::{Builtin, ClassItem};
use crate::dialect::Dialect;
use crate::dir::Dir;
use crate::parser::{MAX_NESTING_DEPTH, parse, parse_with};
use crate::reduce::reduce;

fn p(pattern: &str) -> Node {
    reduce(
        parse(pattern, RegexOptions::NONE)
            .expect("should parse")
            .root,
        Dir::Forward,
    )
}

fn p_opts(pattern: &str, options: RegexOptions) -> Node {
    reduce(
        parse(pattern, options).expect("should parse").root,
        Dir::from(options.contains(RegexOptions::RIGHT_TO_LEFT)),
    )
}

/// Parse in a specific dialect. Needed for character-class set operations, which
/// are the one area where dialects disagree on what a *valid* pattern means
/// rather than on which constructs exist.
fn p_dialect(pattern: &str, dialect: Dialect) -> Node {
    p_dialect_opts(pattern, dialect, RegexOptions::NONE)
}

fn p_dialect_opts(pattern: &str, dialect: Dialect, options: RegexOptions) -> Node {
    reduce(
        parse_with(pattern, options, b'\n', dialect.profile())
            .expect("should parse")
            .root,
        Dir::Forward,
    )
}

#[test]
fn octal_escape_when_enabled() {
    // `\141` is octal 'a' under OCTAL; a backref otherwise (no group here -> the
    // octal path is what makes it a literal).
    assert_eq!(p_opts(r"\141", RegexOptions::OCTAL), Node::One('a'));
    // `\101\102` -> "AB".
    assert_eq!(
        p_opts(r"\101\102", RegexOptions::OCTAL),
        Node::Multi("AB".into())
    );
}

#[test]
fn octal_backref_takes_precedence() {
    // `(a)\1` keeps `\1` as a backreference even with OCTAL, since group 1 exists.
    match p_opts(r"(a)\1", RegexOptions::OCTAL) {
        Node::Concatenate(parts) => {
            assert!(
                parts
                    .iter()
                    .any(|n| matches!(n, Node::Backreference { index: 1, .. }))
            );
        }
        other => panic!("expected a concatenation with a backreference, got {other:?}"),
    }
}

#[test]
fn javascript_legacy_numeric_escapes_follow_annex_b() {
    let no_u = RegexOptions::ECMA_SCRIPT;
    assert_eq!(
        p_dialect_opts(r"\101", Dialect::JavaScript, no_u),
        Node::One('A')
    );
    assert_eq!(
        p_dialect_opts(r"\8\9", Dialect::JavaScript, no_u),
        Node::Multi("89".into())
    );
    assert_eq!(
        p_dialect_opts(r"\400\777", Dialect::JavaScript, no_u),
        Node::Multi(" 0?7".into()),
        "a leading 4..=7 consumes at most one following octal digit"
    );

    let Node::Concatenate(parts) = p_dialect_opts(r"()()()\11", Dialect::JavaScript, no_u) else {
        panic!("captures followed by an octal escape should concatenate");
    };
    assert!(matches!(parts.last(), Some(Node::One('\t'))));
}

#[test]
fn javascript_unicode_mode_rejects_legacy_numeric_escapes() {
    for pattern in [r"\01", r"\101", r"\8", r"\9"] {
        parse_with(
            pattern,
            RegexOptions::NONE,
            b'\n',
            Dialect::JavaScript.profile(),
        )
        .unwrap_err();
    }
    assert_eq!(
        p_dialect(r"\0", Dialect::JavaScript),
        Node::One('\0'),
        "a bare null escape remains valid in Unicode mode"
    );
}

#[test]
fn numbered_backref_to_undefined_group_is_error() {
    // `\2` when only one capture group exists must be rejected, not silently
    // parsed as `Backreference { index: 0 }` (a whole-match backref) followed by
    // a literal `2`.
    parse(r"(a)\2", RegexOptions::NONE).expect_err(r"\2 with one group must fail");
    // No groups at all: `\1` is an undefined backreference, not index 0.
    parse(r"\1", RegexOptions::NONE).expect_err(r"\1 with no groups must fail");
    // The greedy partial-consume behaviour is still correct: `\12` with a single
    // group is a backref to group 1 followed by a literal `2`, which parses fine.
    parse(r"(a)\12", RegexOptions::NONE).expect(r"\12 = backref 1 then literal 2");
}

#[test]
fn repetition_bound_overflow_is_error() {
    // A quantifier bound that overflows `u32` must be rejected, not silently
    // clamped to `u32::MAX`.
    parse(r"a{4294967296}", RegexOptions::NONE).expect_err("overflowing bound must fail");
    parse(r"a{0,42949672999}", RegexOptions::NONE).expect_err("overflowing max must fail");
    // A bound at the `u32::MAX` boundary still parses.
    parse(r"a{4294967295}", RegexOptions::NONE).expect("u32::MAX bound must parse");
}

#[test]
fn literal_run() {
    assert_eq!(p("abc"), Node::Multi("abc".into()));
}

#[test]
fn single_char() {
    assert_eq!(p("a"), Node::One('a'));
}

#[test]
fn star_specializes_to_single_loop() {
    // A trailing loop is reduced to an atomic loop.
    assert_eq!(
        p("a*"),
        Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Atomic,
        }
    );
}

#[test]
fn star_stays_greedy_when_followed() {
    // `a*b`: `a` and `b` are disjoint, so the loop becomes atomic.
    match p("a*b") {
        Node::Concatenate(v) => match &v[0] {
            Node::SingleLoop { kind, .. } => assert_eq!(*kind, LoopKind::Atomic),
            other => panic!("unexpected {other:?}"),
        },
        other => panic!("unexpected {other:?}"),
    }
    // `a*[ab]`: the following set overlaps 'a', so the loop must stay greedy.
    match p("a*[ab]c") {
        Node::Concatenate(v) => match &v[0] {
            Node::SingleLoop { kind, .. } => assert_eq!(*kind, LoopKind::Greedy),
            other => panic!("unexpected {other:?}"),
        },
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn lazy_and_possessive() {
    match p("a*?") {
        Node::SingleLoop { kind, .. } => assert_eq!(kind, LoopKind::Lazy),
        other => panic!("unexpected {other:?}"),
    }
    match p("a*+") {
        Node::SingleLoop { kind, .. } => assert_eq!(kind, LoopKind::Atomic),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn brace_quantifiers() {
    match p("a{2,5}") {
        Node::SingleLoop { min, max, .. } => {
            assert_eq!((min, max), (2, 5));
        }
        other => panic!("unexpected {other:?}"),
    }
    match p("a{3}") {
        Node::SingleLoop { min, max, .. } => assert_eq!((min, max), (3, 3)),
        other => panic!("unexpected {other:?}"),
    }
    // A brace that isn't a valid quantifier is a literal.
    assert_eq!(p("a{x}"), Node::Multi("a{x}".into()));
}

#[test]
fn alternation() {
    match p("ab|cd") {
        Node::Alternate(v) => {
            assert_eq!(v.len(), 2);
            assert_eq!(v[0], Node::Multi("ab".into()));
            assert_eq!(v[1], Node::Multi("cd".into()));
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn anchors() {
    assert_eq!(p(r"\A"), Node::Anchor(AnchorKind::Beginning));
    assert_eq!(p(r"\z"), Node::Anchor(AnchorKind::End));
    // ^ outside multiline is Beginning.
    assert_eq!(p("^"), Node::Anchor(AnchorKind::Beginning));
}

#[test]
fn multiline_anchors() {
    let n = parse("^", RegexOptions::MULTILINE).unwrap().root;
    assert_eq!(n, Node::Anchor(AnchorKind::Bol));
}

#[test]
fn capture_numbering() {
    let parsed = parse(r"(a)(?<name>b)(c)", RegexOptions::NONE).unwrap();
    assert_eq!(parsed.capture_count, 3);
    assert_eq!(parsed.capture_names.get("name"), Some(&2));
}

#[test]
fn noncapturing_and_atomic_groups() {
    assert_eq!(p("(?:abc)"), Node::Multi("abc".into()));
    // `(?>a*)` reduces to an atomic single-char loop (atomic wrapper is absorbed).
    match p("(?>a*)") {
        Node::SingleLoop { kind, .. } => assert_eq!(kind, LoopKind::Atomic),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn lookarounds() {
    match p("(?=abc)") {
        Node::Lookaround {
            negative, behind, ..
        } => assert_eq!((negative, behind), (false, false)),
        other => panic!("unexpected {other:?}"),
    }
    match p("(?<!abc)") {
        Node::Lookaround {
            negative, behind, ..
        } => assert_eq!((negative, behind), (true, true)),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn backreferences() {
    match p(r"(a)\1") {
        Node::Concatenate(v) => match &v[1] {
            Node::Backreference { index, .. } => assert_eq!(*index, 1),
            other => panic!("unexpected {other:?}"),
        },
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn named_backreference() {
    match p(r"(?<x>a)\k<x>") {
        Node::Concatenate(v) => match &v[1] {
            Node::Backreference { index, .. } => assert_eq!(*index, 1),
            other => panic!("unexpected {other:?}"),
        },
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn char_class_basic() {
    match p("[a-z0-9]") {
        Node::Set(cc) => {
            assert!(!cc.negated);
            assert!(cc.contains('c'));
            assert!(cc.contains('5'));
            assert!(!cc.contains('A'));
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn negated_single_is_notone() {
    assert_eq!(p("[^a]"), Node::Notone('a'));
}

#[test]
fn class_subtraction_is_dotnet_only() {
    // .NET reads `-[...]` as set subtraction.
    match p_dialect("[a-z-[aeiou]]", Dialect::DotNet) {
        Node::Set(cc) => {
            assert!(cc.contains('b'));
            assert!(!cc.contains('a'));
            assert!(!cc.contains('e'));
        }
        other => panic!("unexpected {other:?}"),
    }

    // PCRE has no subtraction, so the same text is the set `{a-z, -, [, aeiou}`
    // followed by a literal `]`. Confirmed against `grep -P`, which matches "[]"
    // in "abcz-[]".
    match p_dialect("[a-z-[aeiou]]", Dialect::Pcre) {
        Node::Concatenate(parts) => match parts.as_slice() {
            [Node::Set(cc), Node::One(']')] => {
                assert!(cc.contains('a') && cc.contains('e'));
                assert!(cc.contains('-') && cc.contains('['));
            }
            other => panic!("unexpected {other:?}"),
        },
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn class_set_operators_are_rust_only() {
    // Rust: `[a-e--c-g]` is `(a-e) -- (c-g)` = {a, b}.
    match p_dialect("[a-e--c-g]", Dialect::Rust) {
        Node::Set(cc) => {
            assert!(cc.contains('a') && cc.contains('b'));
            assert!(!cc.contains('c') && !cc.contains('e') && !cc.contains('g'));
        }
        other => panic!("unexpected {other:?}"),
    }

    // Java has `&&` but not `--`, so the same text is a plain union there.
    match p_dialect("[a-e&&c-g]", Dialect::Java) {
        Node::Set(cc) => {
            assert!(cc.contains('c') && cc.contains('d') && cc.contains('e'));
            assert!(!cc.contains('a') && !cc.contains('g'));
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn ignore_case_literal() {
    let n = parse("a", RegexOptions::IGNORE_CASE).unwrap().root;
    match n {
        Node::Set(cc) => {
            assert!(cc.contains('a'));
            assert!(cc.contains('A'));
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn conditional_backreference() {
    match p("(a)(?(1)b|c)") {
        Node::Concatenate(v) => match &v[1] {
            Node::BackreferenceConditional { index, .. } => assert_eq!(*index, 1),
            other => panic!("unexpected {other:?}"),
        },
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn x_mode_whitespace_and_comments() {
    let n = reduce(
        parse(
            "a b c # comment\n d",
            RegexOptions::IGNORE_PATTERN_WHITESPACE,
        )
        .unwrap()
        .root,
        Dir::Forward,
    );
    assert_eq!(n, Node::Multi("abcd".into()));
}

#[test]
fn dot_and_singleline() {
    // `.` reduces to Notone('\n').
    assert_eq!(p("."), Node::Notone('\n'));
    // `.` in singleline mode matches everything, including '\n'.
    match reduce(
        parse(".", RegexOptions::SINGLELINE).unwrap().root,
        Dir::Forward,
    ) {
        Node::Set(cc) => assert!(cc.contains('\n')),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn common_prefix_extraction() {
    // `cat|car` -> `ca[tr]` (Concat of "ca" and a merged set).
    match p("cat|car") {
        Node::Concatenate(v) => {
            assert_eq!(v[0], Node::Multi("ca".into()));
            match &v[1] {
                Node::Set(cc) => {
                    assert!(cc.contains('t'));
                    assert!(cc.contains('r'));
                    assert!(!cc.contains('x'));
                }
                other => panic!("unexpected suffix {other:?}"),
            }
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn general_loop_made_atomic() {
    // `(a+)+b`: the following `b` is disjoint from the loop body's first char,
    // and every character the body matches is one it could start with, so the
    // outer loop becomes atomic.
    match p("(a+)+b") {
        Node::Concatenate(v) => match &v[0] {
            Node::Loop { kind, .. } => assert_eq!(*kind, LoopKind::Atomic),
            other => panic!("unexpected {other:?}"),
        },
        other => panic!("unexpected {other:?}"),
    }
}

/// Disjointness alone is not enough: it says giving an iteration back is
/// useless, not that every blocked path ends in the same place. A body that can
/// both vary its width and match characters outside its own first set can end
/// elsewhere by re-matching an iteration, so it must stay greedy.
#[test]
fn general_loop_with_a_variable_width_body_stays_greedy() {
    // `(?:a|ab)+c`: the body starts with `a` but can also consume `b`, and it
    // matches one character or two. On "abc" the answer depends on retrying the
    // first iteration as `ab`, so atomicity here loses the match outright.
    match p("(?:a|ab)+c") {
        Node::Concatenate(v) => match &v[0] {
            Node::Loop { kind, .. } => assert_eq!(*kind, LoopKind::Greedy),
            other => panic!("unexpected {other:?}"),
        },
        other => panic!("unexpected {other:?}"),
    }

    // One width is the other way to qualify, so a body that always consumes the
    // same number of characters is still made atomic even though it can match
    // characters outside its own first set.
    match p("(?:ab)+c") {
        Node::Concatenate(v) => match &v[0] {
            Node::Loop { kind, .. } => assert_eq!(*kind, LoopKind::Atomic),
            other => panic!("unexpected {other:?}"),
        },
        other => panic!("unexpected {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Mutation-focused unit tests: these pin the exact tree shapes / class
// membership produced by parser helpers whose logic mutants the differential
// corpus cannot distinguish (optimisation-invariant match results).
// ---------------------------------------------------------------------------

/// Parse WITHOUT the reduce pass, so parse-time specializations (e.g. `single_unit`
/// in `make_loop`, or class-shorthand builtins) are observed directly.
fn root_opts(pattern: &str, options: RegexOptions) -> Node {
    parse(pattern, options).expect("should parse").root
}

fn root(pattern: &str) -> Node {
    root_opts(pattern, RegexOptions::NONE)
}

#[test]
fn ascii_word_selects_boundary_kind() {
    // `ascii_word()` = ECMA_SCRIPT || NON_UNICODE. Pin every input so forcing the
    // fn to a constant, or `||`->`&&`, flips at least one boundary kind.
    assert_eq!(
        root_opts(r"\b", RegexOptions::NONE),
        Node::Boundary(BoundaryKind::Boundary)
    );
    assert_eq!(
        root_opts(r"\b", RegexOptions::ECMA_SCRIPT),
        Node::Boundary(BoundaryKind::EcmaBoundary)
    );
    assert_eq!(
        root_opts(r"\b", RegexOptions::NON_UNICODE),
        Node::Boundary(BoundaryKind::EcmaBoundary)
    );
    // `\B` mirrors the same selection.
    assert_eq!(
        root_opts(r"\B", RegexOptions::NONE),
        Node::Boundary(BoundaryKind::NonBoundary)
    );
    assert_eq!(
        root_opts(r"\B", RegexOptions::NON_UNICODE),
        Node::Boundary(BoundaryKind::NonEcmaBoundary)
    );
}

/// `\d \D \w \W \s \S` must select the Unicode builtin without `NON_UNICODE`, and
/// the ASCII builtin with it. Discriminating characters distinguish the two so the
/// `if ascii` guard flips (true/false) and arm deletions are all caught; the
/// asserted `Node::Set` shape also catches deletion of the `'D'/'W'/'S'` arms
/// (which would otherwise fall through to a literal `One('D')` etc.).
#[test]
fn class_shorthand_respects_unicode_mode() {
    // Discriminators: only the Unicode variant contains these.
    let arabic_five = '\u{0665}'; // ٥  — Unicode decimal digit, not ASCII
    let e_acute = '\u{00E9}'; // é   — alphanumeric, not ASCII
    let nbsp = '\u{00A0}'; // non-breaking space — Unicode whitespace, not ASCII

    let set = |pat: &str, opts: RegexOptions| match root_opts(pat, opts) {
        Node::Set(cc) => cc,
        other => panic!("{pat} in {opts:?} should be a Set, got {other:?}"),
    };

    // \d : Unicode Digit vs AsciiDigit.
    assert!(set(r"\d", RegexOptions::NONE).contains(arabic_five));
    assert!(!set(r"\d", RegexOptions::NON_UNICODE).contains(arabic_five));
    // \D : negations of the above.
    assert!(!set(r"\D", RegexOptions::NONE).contains(arabic_five));
    assert!(set(r"\D", RegexOptions::NON_UNICODE).contains(arabic_five));

    // \w : Unicode Word vs AsciiWord.
    assert!(set(r"\w", RegexOptions::NONE).contains(e_acute));
    assert!(!set(r"\w", RegexOptions::NON_UNICODE).contains(e_acute));
    // \W : negations.
    assert!(!set(r"\W", RegexOptions::NONE).contains(e_acute));
    assert!(set(r"\W", RegexOptions::NON_UNICODE).contains(e_acute));

    // \s : Unicode Space vs AsciiSpace.
    assert!(set(r"\s", RegexOptions::NONE).contains(nbsp));
    assert!(!set(r"\s", RegexOptions::NON_UNICODE).contains(nbsp));
    // \S : negations.
    assert!(!set(r"\S", RegexOptions::NONE).contains(nbsp));
    assert!(set(r"\S", RegexOptions::NON_UNICODE).contains(nbsp));
}

/// `[a-a]` is a valid one-element range, so the `hi < lo` order check must use `<`
/// (a `<=` mutant would reject the equal endpoints).
#[test]
fn equal_class_range_is_accepted() {
    let parsed = parse("[a-a]", RegexOptions::NONE).expect("[a-a] should parse");
    match parsed.root {
        Node::One('a') => {}
        Node::Set(cc) => assert!(cc.contains('a')),
        other => panic!("unexpected {other:?}"),
    }
}

/// POSIX classes: the closing `:]` requires BOTH `:` and `]` (so the `&&` cannot
/// become `||`), and consuming it advances by `+2` (not `-2`).
#[test]
fn posix_class_parsing_is_exact() {
    // `+2` advance: `[[:digit:]]` is exactly the ASCII-digit builtin.
    match root("[[:digit:]]") {
        Node::Set(cc) => {
            assert!(cc.contains('5'));
            assert!(!cc.contains('a'));
            // A `-2` rewind would re-scan `digit:` as literal members.
            assert!(!cc.contains(':'));
            assert!(!cc.contains('t'));
        }
        other => panic!("unexpected {other:?}"),
    }

    // `&&`->`||`: with a stray `:x` the closer is `:` but NOT `]`, so it is NOT a
    // POSIX class; the members are the literal characters, not the digit builtin.
    match root("[[:digit:x]]") {
        Node::Concatenate(v) => match &v[0] {
            Node::Set(cc) => {
                assert!(cc.contains('x'));
                assert!(!cc.contains('5'));
            }
            other => panic!("unexpected first element {other:?}"),
        },
        other => panic!("unexpected {other:?}"),
    }

    // Negated POSIX class: the `^` skip must land on the name, so `[[:^digit:]]`
    // is the ASCII-not-digit builtin (matches letters, not ASCII digits).
    match root("[[:^digit:]]") {
        Node::Set(cc) => {
            assert!(cc.contains('a'));
            assert!(!cc.contains('5'));
        }
        other => panic!("unexpected {other:?}"),
    }
}

/// `single_unit` specializes a loop body to `SingleLoop`; each match arm (One /
/// Notone / Set) must be retained, and the fn must not return `None`.
#[test]
fn single_unit_specializes_every_atom() {
    match root("a*") {
        Node::SingleLoop { unit, .. } => assert_eq!(unit, SingleUnit::One('a')),
        other => panic!("a* should be a SingleLoop{{One}}, got {other:?}"),
    }
    match root("[^a]*") {
        Node::SingleLoop { unit, .. } => assert_eq!(unit, SingleUnit::Notone('a')),
        other => panic!("[^a]* should be a SingleLoop{{Notone}}, got {other:?}"),
    }
    match root("[ab]*") {
        Node::SingleLoop { unit, .. } => {
            assert!(matches!(unit, SingleUnit::Set(_)));
        }
        other => panic!("[ab]* should be a SingleLoop{{Set}}, got {other:?}"),
    }
}

/// `scan_group_name` feeds prescan's capture numbering: the Python `(?P<` skip must
/// use `+1` (not `-1`/`*1`), and the lookbehind arm must reject `(?<=`/`(?<!` so a
/// `>` inside a lookbehind is not mistaken for a group-name terminator.
#[test]
fn scan_group_name_numbers_and_skips() {
    // Python named capture: the `i + 1` skip of `P` must land on `<`.
    let parsed = parse("(?P<pn>a)", RegexOptions::NONE).expect("should parse");
    assert_eq!(parsed.capture_names.get("pn"), Some(&1));

    // Lookbehind arm delete: a `>` inside `(?<=...)` must NOT register a capture.
    let lb = parse("(?<=a>b)c", RegexOptions::NONE).expect("should parse");
    assert!(
        lb.capture_names.is_empty(),
        "lookbehind must not register a capture name, got {:?}",
        lb.capture_names
    );
    assert_eq!(lb.capture_count, 0);

    // The `(?P<` detection is an AND of both chars: a non-capturing group whose
    // body starts with `<x>` must NOT be seen as a Python capture (an `&&`->`||`
    // there would spuriously register the capture name "x").
    let ncg = parse("(?:<x>)", RegexOptions::NONE).expect("should parse");
    assert!(
        ncg.capture_names.is_empty(),
        "non-capturing group must not register a capture, got {:?}",
        ncg.capture_names
    );
    assert_eq!(ncg.capture_count, 0);
}

/// `parse_python_group` reads the name after consuming `<` with `+= 1`; a `-=`/`*=`
/// mutant would fold `<`/`P` into the captured name.
#[test]
fn python_group_captures_clean_name() {
    match root("(?P<pyname>a)") {
        Node::Capture { name, number, .. } => {
            assert_eq!(name, Some("pyname".to_string()));
            assert_eq!(number, 1);
        }
        other => panic!("unexpected {other:?}"),
    }
}

/// `\G` is the `\G` (contiguous-match) start anchor; deleting the `'G'` match arm in
/// `parse_backslash` would drop it (falling through to a literal / error).
#[test]
fn backslash_g_is_start_anchor() {
    assert_eq!(root(r"\G"), Node::Anchor(AnchorKind::Start));
}

/// `(?'name'...)`: the quoted capture is group #1 named "name". A `*=`/`-=` on the
/// capture counter in `parse_named_group_quote`, or deleting the `Some('\'')` arm in
/// the free `scan_group_name` prescan, breaks the number/name.
#[test]
fn quoted_named_group_numbers_and_names() {
    let parsed = parse(r"(?'name'\d+)", RegexOptions::NONE).expect("should parse");
    assert_eq!(parsed.capture_names.get("name"), Some(&1));
    assert_eq!(parsed.capture_count, 1);
    match parsed.root {
        Node::Capture { number, name, .. } => {
            assert_eq!(number, 1);
            assert_eq!(name, Some("name".to_string()));
        }
        other => panic!("expected a quoted capture group, got {other:?}"),
    }
}

/// `\p{Greek}` bakes to positive `CharRanges`; `\P{Greek}` to `NotCharRanges`. The
/// `c == 'p'` match guard picks the polarity — forcing it to `true`/`false` flips it.
#[cfg(feature = "unicode-script")]
#[test]
fn unicode_property_polarity_is_exact() {
    let pos = root(r"\p{Greek}");
    assert!(
        matches!(&pos, Node::Set(cc)
            if matches!(cc.items.as_slice(), [ClassItem::Builtin(Builtin::CharRanges(_))])),
        "\\p{{Greek}} must bake to positive CharRanges, got {pos:?}"
    );
    let neg = root(r"\P{Greek}");
    assert!(
        matches!(&neg, Node::Set(cc)
            if matches!(cc.items.as_slice(), [ClassItem::Builtin(Builtin::NotCharRanges(_))])),
        "\\P{{Greek}} must bake to NotCharRanges, got {neg:?}"
    );
}

/// `\x41` accumulates hex digits via `val * 16 + d`; mutating that arithmetic (to
/// `+`, `/`, or `*`) yields a different code point.
#[test]
fn hex_escape_accumulates_digits() {
    assert_eq!(root(r"\x41"), Node::One('A')); // 0x41
    assert_eq!(root(r"\x7a"), Node::One('z')); // 0x7A
}

/// `\cA` is Ctrl-A = `0x41 ^ 0x40` = `0x01`. `|` would give `0x41` ('A'); `&` would
/// give `0x40` ('@').
#[test]
fn control_escape_uses_xor_0x40() {
    assert_eq!(root(r"\cA"), Node::One('\u{01}'));
}
#[test]
fn common_prefix_keeps_branch_suffix() {
    match p(r"ab.|ac.") {
        Node::Concatenate(v) => {
            let alt = v.last().expect("prefix + alternation");
            match alt {
                Node::Alternate(branches) => {
                    assert_eq!(branches.len(), 2);
                    for b in branches {
                        match b {
                            Node::Concatenate(parts) => assert_eq!(
                                parts.len(),
                                2,
                                "each branch must keep its trailing '.', got {b:?}"
                            ),
                            other => {
                                panic!("branch must retain the '.' suffix, got {other:?}")
                            }
                        }
                    }
                }
                other => panic!("expected an alternation of suffixes, got {other:?}"),
            }
        }
        other => panic!("unexpected {other:?}"),
    }
}

/// The nesting limit is a stack guard, so it has to hold on both recursive
/// cycles and it has to be exact at the boundary.
///
/// Before this limit existed, ~1500 nested groups did not produce a compile
/// error: the parser recursed until the process died. Expanded inside `rustc`
/// that is a SIGSEGV reported as "rustc unexpectedly overflowed its stack! this
/// is a bug", which sends the user to the wrong bug tracker.
///
/// The at-the-limit cases are the ones that make this non-vacuous. A guard that
/// merely rejected "very deep" patterns would pass an over-the-limit assertion
/// while quietly refusing legitimate ones, so both sides of the boundary are
/// pinned.
#[test]
fn nesting_deeper_than_the_limit_is_rejected_not_a_stack_overflow() {
    let depth = MAX_NESTING_DEPTH as usize;

    // Groups. The outermost alternation counts as one level, so `depth - 1`
    // wrappers sit exactly at the limit.
    let at_limit = format!("{}a{}", "(?:".repeat(depth - 1), ")".repeat(depth - 1));
    parse(&at_limit, RegexOptions::NONE).expect("nesting exactly at the limit must parse");

    let over = format!("{}a{}", "(?:".repeat(depth), ")".repeat(depth));
    let err = parse(&over, RegexOptions::NONE).expect_err("nesting past the limit must fail");
    assert!(
        err.message.contains("nests more than"),
        "unexpected message: {}",
        err.message
    );

    // Classes are a second, independent cycle through `parse_class_bracket`.
    // Only dialects with set operators nest them -- under PCRE a `[` inside a
    // class is an ordinary literal -- so this half has to be asked in a dialect
    // that actually recurses. `Rust` is the default one.
    let over_class = format!("{}a{}", "[".repeat(depth + 2), "]".repeat(depth + 2));
    let err = parse_with(
        &over_class,
        RegexOptions::NONE,
        b'\n',
        Dialect::Rust.profile(),
    )
    .expect_err("class nesting past the limit must fail");
    assert!(
        err.message.contains("nests more than"),
        "unexpected message: {}",
        err.message
    );
}

/// Depth is a high-water mark, not a running total: a pattern with many
/// *sibling* groups nests only one level deep however many there are.
///
/// This is what stops the guard from rejecting ordinary large patterns, which
/// is the failure mode a naive counter would have.
#[test]
fn sibling_groups_do_not_accumulate_depth() {
    let wide = "(?:a)".repeat(MAX_NESTING_DEPTH as usize * 10);
    parse(&wide, RegexOptions::NONE).expect("sibling groups must not exhaust the depth budget");
}

// ---- Conditionals through the AST traversals ---------------------------
//
// Conditionals parse, and the tests above check that they parse, but until
// these arrived nothing drove one through the traversals that walk the tree:
// `max_char_bytes`, `max_lookbehind`, `max_lookahead` and
// `describe_unbounded` each have a conditional arm that recurses into both
// branches and combines the results, and each is the kind of arm where taking
// `yes` twice instead of `yes` and `no` is invisible. The widths feed window
// sizing and the `push` width check, so a wrong answer is a wrong buffer.
//
// Every expectation below is hand-computed and the two branches are made
// deliberately asymmetric, so an arm that reads one branch twice gets the wrong
// answer whichever branch it doubles.
//
// `width`, `min_length` and `capture_numbers` are the exceptions: they were
// already driven through both conditional forms by `coverage_tests::pipeline`,
// so the backlog item that asked for this was stale on those three.

/// Parse a PCRE pattern without reducing: reduction rewrites conditionals'
/// branches, and these tests are about the traversals, not the rewrites.
fn pcre_raw(pattern: &str) -> Node {
    parse_with(pattern, RegexOptions::NONE, b'\n', Dialect::Pcre.profile())
        .expect("should parse")
        .root
}

#[test]
fn conditional_max_char_bytes_takes_the_wider_branch() {
    // `é` is two bytes, `中` three, `𝔞` four.
    assert_eq!(pcre_raw(r"(a)(?(1)é|a)").max_char_bytes(), 2);
    assert_eq!(pcre_raw(r"(a)(?(1)a|é)").max_char_bytes(), 2);
    assert_eq!(pcre_raw(r"(a)(?(1)中|𝔞)").max_char_bytes(), 4);
    // The expression form ignores its condition here: the condition consumes
    // nothing, so it contributes no character the window must hold.
    assert_eq!(pcre_raw(r"(?(?=𝔞)a|é)").max_char_bytes(), 2);
}

#[test]
fn conditional_lookbehind_and_lookahead_span_every_child() {
    // Backreference form: only the branches exist, and they differ.
    let b = pcre_raw(r"(a)(?(1)(?<=xx)|(?<=yyyy))");
    assert_eq!(b.max_lookbehind(), 4);
    assert_eq!(pcre_raw(r"(a)(?(1)(?<=yyyy)|(?<=xx))").max_lookbehind(), 4);
    let f = pcre_raw(r"(a)(?(1)(?=xx)|(?=yyyy))");
    assert_eq!(f.max_lookahead(), 4);
    assert_eq!(pcre_raw(r"(a)(?(1)(?=yyyy)|(?=xx))").max_lookahead(), 4);

    // Expression form: the condition is a third child, and it is the only one
    // of the three that the backreference form does not have. Making it the
    // widest is the only way to tell an arm that forgot it.
    assert_eq!(pcre_raw(r"(?(?<=zzzzz)(?<=xx)|(?<=y))").max_lookbehind(), 5);
    assert_eq!(pcre_raw(r"(?(?=zzzzz)(?=xx)|(?=y))").max_lookahead(), 5);
}

#[test]
fn conditional_describe_unbounded_names_the_branch_that_is_unbounded() {
    // Finite on both sides: nothing to describe.
    assert_eq!(pcre_raw(r"(a)(?(1)b|ccc)").describe_unbounded(), None);
    // Unbounded in `yes`, in `no`, and in both.
    for p in [r"(a)(?(1)b*|c)", r"(a)(?(1)b|c*)", r"(a)(?(1)b*|c*)"] {
        let d = pcre_raw(p)
            .describe_unbounded()
            .expect("should be unbounded");
        assert!(d.contains("unbounded quantifier"), "{p}: {d}");
    }

    // A backreference in a branch is unbounded for its own reason, and the
    // message has to say which -- `or_else` means only the first is reported.
    let d = pcre_raw(r"(a)(?(1)\1|c)")
        .describe_unbounded()
        .expect("should be unbounded");
    assert!(d.contains("backreference"), "{d}");
}

#[test]
fn alternation_counts_only_participating_capture_groups() {
    let parsed = parse(r"(a)|(b)", RegexOptions::NONE).expect("pattern parses");
    assert_eq!(parsed.root.static_capture_count(), Some(1));
}
