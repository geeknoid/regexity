//! Parser unit tests -- and the authoritative statement of where a parser test
//! belongs.
//!
//! Parser coverage is spread over four files, which is deliberate but was not
//! written down, so the natural place to add a case was ambiguous and what was
//! covered where was hard to reason about. The rule is *what the test needs to
//! see*:
//!
//! | Home | Sees | Add a case here when |
//! |------|------|----------------------|
//! | `parser/tests.rs` (this file) | crate internals: `parse_with`, `dialect_hint`, the `Node` tree, the pre-scan | the assertion is about a *tree shape* or a parser-internal invariant, and no user could observe it directly |
//! | `coverage_tests/` | crate internals, whole pipeline | the case is one of a broad sweep of patterns through parse -> reduce -> emit, and the point is that the path is exercised |
//! | `tests/parse_errors.rs` | the published `RegexBuilder` only | the assertion is about the *text* a user sees when a pattern is rejected; snapshotted with `insta` |
//! | `tests/dialects.rs` | the published `RegexBuilder` only | the assertion is about which dialects admit a construct |
//!
//! Two consequences worth stating, because both have been got wrong before.
//! First, a test that only needs the public API belongs *outside* `src/`: an
//! in-crate test keeps compiling when a `pub` item is narrowed to `pub(crate)`,
//! so it cannot notice that a published API disappeared. Second, `parse_errors`
//! compiles under a permissive dialect on purpose, so a dialect gate does not
//! pre-empt the syntax diagnostic the case was written for; a case about the
//! gate itself therefore belongs in `dialects.rs`, not here.

use super::super::*;

#[test]
fn dialect_hint_reads_naturally_for_every_arity() {
    // No dialect has the construct: there is nothing to suggest switching to.
    assert_eq!(dialect_hint(&[]), "no dialect supports it");
    // Exactly one: singular, and it is the one suggested.
    let one = dialect_hint(&["DotNet"]);
    assert!(one.starts_with("available in the DotNet dialect;"), "{one}");
    assert!(one.contains("`dialect = DotNet`") && one.contains("Dialect::DotNet"));
    // More than one: plural, listing all and suggesting the first.
    let many = dialect_hint(&["Pcre", "DotNet"]);
    assert!(
        many.starts_with("available in the Pcre, DotNet dialects;"),
        "{many}"
    );
    assert!(many.contains("Dialect::Pcre"));
}

/// The pre-scan counts capturing groups, and the parser counts them again while
/// building the tree. Nothing in the pattern language may make the two disagree:
/// the pre-scan's total bounds backreferences and decides whether `\12` is an
/// octal escape or a backreference, so a miscount changes what the pattern
/// *means*, not merely what `capture_count` reports.
///
/// `parse_with` asserts the two agree, so every case here would panic rather
/// than return a wrong number if the pre-scan drifted. The explicit
/// `capture_count` assertions pin the second half: that the agreed number is the
/// *right* one, which an assertion comparing two equally-wrong walkers could not
/// establish on its own.
mod capture_prescan {
    use crate::builder::regex_options::RegexOptions;
    use crate::dialect::Dialect;
    use crate::parser::*;

    #[track_caller]
    fn count(pattern: &str, dialect: Dialect) -> u32 {
        parse_with(pattern, RegexOptions::NONE, b'\n', dialect.profile())
            .expect("pattern should parse")
            .capture_count
    }

    #[track_caller]
    fn pcre(pattern: &str) -> u32 {
        count(pattern, Dialect::Pcre)
    }

    /// `(?#…)` bodies are comments, so parens inside them are text.
    #[test]
    fn inline_comments_contribute_no_groups() {
        assert_eq!(pcre(r"(?#a group ( here )x"), 0);
        assert_eq!(pcre(r"(a)(?#((()(b)"), 2, "only `(a)` and `(b)` capture");
        // The parser stops at the first `)` without honouring escapes, so the
        // comment ends early and `(c)` is a real group.
        assert_eq!(pcre(r"(?#esc \)(c)"), 1);
        // An unterminated comment is a parse error rather than a miscount, so
        // the two walkers never have to agree about it.
        assert!(
            parse_with(
                r"(?#unterminated (",
                RegexOptions::NONE,
                b'\n',
                Dialect::Pcre.profile(),
            )
            .is_err(),
            "an unterminated `(?#` comment should be rejected"
        );
    }

    /// In x-mode a `#` runs to end of line, and parens in that run are text.
    #[test]
    fn extended_mode_comments_contribute_no_groups() {
        assert_eq!(pcre("(?x) # a ( comment\n(a)"), 1);
        assert_eq!(pcre("(?x)(a) # ((( \n (b)"), 2);
        // Without x-mode the very same text is a group and two literals.
        assert_eq!(pcre("# a ( comment)\n"), 1);
        // `(?x:…)` scopes the flag: after the group `#` is literal again, so
        // `(c)` is a group. Were x-mode to leak, `#(c)` would be a comment and
        // the count would be 0.
        assert_eq!(pcre("(?x:a # ( \n )#(c)"), 1);
        // A bare `(?x)` inside a group ends at that group's close, so the `#`
        // after it is a literal and the `(` that follows opens a second group.
        // The pre-scan has to scope it identically or the counts diverge.
        assert_eq!(pcre("((?x)a) # ( ) \n"), 2);
        // Inside the group it is still in force: this `#` does start a comment,
        // so the `(` in it is text and only the outer group counts.
        assert_eq!(pcre("((?x)a # ( \n) (b)"), 2);
        // Turning x-mode back off restores `#` as a literal.
        assert_eq!(pcre("(?x)(?-x)# ( )\n"), 1);
    }

