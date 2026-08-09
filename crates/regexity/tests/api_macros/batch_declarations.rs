#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::default_constructed_unit_structs,
    dead_code,
    reason = "test/bench/example code: constructing a generated unit matcher \
              through `Default` is the assertion that the derive reached it"
)]
//! `regexes!`: several matchers declared together, behaving as several matchers.
//!
//! Batching exists so the compiler can emit one copy of an artifact two members
//! would otherwise each carry. That is a code-size decision, and the whole
//! danger of it is that it stops being only a code-size decision -- that a
//! matcher which shares a table starts to answer differently, or to depend on
//! the sibling it borrowed from, or to lose part of its API on the way into the
//! module the sharing needs.
//!
//! So nothing here asserts that anything was shared; that is
//! `regexity_macros_impl`'s business, where the generated tokens are visible.
//! What is asserted here is the other half: that after all of it, each matcher
//! is exactly the matcher its own declaration asked for.

use regexity::{Push, Pushable, Regex, bytes, regex, regexes};

regexes! {
    /// Two members compiled from the same expression: the case sharing applies to.
    pub Twin, r"(?:a|aa){16,32}b";
    Sibling, r"(?:a|aa){16,32}b";
    /// A third member with nothing in common with them.
    Digits, r"\d{4}";
}

regex!(Solo, r"(?:a|aa){16,32}b");

/// A member that shares an artifact still answers for its own pattern.
///
/// The subject of the test is the *equality*: `Solo` is the same expression
/// compiled alone, so any divergence is attributable to batching and to
/// nothing else.
#[test]
fn a_shared_member_matches_exactly_what_the_same_pattern_matches_alone() {
    let haystacks = [
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab",
        "aaaaaaaaaaaaaaaab",
        "xxaaaaaaaaaaaaaaaabyy",
        "ab",
        "aaaaaaaaaaaaaaaa",
        "",
        "b",
    ];

    for haystack in haystacks {
        assert_eq!(
            Twin.is_match(haystack),
            Solo.is_match(haystack),
            "is_match for {haystack:?}"
        );
        assert_eq!(
            Twin.find(haystack).map(|m| m.range()),
            Solo.find(haystack).map(|m| m.range()),
            "find for {haystack:?}"
        );
        assert_eq!(
            Twin.count(haystack),
            Solo.count(haystack),
            "count for {haystack:?}"
        );
        // And the two batch members agree with each other, which is the thing
        // a mis-wired shared table would break first.
        assert_eq!(
            Sibling.find(haystack).map(|m| m.range()),
            Twin.find(haystack).map(|m| m.range()),
            "the two members agree, for {haystack:?}"
        );
    }
}

/// Members are independent: one is usable without the other ever being named.
///
/// Sharing puts members inside a module together, which is precisely the shape
/// in which an accidental dependency would hide. A function that mentions one
/// member and no other is the smallest statement that there is none.
#[test]
fn each_member_is_usable_on_its_own() {
    fn only_digits(text: &str) -> usize {
        Digits.count(text)
    }
    fn only_sibling(text: &str) -> bool {
        Sibling.is_match(text)
    }

    assert_eq!(only_digits("1234 and 5678"), 2);
    assert_eq!(only_digits("no numbers here"), 0);
    assert!(only_sibling("aaaaaaaaaaaaaaaab"));
    assert!(!only_sibling("nope"));
}

/// The full matcher API survives on a member that shares an artifact.
///
/// A relocated member re-exported from a batch module is a different item path
/// than a member emitted in place. If anything about it were narrowed on the
/// way -- an inherent method left behind, a trait impl not following the type
/// out -- this stops compiling.
#[test]
fn a_shared_member_keeps_the_whole_matcher_api() {
    let haystack = "zz aaaaaaaaaaaaaaaab zz aaaaaaaaaaaaaaaaaab";

    assert!(Twin.is_match(haystack));
    let first = Twin.find(haystack).expect("a match");
    assert_eq!(&haystack[first.range()], first.as_str());
    assert_eq!(Twin.find_iter(haystack).count(), Twin.count(haystack));
    assert!(Twin.find_at(haystack, first.end()).is_some());
    assert_eq!(Twin.replace_all(haystack, "#").matches('#').count(), 2);
    assert!(Twin.split(haystack).count() >= 2);
    assert_eq!(
        Twin.captures(haystack).map(|c| c
            .get(0)
            .expect("test fixture must compile or produce the expected match")
            .start()),
        Some(first.start())
    );
}

