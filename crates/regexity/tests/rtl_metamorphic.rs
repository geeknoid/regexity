//! Metamorphic testing for right-to-left matching.
//!
//! `right_to_left` has no differential oracle and will not get one. No
//! in-process Rust crate implements .NET's RTL semantics, and neither a .NET
//! runtime nor a JVM is a reasonable test dependency. Every other surface in
//! this workspace is checked by comparing against a second engine; this one has
//! to be checked against *itself*, under a transformation.
//!
//! # The equivalence
//!
//! .NET's `RegexOptions.RightToLeft` changes two things at once: the search
//! starts at the end of the haystack and moves leftward, and the pattern itself
//! is matched right to left, so a quantifier consumes characters travelling
//! backwards. Both are the same duality seen from two sides, which gives the
//! property this file rests on:
//!
//! > Matching `P` right-to-left against `H` is the mirror image of matching the
//! > structural reverse `P^R` left-to-right against the reversed haystack `H^R`.
//!
//! A span `[s, e)` found in `H^R` corresponds to `[n - e, n - s)` in `H`, where
//! `n = H.len()`. Leftmost-first preference maps to rightmost-first under the
//! mirror, which is exactly what RTL means, so the *same* match is selected on
//! both sides rather than merely some match.
//!
//! # How the reverse is taken
//!
//! `P^R` is *not* `P` with its characters reversed. It is `P` with its
//! **concatenation order** reversed, leaving every other operator alone:
//!
//! | construct | reverses to | why |
//! |---|---|---|
//! | `xy` | `yx` | concatenation is the only ordered operator |
//! | `[a-z]`, `\d`, `.` | itself | a single character has no direction |
//! | `x*`, `x{2,3}` | `(x^R)*` | repetition of a reversed body, same bounds |
//! | `x\|y` | `x^R\|y^R` | alternation is unordered in *position* |
//! | `^`, `\A` | `$`, `\z` | start of input becomes end of input |
//! | `\b` | `\b` | a boundary is defined symmetrically |
//! | `(?=x)` | `(?<=x^R)` | lookahead becomes lookbehind |
//! | `(?<=x)` | `(?=x^R)` | and back |
//!
//! Alternation deserves a word: reversing does not reorder the branches,
//! because leftmost-first preference is over *branch order*, not text position,
//! and the mirror preserves it.
//!
//! Capture groups mirror positionally like any other span, and keep their
//! numbers: group `k` in `P` is group `k` in `P^R` as long as the reversal does
//! not reorder the groups' textual appearance. It does — `(a)(b)` reverses to
//! `(b)(a)` — so the pairings below state the group correspondence explicitly
//! wherever it is not the identity, and the assertions compare the *set* of
//! group spans under the permutation rather than assuming group `k` maps to
//! group `k`.
//!
//! # Why the pairs are written by hand
//!
//! Deriving `P^R` mechanically would mean writing an AST reverser, and that
//! reverser would be a second implementation of the very directional reasoning
//! the emitters use — a bug in one would very likely be mirrored in the other,
//! and the test would agree with the code while both were wrong. Written out by
//! hand, each pair is an independent statement of intent that a reader can check
//! against the table above.
//!
//! Haystacks here are ASCII-only, so byte offsets and character offsets
//! coincide and the mirror is plain subtraction. RTL over multi-byte input is
//! covered by the parity corpus and by `coverage_runtime.rs`.

#![allow(missing_docs, clippy::unwrap_used, clippy::panic, reason = "test code")]

use regexity::{Regex, regex};

/// One side of a metamorphic pair: the observations that must mirror.
#[derive(Debug, PartialEq, Eq)]
struct Obs {
    span: Option<(usize, usize)>,
    groups: Option<Vec<Option<(usize, usize)>>>,
}

fn observe<R: Regex>(re: &R, h: &str) -> Obs {
    Obs {
        span: re.find(h).map(|m| (m.start(), m.end())),
        groups: re.captures(h).map(|c| {
            (0..c.len())
                .map(|i| c.get(i).map(|m| (m.start(), m.end())))
                .collect()
        }),
    }
}

/// Mirror an observation taken on the reversed haystack back into the original.
///
/// `perm[i]` is the group number in the *reversed* pattern corresponding to
/// group `i` of the original, so a reversal that reorders groups is stated
/// rather than assumed.
fn mirror(obs: &Obs, n: usize, perm: &[usize]) -> Obs {
    let flip = |(s, e): (usize, usize)| (n - e, n - s);
    Obs {
        span: obs.span.map(flip),
        groups: obs
            .groups
            .as_ref()
            .map(|g| perm.iter().map(|&i| g[i].map(flip)).collect()),
    }
}

