//! Public generated API regressions; no private frontend test seam is required.

#![allow(clippy::unwrap_used, reason = "fixtures assert that captures exist")]

use regexity::{Regex, RegexSet};
use regexity_macros::{regex, regex_set};

regex!(OpenOperand, r"^\c((a)$", dialect = Pcre);
regex!(CommentOperand, r"(?x)^\c#(a)$", dialect = Pcre);
regex!(ClassOperand, r"^\c[(a)$", dialect = Pcre);
regex!(CloseOperand, r"(?x)^\c)(a)$", dialect = Pcre);
regex!(ResetOperands, r"^(?|\c((a)|\c[(b))$", dialect = Pcre);
regex!(LiteralControl, r"^\\c(a)$", dialect = Pcre);
regex!(NamedOperand, r"^\c((?<tail>a)\k<tail>$", dialect = Pcre);
regex!(ResetBackref, r"(?x)^(?|\c)(a)|\c#(b))\1$", dialect = Pcre);

fn assert_capture(regex: &impl Regex, text: &str, tail: &str) {
    assert_eq!(regex.captures_len(), 2, "{:?}", regex.as_str());
    assert!(regex.is_match(text));
    assert_eq!(regex.count(text), 1);
    assert_eq!(regex.find(text).map(|m| m.range()), Some(0..text.len()));
    let captures = regex.captures(text).expect("fixture must match");
    assert_eq!(captures.len(), 2);
    let whole = captures.get(0).expect("whole match");
    assert_eq!((whole.range(), whole.as_str()), (0..text.len(), text));
    let group = captures.get(1).expect("real capture after the operand");
    assert_eq!((group.range(), group.as_str()), (1..1 + tail.len(), tail));
    assert_eq!(
        regex
            .captures_at(text, 0)
            .expect("test fixture must compile or produce the expected match")
            .get(1),
        Some(group)
    );
    assert_eq!(regex.find_iter(text).count(), 1);
    assert_eq!(regex.captures_iter(text).count(), 1);
    assert!(!regex.is_match(""));
    assert!(!regex.is_match("za"));
    assert!(!regex.is_match(format!("!{text}")));
}

#[test]
fn native_pcre_control_witnesses_publish_exact_capture_fields() {
    // PCRE2: \c( = h, \c# = c, \c[ = ESC, and \c) = i.
    assert_capture(&OpenOperand, "ha", "a");
    assert_capture(&CommentOperand, "ca", "a");
    assert_capture(&ClassOperand, "\x1ba", "a");
    assert_capture(&CloseOperand, "ia", "a");
}

#[test]
fn branch_reset_operands_share_one_capture_slot() {
    assert_capture(&ResetOperands, "ha", "a");
    assert_capture(&ResetOperands, "\x1bb", "b");
    assert_capture(&ResetBackref, "iaa", "a");
    assert_capture(&ResetBackref, "cbb", "b");
    assert!(!ResetBackref.is_match("iab"));
}

#[test]
fn literal_backslash_c_and_named_capture_keep_their_identity() {
    assert_eq!(LiteralControl.as_str(), r"^\\c(a)$");
    let captures = LiteralControl
        .captures(r"\ca")
        .expect("literal backslash c");
    assert_eq!(captures.len(), 2);
    assert_eq!(
        captures
            .get(0)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        0..3
    );
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .range(),
        2..3
    );
    assert!(!LiteralControl.is_match("\x01a"));
    assert_capture(&NamedOperand, "haa", "a");
    let captures = NamedOperand
        .captures("haa")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(captures.name("tail"), captures.get(1));
}

regex_set!(EmptySet, []);
regex_set!(EmptyMember, [""]);
regex_set!(
    #[derive(Clone, Copy, Debug)]
    pub DecodedMembers,
    [r"^alpha$", "^a\nb$", "^\u{e9}$", r"^\x{e9}$", r"^\d+$"],
);
regex_set!(
    ConfiguredMembers,
    [r"^ a . b $", r"^ z $"],
    case_insensitive,
    multi_line,
    dot_matches_new_line,
    ignore_whitespace,
    dialect = Pcre,
);
regex_set!(DialectMembers, [r"(?<=<)a", r"b(?=>)"], dialect = DotNet);
regex_set!(ByteMembers, [r"(?-u)^\xFF$", r"^a$"], bytes);

fn assert_members(set: &impl RegexSet, text: &str, expected: &[usize]) {
    let matches = set.matches(text);
    assert_eq!(matches.iter().collect::<Vec<_>>(), expected, "{text:?}");
    assert_eq!(set.is_match(text), !expected.is_empty(), "{text:?}");
}

#[test]
fn empty_set_differs_from_a_set_with_an_empty_pattern() {
    for text in ["", "a", "\u{e9}"] {
        assert_members(&EmptySet, text, &[]);
        assert_members(&EmptyMember, text, &[0]);
    }
}

#[test]
fn raw_cooked_unicode_and_duplicate_members_preserve_indices() {
    for (text, expected) in [
        ("", &[][..]),
        ("alpha", &[0][..]),
        ("a\nb", &[1][..]),
        ("\u{e9}", &[2, 3][..]),
        ("123", &[4][..]),
        ("ALPHA", &[][..]),
        ("xalpha", &[][..]),
    ] {
        assert_members(&DecodedMembers, text, expected);
    }
    let copied = DecodedMembers;
    assert_members(&copied, "\u{e9}", &[2, 3]);
}

#[test]
fn set_options_and_dialect_apply_to_every_member() {
    assert_members(&ConfiguredMembers, "A\nB", &[0]);
    assert_members(&ConfiguredMembers, "ignored\nZ\nignored", &[1]);
    assert_members(&ConfiguredMembers, "A\nB\nZ", &[0, 1]);
    assert_members(&ConfiguredMembers, "ab", &[]);
    assert_members(&DialectMembers, "<a b>", &[0, 1]);
    assert_members(&DialectMembers, "a b", &[]);
}

#[test]
fn byte_set_preserves_non_utf8_patterns_and_member_order() {
    use regexity::bytes::RegexSet as _;

    assert_eq!(ByteMembers.matches([0xff]).iter().collect::<Vec<_>>(), [0]);
    assert_eq!(ByteMembers.matches(b"a").iter().collect::<Vec<_>>(), [1]);
    assert!(!ByteMembers.is_match(b""));
    assert!(!ByteMembers.is_match([0xfe]));
}