/// Every per-member option means in a batch what it means on its own.
///
/// This is the difference between `regexes!` and `regex_set!`: a set applies
/// one profile to every pattern it holds, a batch applies each declaration's
/// own. A byte matcher, a folded matcher and a dialect-switched matcher in one
/// batch is the strongest form of that.
#[test]
fn members_keep_their_own_flags_dialects_and_modes() {
    regexes! {
        Folded, r"hello", case_insensitive;
        Exact, r"hello";
        Raw, r"(?-u)[\x80-\xff]+", bytes;
        Doubled, r"(\w)\1", dialect = Pcre;
    }

    assert!(Folded.is_match("Oh HELLO there"));
    assert!(!Exact.is_match("Oh HELLO there"));
    assert!(Exact.is_match("say hello"));

    assert!(bytes::Regex::is_match(&Raw, [0x41, 0xff, 0xfe].as_slice()));
    assert!(!bytes::Regex::is_match(&Raw, b"plain ascii"));

    assert_eq!(Doubled.find("success").map(|m| m.as_str()), Some("cc"));
}

/// `push` is a per-member choice too, and the streaming surface comes with it.
#[test]
fn a_member_can_opt_into_the_streaming_surface_alone() {
    regexes! {
        Streamed, r"\d{3}-\d{4}", push;
        NotStreamed, r"[a-z]+";
    }

    let mut pusher = <Streamed as Pushable<str>>::Pusher::default();
    let mut matches = 0;
    for chunk in ["555-", "0134 and 555-", "9999"] {
        pusher.push(chunk, |_| matches += 1);
    }
    pusher.finish(|_| matches += 1);
    assert_eq!(matches, 2);
    assert!(NotStreamed.is_match("abc"));
}

/// A batch declared inside a function body works like one at module scope.
///
/// This is not a formality. Sharing nests the members in a module, and a module
/// declared in a function body does *not* see the function's other items
/// through `super::` -- so a naive layout compiles at module scope and fails
/// here, in the position the macro is most often written.
#[test]
fn a_batch_can_be_declared_inside_a_function() {
    regexes! {
        Local, r"(?:a|aa){16,32}b";
        LocalTwin, r"(?:a|aa){16,32}b";
        pub LocalDigits, r"\d{4}";
    }

    assert!(Local.is_match("aaaaaaaaaaaaaaaab"));
    assert!(LocalTwin.is_match("aaaaaaaaaaaaaaaab"));
    assert_eq!(LocalDigits.count("1234-5678"), 2);
}

/// Attributes on a member reach the generated type wherever it ends up.
#[test]
fn member_attributes_are_applied_to_the_generated_type() {
    regexes! {
        #[derive(Clone, Copy, Default)]
        Attributed, r"(?:a|aa){16,32}b";
        #[derive(Clone, Copy, Default)]
        AttributedTwin, r"(?:a|aa){16,32}b";
    }

    let matcher = Attributed;
    let copied = matcher;
    assert_eq!(
        copied.is_match("aaaaaaaaaaaaaaaab"),
        matcher.is_match("aaaaaaaaaaaaaaaab")
    );
    let defaulted: Attributed = Attributed::default();
    assert!(!defaulted.is_match("nope"));
    assert!(AttributedTwin.is_match("aaaaaaaaaaaaaaaab"));
}

/// A batch of one is a matcher, no more and no less.
#[test]
fn a_batch_of_one_is_an_ordinary_matcher() {
    regexes! {
        Alone, r"[A-Za-z_][A-Za-z0-9_]*";
    }

    assert_eq!(
        Alone.find("  some_name  ").map(|m| m.as_str()),
        Some("some_name")
    );
}

/// A trailing `;` is optional, both spellings meaning the same batch.
#[test]
fn the_final_separator_is_optional() {
    regexes! {
        WithTrailing, r"a+";
        AlsoWithTrailing, r"b+";
    }
    regexes! {
        WithoutTrailing, r"a+";
        AlsoWithoutTrailing, r"b+"
    }
    // A member may also carry the trailing comma `regex!` tolerates, which is
    // where a separator that only knew how to stop at the end of the input
    // would swallow the `;` that follows it.
    regexes! {
        CommaThenSemicolon, r"a+",;
        CommaThenEnd, r"b+", case_insensitive,
    }

    assert_eq!(WithTrailing.count("aa bb aa"), 2);
    assert_eq!(WithoutTrailing.count("aa bb aa"), 2);
    assert_eq!(AlsoWithTrailing.count("aa bb"), 1);
    assert_eq!(AlsoWithoutTrailing.count("aa bb"), 1);
    assert_eq!(CommaThenSemicolon.count("aa bb aa"), 2);
    assert_eq!(CommaThenEnd.count("BB aa bb"), 2);
}

