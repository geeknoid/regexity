//! Published API paths that the coverage run of [T22] showed no test reaches.
//!
//! Every region here was reported as zero-coverage by
//! `docs/coverage.sh`. Some had a doc example and were therefore not really
//! untested -- but a doc example asserts one call in one shape, and llvm-cov
//! does not reliably attribute it back to the library, so the honest reading of
//! a zero region is "no integration test reaches this". These now have one.
//!
//! The interesting result of the exercise was not the accessors: it was that
//! **the dynamic `Replacer` path had no test at all**. Every `replace` in the
//! estate passed a string, which `Replacer::as_template` diverts into
//! `Template::compile` -- so all six `replace_append` impls, and the non-template
//! arms of `Regex::replace_all` and `Window::push_replace`, were dead as far as
//! testing was concerned.
//!
//! [T22]: ../docs/TODO.md

use std::io::{self, ErrorKind, Read};

use regexity::{Captures, Push, Pushable, Regex, Replacer, Sink, from_fn, regex};

regex!(Word, r"[a-z]{1,16}");
regex!(WordPush, r"[a-z]{1,16}", push);
regex!(Digits, r"[0-9]{1,9}", push);
regex!(Bytes, r"[a-z]{1,16}", bytes);
regex!(RtlWord, r"[a-z]{1,16}", right_to_left, dialect = DotNet);

/// `Replacer` is generic over the sink, so it is not object-safe; these two
/// traits erase the sink to one concrete type so the six impls can be driven
/// from one loop instead of six near-identical blocks.
trait ReplaceStr {
    fn append(&mut self, caps: &Captures<'_, str>, out: &mut String);
}

impl<R: Replacer<str>> ReplaceStr for R {
    fn append(&mut self, caps: &Captures<'_, str>, out: &mut String) {
        self.replace_append(caps, out);
    }
}

trait ReplaceBytes {
    fn append(&mut self, caps: &Captures<'_, [u8]>, out: &mut Vec<u8>);
}

impl<R: Replacer<[u8]>> ReplaceBytes for R {
    fn append(&mut self, caps: &Captures<'_, [u8]>, out: &mut Vec<u8>) {
        self.replace_append(caps, out);
    }
}

/// A replacer that is not a template, so `as_template` returns `None` and the
/// dynamic path runs.
struct Upper;

impl Replacer<str> for Upper {
    fn replace_append<S: Sink<str> + ?Sized>(&mut self, caps: &Captures<'_, str>, dst: &mut S) {
        dst.write(&caps.overall().as_str().to_uppercase());
    }
}

/// The six blanket `Replacer` impls, each through `replace_all`.
///
/// They are separate impls rather than one generic one, so testing `&str` says
/// nothing about `Vec<u8>`; a copy-paste slip in any of the other five would
/// have gone unnoticed.
#[test]
fn every_replacer_impl_expands_the_same_template() {
    let hay = "one two";
    let want = "[one] [two]";

    assert_eq!(Word.replace_all(hay, "[$0]"), want);
    assert_eq!(Word.replace_all(hay, "[$0]".to_owned()), want);
    assert_eq!(Word.replace_all(hay, &"[$0]".to_owned()), want);

    // Reached only this way. Every in-crate caller asks `as_template` first,
    // and all six of these answer `Some`, so their `replace_append` bodies are
    // unreachable from `replace_all` -- but they are public trait methods a
    // caller can invoke directly, and each is a separate hand-written impl.
    let caps = Word.captures("one").expect("the pattern matches");
    for replacement in [
        &mut "<$0>" as &mut dyn ReplaceStr,
        &mut "<$0>".to_owned(),
        &mut &"<$0>".to_owned(),
    ] {
        let mut out = String::new();
        replacement.append(&caps, &mut out);
        assert_eq!(out, "<one>");
    }

    let caps = Bytes
        .captures(b"one".as_slice())
        .expect("the pattern matches");
    for replacement in [
        &mut b"<$0>".as_slice() as &mut dyn ReplaceBytes,
        &mut b"<$0>".to_vec(),
        &mut &b"<$0>".to_vec(),
    ] {
        let mut out: Vec<u8> = Vec::new();
        replacement.append(&caps, &mut out);
        assert_eq!(out, b"<one>");
    }

    let hay = b"one two".as_slice();
    let want = b"[one] [two]".as_slice();
    assert_eq!(Bytes.replace_all(hay, b"[$0]".as_slice()), want);
    assert_eq!(Bytes.replace_all(hay, b"[$0]".to_vec()), want);
    assert_eq!(Bytes.replace_all(hay, &b"[$0]".to_vec()), want);
}

/// The non-template arm of `replace_all`, which a string replacement can never
/// reach because `as_template` diverts it.
#[test]
fn a_replacer_without_a_template_takes_the_dynamic_path() {
    assert_eq!(Word.replace_all("one two", Upper), "ONE TWO");
    assert_eq!(Word.replace("one two", Upper), "ONE two");
    assert_eq!(Word.replacen("one two three", 2, Upper), "ONE TWO three");

    // Right-to-left matching keeps a second, separate copy of the
    // template/replacer branch, because it has to collect every match before
    // it can drop the ones past the limit.
    assert_eq!(RtlWord.replace_all("one two", Upper), "ONE TWO");
    assert_eq!(RtlWord.replacen("one two three", 2, Upper), "one TWO THREE");
    assert_eq!(
        RtlWord.replacen("one two three", 2, "[$0]"),
        "one [two] [three]",
        "the right-to-left template arm must agree with its dynamic twin"
    );

    // A closure replacer, which is the shape a caller reaches for when the
    // replacement depends on the match.
    let lengths = Word.replace_all("one three", |caps: &Captures<'_, str>| {
        caps.overall().as_str().len().to_string()
    });
    assert_eq!(lengths, "3 5");
}

/// The same dynamic arm inside the streaming pusher, which has its own copy of
/// the template/replacer branch.
#[test]
fn the_pusher_also_has_a_dynamic_replacer_path() {
    // Long enough that matches complete and flush *during* the push, rather
    // than all at `finish`: the two calls have separate template/replacer
    // branches and only a mid-stream match exercises the first one.
    let hay = "one two three four five six seven eight nine ten eleven twelve";
    let mut out = String::new();
    let mut p = WordPush::pusher();
    p.push_replace(hay, &mut Upper, &mut out);
    p.finish_replace(&mut Upper, &mut out);
    assert_eq!(out, hay.to_uppercase());

    let mut templated = String::new();
    let mut p = WordPush::pusher();
    p.push_replace(hay, &mut "[$0]", &mut templated);
    p.finish_replace(&mut "[$0]", &mut templated);
    assert_eq!(
        templated,
        hay.split(' ')
            .map(|w| format!("[{w}]"))
            .collect::<Vec<_>>()
            .join(" "),
        "the template arm must still agree with the dynamic one"
    );
}

/// Every `PushMatch` accessor. A pushed match cannot outlive the window, so
/// these are the only way to read one, and none of them was exercised.
#[test]
fn a_push_match_reports_its_span_every_way_it_offers() {
    let mut seen = Vec::new();
    let mut p = Digits::pusher();
    let mut collect = |m: regexity::PushMatch<'_, str>| {
        seen.push((
            m.range(),
            m.as_str().to_owned(),
            m.as_bytes().to_vec(),
            m.as_haystack().to_owned(),
            m.len(),
            m.is_empty(),
        ));
    };
    p.push("ab12cd345", &mut collect);
    p.finish(&mut collect);

