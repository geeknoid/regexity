//! Public replace split contracts.

use regexity::{Captures, Regex, Replacer, Sink, regex};

regex!(Word, r"[a-z]{1,16}");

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