/// Assert the metamorphic property for one pattern pair over one haystack.
fn agree<A: Regex, B: Regex>(rtl: &A, rev: &B, h: &str, perm: &[usize], label: &str) {
    let reversed: String = h.chars().rev().collect();
    let got = observe(rtl, h);
    let want = mirror(&observe(rev, &reversed), h.len(), perm);
    assert_eq!(
        got, want,
        "{label}: right-to-left match on {h:?} is not the mirror of the reversed \
         pattern's match on {reversed:?}"
    );
}

/// Haystacks chosen so each pattern below has zero, one and several matches,
/// including matches touching each end.
const HAYSTACKS: &[&str] = &[
    "",
    "a",
    "ab",
    "ba",
    "abc",
    "cba",
    "1",
    "12",
    "123",
    "a1b2c3",
    "1a2b3c",
    "aab",
    "baa",
    "abab",
    "  12  34  ",
    "12ab34",
    "x",
    "xyzzy",
    "aaa111",
    "111aaa",
    "a=1,b=2",
    "2=b,1=a",
];

// ---------------------------------------------------------------------------
// Concatenation: `ab` reverses to `ba`.
regex!(RtlAb, r"ab", right_to_left, dialect = DotNet);
regex!(RevAb, r"ba", dialect = DotNet);

// A quantifier over a single character is its own reverse.
regex!(RtlDigits, r"\d+", right_to_left, dialect = DotNet);
regex!(RevDigits, r"\d+", dialect = DotNet);

// A quantified *sequence*: `(?:ab)+` reverses to `(?:ba)+`.
regex!(RtlAbPlus, r"(?:ab)+", right_to_left, dialect = DotNet);
regex!(RevAbPlus, r"(?:ba)+", dialect = DotNet);

// A quantified sequence with a *neighbour on the side the RTL walk approaches
// from*. `(?:ab)+` is two characters wide, so its first and last classes differ
// (`a` and `b`), and only one of them faces the `b` -- which one depends on the
// direction of travel. Judging that loop by its leading `a` while travelling
// right-to-left proves it disjoint from the `b` and wrongly fixes it atomic, so
// the give-back this pattern needs on "abab" never happens.
regex!(RtlBAbPlus, r"b(?:ab)+", right_to_left, dialect = DotNet);
regex!(RevBAbPlus, r"(?:ba)+b", dialect = DotNet);

// Concatenation of two classes.
regex!(RtlAlphaNum, r"[a-z][0-9]", right_to_left, dialect = DotNet);
regex!(RevAlphaNum, r"[0-9][a-z]", dialect = DotNet);

// Two capture groups: reversal swaps their textual order, so group 1 of the
// original corresponds to group 2 of the reverse.
regex!(
    RtlTwoCaps,
    r"([a-z])([0-9])",
    right_to_left,
    dialect = DotNet
);
regex!(RevTwoCaps, r"([0-9])([a-z])", dialect = DotNet);

// Anchors: `^` reverses to `$`.
regex!(RtlStart, r"^a\w*", right_to_left, dialect = DotNet);
regex!(RevStart, r"\w*a$", dialect = DotNet);

// `$` reverses to `^`.
regex!(RtlEnd, r"\w*c$", right_to_left, dialect = DotNet);
regex!(RevEnd, r"^c\w*", dialect = DotNet);

// A word boundary is symmetric, so it maps to itself.
regex!(RtlBoundary, r"\b\d+", right_to_left, dialect = DotNet);
regex!(RevBoundary, r"\d+\b", dialect = DotNet);

// Alternation: branches reverse individually and keep their order.
regex!(RtlAlt, r"(?:ab|12)", right_to_left, dialect = DotNet);
regex!(RevAlt, r"(?:ba|21)", dialect = DotNet);

// A lazy quantifier, to check that preference mirrors along with position.
regex!(RtlLazy, r"a\w+?c", right_to_left, dialect = DotNet);
regex!(RevLazy, r"c\w+?a", dialect = DotNet);

// A bounded repeat of a sequence.
regex!(RtlBounded, r"(?:a\d){1,2}", right_to_left, dialect = DotNet);
regex!(RevBounded, r"(?:\da){1,2}", dialect = DotNet);

// An optional group inside a concatenation, so the match can be empty in the
// middle and the group can be unset.
regex!(RtlOptional, r"a(\d)?b", right_to_left, dialect = DotNet);
regex!(RevOptional, r"b(\d)?a", dialect = DotNet);

// Lookahead reverses to lookbehind.
regex!(
    RtlLookahead,
    r"\d(?=[a-z])",
    right_to_left,
    dialect = DotNet
);
regex!(RevLookahead, r"(?<=[a-z])\d", dialect = DotNet);

