//! `finish` is terminal, and saying so out loud is the whole point.
//!
//! The matches a push matcher reports are settled: once `finish` has decided the
//! `$`-anchored ones, they have been handed to the caller and cannot be
//! retracted. Accepting more input afterwards would therefore be silently wrong
//! rather than merely surprising — the second half of `"ab"` pushed after a
//! `finish` that already reported `ab$` would produce a second match at a
//! position the first one claimed was the end.
//!
//! So the matcher latches, and these tests pin both halves of that contract: the
//! push paths panic after each of the three finishers, and `reset` is a real way
//! back rather than a documented one.

#![allow(
    clippy::missing_panics_doc,
    clippy::missing_docs_in_private_items,
    clippy::cast_possible_truncation,
    missing_docs,
    reason = "test code: a panic is the assertion here, and the fixtures are tiny"
)]

use regexity::{Fields, Push, Pushable, Replacer, Window, regex};

regex!(EndAnchored, r"ab$", push);
regex!(Comma, r",", push);

type P = <EndAnchored as Pushable<str>>::Pusher;
type C = <Comma as Pushable<str>>::Pusher;

/// The defect exactly as reported: input accepted after the stream ended.
#[test]
#[should_panic(expected = "push after finish")]
fn push_after_finish_panics() {
    let mut p = P::default();
    p.push("ab", |_| {});
    p.finish(|_| {});
    p.push("ab", |_| {});
}

#[test]
#[should_panic(expected = "push after finish")]
fn push_after_finish_replace_panics() {
    let mut p = C::default();
    let mut out = String::new();
    p.finish_replace(&mut ";", &mut out);
    p.push("a,b", |_| {});
}

#[test]
#[should_panic(expected = "push after finish")]
fn push_after_finish_split_panics() {
    let mut p = C::default();
    let mut out = String::new();
    p.finish_split(&mut out);
    p.push("a,b", |_| {});
}

/// The replace path reaches the latch through `blocks`, not `push`.
#[test]
#[should_panic(expected = "push after finish")]
fn push_replace_after_finish_panics() {
    let mut p = C::default();
    let mut out = String::new();
    p.finish(|_| {});
    p.push_replace("a,b", &mut ";", &mut out);
}

#[test]
#[should_panic(expected = "push after finish")]
fn push_split_after_finish_panics() {
    let mut p = C::default();
    let mut out = String::new();
    p.finish(|_| {});
    p.push_split("a,b", &mut out);
}

/// Nothing above should have made the ordinary path harder to use: pushing
/// twice before finishing is exactly what the API is for.
#[test]
fn repeated_pushes_before_finish_are_fine() {
    let mut p = P::default();
    let mut got = Vec::new();
    p.push("xa", |m| got.push((m.start(), m.end())));
    p.push("b", |m| got.push((m.start(), m.end())));
    p.finish(|m| got.push((m.start(), m.end())));
    assert_eq!(got, vec![(1, 3)], "`ab$` should match the tail of `xab`");
}

/// `reset` is the documented way out, so it has to actually be one — and it has
/// to clear the match state too, not merely the latch.
#[test]
fn reset_allows_reuse_after_finish() {
    let mut p = P::default();
    let mut first = Vec::new();
    p.push("xab", |m| first.push((m.start(), m.end())));
    p.finish(|m| first.push((m.start(), m.end())));
    assert_eq!(first, vec![(1, 3)]);

    p.reset();
    assert_eq!(p.position(), 0, "reset should rewind the stream position");

    let mut second = Vec::new();
    p.push("zzab", |m| second.push((m.start(), m.end())));
    p.finish(|m| second.push((m.start(), m.end())));
    assert_eq!(
        second,
        vec![(2, 4)],
        "offsets after reset should be relative to the new input, not carried over"
    );
}

/// A reset between two finishers, which is the shape a document-per-input loop
/// takes.
#[test]
fn reset_allows_reuse_after_finish_replace() {
    let mut p = C::default();
    let mut out = String::new();
    p.push_replace("a,b", &mut ";", &mut out);
    p.finish_replace(&mut ";", &mut out);
    assert_eq!(out, "a;b");

    p.reset();
    out.clear();
    p.push_replace("c,d", &mut ";", &mut out);
    p.finish_replace(&mut ";", &mut out);
    assert_eq!(out, "c;d");
}

/// The latch is per-value, so one finished matcher must not affect another.
#[test]
fn finishing_one_matcher_does_not_finish_another() {
    let mut done = P::default();
    done.finish(|_| {});

    let mut fresh = P::default();
    let mut got = Vec::new();
    fresh.push("ab", |m| got.push((m.start(), m.end())));
    fresh.finish(|m| got.push((m.start(), m.end())));
    assert_eq!(got, vec![(0, 2)]);
}

/// Two finishes in a row is not a push, and the second is a no-op rather than a
/// panic — nothing has been accepted that could be misattributed.
#[test]
fn finish_is_idempotent() {
    let mut p = P::default();
    p.push("ab", |_| {});

    let mut got = Vec::new();
    p.finish(|m| got.push((m.start(), m.end())));
    p.finish(|m| got.push((m.start(), m.end())));
    assert_eq!(
        got,
        vec![(0, 2)],
        "the second finish should report nothing new"
    );
}

#[test]
fn finish_split_is_idempotent() {
    let mut p = C::default();
    let mut fields = Fields::<str>::new();
    p.push_split("a,b,", &mut fields);
    p.finish_split(&mut fields);
    p.finish_split(&mut fields);
    assert_eq!(
        fields.into_vec(),
        vec!["a", "b", ""],
        "the second finish_split must not emit an extra empty field"
    );
}

#[test]
fn finish_replace_is_idempotent() {
    let mut p = C::default();
    let mut out = String::new();
    p.push_replace("a,b", &mut ";", &mut out);
    p.finish_replace(&mut ";", &mut out);
    p.finish_replace(&mut ";", &mut out);
    assert_eq!(
        out, "a;b",
        "the second finish_replace must not emit additional output"
    );
}

#[test]
fn minimum_valid_window_makes_progress_on_four_byte_utf8() {
    // MAX_MATCH (1) + max(LOOKBEHIND (0), 1) + 3 + 3 + 4 = 12 for `str`.
    let mut w = Window::<Comma, str, 12, 1, 0>::new(Comma);
    let mut got = Vec::new();
    w.push("🦀🦀,🦀🦀,🦀🦀", |m| {
        got.push((m.start(), m.end()));
    });
    w.finish(|m| got.push((m.start(), m.end())));
    assert_eq!(got, vec![(8, 9), (17, 18)]);
}

/// `Replacer` is implemented for `&str`; naming it keeps the import honest.
const _: fn() = || {
    fn assert_replacer<R: Replacer<str>>() {}
    assert_replacer::<&str>();
};