    /// Under `(?n)` a bare `(…)` opens a body but takes no number, so the
    /// pre-scan has to model the flag or the two counts diverge — and the total
    /// it produces decides whether `\12` is a backreference or an octal escape.
    #[test]
    fn explicit_capture_removes_the_bare_groups_number() {
        assert_eq!(pcre(r"(?n)(a)(?<x>b)"), 1, "only `x` takes a number");
        assert_eq!(pcre(r"(a)(?n)(b)(?<x>c)"), 2, "the flag starts where it is");
        // Scoped to its own body.
        assert_eq!(pcre(r"(?n:(a))(b)"), 1);
        // Bare inside a group, so it ends at that group's close: the outer `(`
        // is read before the flag is set and counts, the inner does not, and the
        // `(b)` after the close counts again.
        assert_eq!(pcre(r"((?n)(a))(b)"), 2);
        // `(?-n)` restores automatic capture.
        assert_eq!(pcre(r"(?n)(a)(?-n)(b)"), 1);
        // Nested bare groups under the flag: none of them count.
        assert_eq!(pcre(r"(?n)((a)(b))"), 0);
        // The control: the same shapes without the flag.
        assert_eq!(pcre(r"(a)(?<x>b)"), 2);
        assert_eq!(pcre(r"((a)(b))"), 3);
    }

    /// The `(1)` of a conditional is a reference, not a group.
    #[test]
    fn conditional_references_are_not_groups() {
        assert_eq!(pcre(r"(a)(?(1)b|c)"), 1);
        assert_eq!(pcre(r"(a)?(?(1)b)"), 1);
        assert_eq!(pcre(r"(a)(?(1)(x)|y)"), 2, "`(x)` in the yes-branch counts");
        // A named reference, which resolves against the groups seen so far.
        assert_eq!(pcre(r"(?<n>a)(?(n)b|c)"), 1);
        // An *expression* condition really is a group, and must still count.
        assert_eq!(pcre(r"(?((a)|b)c|d)"), 2);
        // A lookahead condition is a body but not a capture.
        assert_eq!(pcre(r"(?(?=a)b|c)"), 0);
    }

    /// A class ends at its true end, so parens after it are classified correctly.
    #[test]
    fn character_classes_are_skipped_whole() {
        assert_eq!(pcre(r"[()](a)"), 1);
        assert_eq!(pcre(r"[]()](a)"), 1, "a leading `]` is a member");
        assert_eq!(pcre(r"[^]()](a)"), 1);
        assert_eq!(pcre(r"[\]()](a)"), 1, "an escaped `]` is a member");
        // A POSIX class carries a `]` that does not end the enclosing class.
        assert_eq!(pcre(r"[[:alpha:]()](a)"), 1);
        // Java and Rust nest classes; the inner `]` must not end the outer one.
        assert_eq!(count(r"[a[b]()](x)", Dialect::Java), 1);
        assert_eq!(count(r"[a&&[^b]()](x)", Dialect::Rust), 1);
        // .NET spells subtraction `-[…]`, which nests without an operator.
        assert_eq!(count(r"[a-z-[b]](x)", Dialect::DotNet), 1);
    }

    /// Forms that look like groups and are not, each of which would desynchronize
    /// the paren tracking if it were consumed as a body.
    #[test]
    fn non_capturing_forms_contribute_no_groups() {
        assert_eq!(pcre(r"(?:a)(?=b)(?!c)(?<=d)(?<!e)"), 0);
        assert_eq!(pcre(r"(?>a)(?i)(?i:b)"), 0);
        assert_eq!(pcre(r"(?P<n>a)(?P=n)(b)"), 2);
    }

    /// A `(?N)` subroutine call has no body and takes no number. Read as
    /// anything else its `)` would close a group that was never opened, so every
    /// later group's flags would be restored from the wrong entry.
    #[test]
    fn subroutine_calls_contribute_no_groups() {
        assert_eq!(pcre(r"(a)(?1)"), 1);
        assert_eq!(pcre(r"(a)(?1)(b)"), 2);
        assert_eq!(
            pcre(r"(a)(b)(?2)(c)"),
            3,
            "a many-digit call is consumed whole"
        );
        // The call sits inside a group whose flags must survive it.
        assert_eq!(pcre("((?x)(a)(?2) # ( \n)(b)"), 3);
        // Recursive: the call is inside the very group it names.
        assert_eq!(pcre(r"(a(?1)?)"), 1);
    }

    /// Under `(?|…)` every alternative numbers from the same base, so the count
    /// is the widest branch's rather than the total number of opening parens.
    #[test]
    fn branch_reset_numbers_every_alternative_from_the_same_base() {
        assert_eq!(pcre(r"(?|(a)|(b))"), 1, "two parens, one group");
        assert_eq!(pcre(r"(?|(a)(b)|(c))"), 2, "the widest branch decides");
        assert_eq!(pcre(r"(?|(a)|(b)(c))(d)"), 3, "and later groups continue");
        // Groups before the reset are untouched, and the base is where they end.
        assert_eq!(pcre(r"(z)(?|(a)|(b))"), 2);
        // A `|` inside a nested group belongs to that group, not to the reset.
        assert_eq!(pcre(r"(?|(a|q)|(b))"), 1);
        assert_eq!(pcre(r"(?|((a)|q)|(b))"), 2);
        // A nested branch reset resets against its own base.
        assert_eq!(pcre(r"(?|(a)(?|(b)|(c))|(d))"), 2);
        // The control: the same shapes as an ordinary non-capturing group.
        assert_eq!(pcre(r"(?:(a)|(b))"), 2);
    }
}