// Lookbehind reverses to lookahead.
regex!(
    RtlLookbehind,
    r"(?<=[a-z])\d",
    right_to_left,
    dialect = DotNet
);
regex!(RevLookbehind, r"\d(?=[a-z])", dialect = DotNet);

// A pattern that can match empty, which is where direction-dependent stepping
// is easiest to get wrong.
regex!(RtlMaybe, r"\d*", right_to_left, dialect = DotNet);
regex!(RevMaybe, r"\d*", dialect = DotNet);

macro_rules! check_pairs {
    ($( $label:literal : $rtl:ident vs $rev:ident , perm = $perm:expr ; )*) => {
        $(
            for h in HAYSTACKS {
                agree(&$rtl, &$rev, h, &$perm, $label);
            }
        )*
    };
}

#[test]
fn right_to_left_mirrors_the_reversed_pattern() {
    check_pairs! {
        "concatenation":        RtlAb        vs RevAb,        perm = [0];
        "quantified class":     RtlDigits    vs RevDigits,    perm = [0];
        "quantified sequence":  RtlAbPlus    vs RevAbPlus,    perm = [0];
        "loop beside a class":  RtlBAbPlus   vs RevBAbPlus,   perm = [0];
        "two classes":          RtlAlphaNum  vs RevAlphaNum,  perm = [0];
        "start anchor":         RtlStart     vs RevStart,     perm = [0];
        "end anchor":           RtlEnd       vs RevEnd,       perm = [0];
        "word boundary":        RtlBoundary  vs RevBoundary,  perm = [0];
        "alternation":          RtlAlt       vs RevAlt,       perm = [0];
        "lazy quantifier":      RtlLazy      vs RevLazy,      perm = [0];
        "bounded repeat":       RtlBounded   vs RevBounded,   perm = [0];
        "lookahead":            RtlLookahead vs RevLookahead, perm = [0];
        "lookbehind":           RtlLookbehind vs RevLookbehind, perm = [0];
        "nullable":             RtlMaybe     vs RevMaybe,     perm = [0];
        // Group 1 of `a(\d)?b` is group 1 of `b(\d)?a`: one group, so identity.
        "optional group":       RtlOptional  vs RevOptional,  perm = [0, 1];
        // `([a-z])([0-9])` reverses to `([0-9])([a-z])`, which swaps the groups'
        // textual order: original group 1 is reverse group 2.
        "two capture groups":   RtlTwoCaps   vs RevTwoCaps,   perm = [0, 2, 1];
    }
}

/// The property must be able to fail, or it proves nothing.
///
/// A mirrored comparison is easy to write in a way that holds vacuously — if
/// `find` returned `None` on both sides for every haystack, or if the mirror
/// were applied to itself, every assertion would pass. So pin that the corpus
/// actually produces matches, and that a *deliberately wrong* pairing is
/// rejected.
#[test]
fn the_mirror_is_not_vacuous() {
    let matched = HAYSTACKS
        .iter()
        .filter(|h| RtlAb.is_match(h) || RtlDigits.is_match(h) || RtlTwoCaps.is_match(h))
        .count();
    assert!(matched >= 6, "only {matched} haystacks matched anything");

    // `ab` reversed is `ba`, not `ab`. Pairing it against itself must be caught
    // on at least one haystack, otherwise the comparison is not looking at
    // anything direction-dependent.
    let wrong = HAYSTACKS
        .iter()
        .filter(|h| {
            let reversed: String = h.chars().rev().collect();
            observe(&RtlAb, h) != mirror(&observe(&RtlAb, &reversed), h.len(), &[0])
        })
        .count();
    assert!(
        wrong > 0,
        "pairing `ab` against itself was never caught; the mirror is not testing direction"
    );
}

/// Matching direction changes *which* match is found, not the set of positions
/// where a match exists.
///
/// This is a weaker property than the mirror, but it is independent of the
/// hand-written reversals above: it needs no `P^R` at all, so a mistake in a
/// pairing cannot make it pass. `is_match` must not depend on direction.
#[test]
fn direction_does_not_change_whether_a_match_exists() {
    for h in HAYSTACKS {
        assert_eq!(
            RtlDigits.is_match(h),
            RevDigits.is_match(h),
            "`\\d+` is its own reverse, so RTL and LTR must agree on {h:?}"
        );
        let reversed: String = h.chars().rev().collect();
        assert_eq!(
            RtlAb.is_match(h),
            RevAb.is_match(&reversed),
            "existence of a match must survive the mirror on {h:?}"
        );
    }
}