    assert_eq!(seen.len(), 2, "two runs of digits: {seen:?}");

    let (range, text, bytes, haystack, len, empty) = seen[0].clone();
    assert_eq!(range, 2..4, "offsets are absolute over the whole stream");
    assert_eq!(text, "12");
    assert_eq!(bytes, b"12");
    assert_eq!(haystack, "12", "`as_haystack` is the same span as `as_str`");
    assert_eq!(len, 2);
    assert_eq!(len as u64, range.end - range.start);
    assert!(!empty);

    let (range, text, ..) = seen[1].clone();
    assert_eq!((range, text.as_str()), (6..9, "345"));
}

/// `Sink` for `&mut S`, which exists so one buffer can receive several pushes,
/// and the `Fields` accessors.
#[test]
fn a_borrowed_sink_forwards_to_the_one_it_borrows() {
    let mut fields = regexity::Fields::<str>::new();
    // The `&mut` impl is what makes this compile: the pusher takes the sink by
    // `&mut`, so passing `&mut &mut Fields` goes through the forwarding impl.
    let mut borrowed = &mut fields;
    let mut p = Digits::pusher();
    p.push_split("a1b22c", &mut borrowed);
    p.finish_split(&mut borrowed);
    assert_eq!(fields.as_slice(), ["a", "b", "c"]);
    assert_eq!(fields.into_vec(), ["a", "b", "c"]);
}

/// `from_fn`, and the `Sink` impl it wraps.
#[test]
fn a_function_sink_receives_every_chunk() {
    let mut written = String::new();
    let mut out = from_fn(|chunk: &str| written.push_str(chunk));
    let mut p = WordPush::pusher();
    p.push_replace("a1b", &mut "#", &mut out);
    p.finish_replace(&mut "#", &mut out);
    // `out` is not used again, so the borrow of `written` ends here.
    assert_eq!(written, "#1#");
}

/// `IntoIterator for &Captures`, which is a different entry point from
/// `Captures::iter` even though it delegates to it.
#[test]
fn captures_can_be_iterated_by_reference() {
    let caps = Word.captures("one").expect("the pattern matches");
    let by_trait: Vec<_> = (&caps).into_iter().collect();
    assert_eq!(by_trait.len(), caps.iter().count());
    assert_eq!(
        by_trait[0].map(|m| m.as_str()),
        Some("one"),
        "group 0 is the overall match"
    );
}

/// A reader that fails after its first block, so the `Err` arm of the block
/// loop runs. `Interrupted` is retried rather than reported, which is the
/// distinction the arm exists to make and which no test made.
struct Flaky {
    reads: usize,
}

impl Read for Flaky {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.reads += 1;
        match self.reads {
            1 => {
                buf[..4].copy_from_slice(b"abc ");
                Ok(4)
            }
            2 => Err(io::Error::new(ErrorKind::Interrupted, "retry me")),
            _ => Err(io::Error::new(ErrorKind::BrokenPipe, "the pipe is gone")),
        }
    }
}

#[test]
fn a_failing_reader_is_reported_and_an_interrupt_is_retried() {
    let mut src = Flaky { reads: 0 };
    let mut matcher = WordPush::pusher();
    let err = regexity::io::replace_all(&mut matcher, &mut src, Vec::new(), "#")
        .expect_err("a broken pipe must surface");
    assert_eq!(err.kind(), ErrorKind::BrokenPipe);
    assert!(
        src.reads >= 3,
        "the `Interrupted` read must have been retried rather than reported, \
         so the loop reached the third read: {} reads",
        src.reads
    );
}

/// The `no_named_groups` helper the emitter installs for a pattern with no
/// named groups. It is public because generated code names it.
#[test]
fn a_pattern_without_named_groups_resolves_no_name() {
    assert_eq!(regexity::no_named_groups("anything"), None);
    assert_eq!(Word.capture_names().count(), 1, "just the overall group");
}