regexes! {
    /// Two members whose class membership table is the same 256 bytes, so the
    /// batch emits it once and both of them import it.
    pub TableLeft, r"[0-9]{4,}bar";
    pub TableRight, r"[0-9]{4,}qux";
}

regex!(TableSolo, r"[0-9]{4,}bar");

/// A matcher that borrows a relocated table answers what it answered alone.
///
/// The table-level pass is finer than the automaton-level one: it moves an
/// individual `static` out of a member's module into a sibling. The compiler
/// having accepted the result proves the paths resolve; what this adds is that
/// the table still means what it meant, on the cases most likely to expose a
/// table that ended up subtly wrong -- inside the class, just outside it, and
/// at both edges of the length bound.
#[test]
fn a_matcher_borrowing_a_relocated_table_answers_for_its_own_pattern() {
    let haystacks = [
        "1234bar",
        "123bar",
        "12345bar",
        "1234qux",
        "abcdbar",
        "1234barqux",
        "",
        "1234",
    ];
    for haystack in haystacks {
        assert_eq!(
            TableLeft.is_match(haystack),
            TableSolo.is_match(haystack),
            "`TableLeft` and the same pattern alone disagree on {haystack:?}"
        );
    }

    // The two differ only in their literal suffix, and neither has acquired the
    // other's along with the table they share.
    assert!(TableLeft.is_match("1234bar") && !TableLeft.is_match("1234qux"));
    assert!(TableRight.is_match("1234qux") && !TableRight.is_match("1234bar"));
    // The bound the shared table serves is still each member's own.
    assert!(!TableLeft.is_match("123bar") && !TableRight.is_match("123qux"));
    assert_eq!(TableLeft.count("1234bar 5678bar 9bar"), 2);
    assert_eq!(TableRight.count("1234qux 5678qux 9qux"), 2);
}

/// Borrowing a table costs a member none of its API.
///
/// The relocation puts the member inside a batch module and re-exports it, so
/// this is where a lost trait impl or an unreachable associated item would
/// show. Every operation is called on both members, because the two of them
/// import the same item and a mistake could easily reach only one.
#[test]
fn a_borrowing_member_keeps_the_whole_matcher_api() {
    /// Every operation, on whichever member is passed.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
    )]
    fn exercise(matcher: impl Regex<str>, haystack: &str) {
        assert!(matcher.is_match(haystack));
        assert_eq!(
            matcher
                .find(haystack)
                .expect("test fixture must compile or produce the expected match")
                .start(),
            2
        );
        assert_eq!(matcher.count(haystack), 1);
        assert!(matcher.captures(haystack).is_some());
        assert_eq!(matcher.replace_all(haystack, "#"), "x # y");
        assert_eq!(matcher.find_iter(haystack).count(), 1);
        assert_eq!(matcher.captures_iter(haystack).count(), 1);
        assert_eq!(matcher.split(haystack).count(), 2);
    }

    exercise(TableLeft, "x 1234bar y");
    exercise(TableRight, "x 1234qux y");
}

/// The members remain unrelated at run time, however much they share.
///
/// A shared table is immutable data, so using one matcher can leave no trace
/// another could observe. Interleaving the two in both orders is the cheapest
/// statement of that: if a borrowed item had turned into shared state, the
/// second matcher's answers would depend on whether the first had run.
#[test]
fn borrowing_the_same_table_leaves_the_members_independent() {
    let expected_left = TableLeft.count("1234bar 5678bar");
    let expected_right = TableRight.count("1234qux 5678qux");

    for _ in 0..3 {
        assert_eq!(TableRight.count("1234qux 5678qux"), expected_right);
        assert_eq!(TableLeft.count("1234bar 5678bar"), expected_left);
    }
    assert_eq!(expected_left, 2);
    assert_eq!(expected_right, 2);
}
