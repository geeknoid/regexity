//! The `std::io` layers: a reader in, a writer out, and nothing new in between.
//!
//! The layer adds no matching logic, so what is worth testing is only that it
//! does not corrupt the stream it carries. The oracle is the same one the rest of
//! the incremental path uses — the contiguous operation over the whole input —
//! and the interesting inputs are the ones where the reads do not line up with
//! anything: short reads, reads that stop mid-character, and an input far larger
//! than any buffer involved.

#![allow(
    clippy::missing_panics_doc,
    clippy::missing_docs_in_private_items,
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    clippy::manual_is_multiple_of,
    missing_docs,
    reason = "test code: a panic is a failure, the fixtures are far below 4 GiB, \
              and the assertions are the documentation"
)]

use std::io::{self, Cursor, ErrorKind, Read, Write};

use regexity::io::{IoSink, replace_all, split};
use regexity::{Pushable, Regex, regex};

regex!(Card, r"\d{4}-\d{4}-\d{4}-\d{4}", bytes, push);
regex!(Field, r",", bytes, push);
regex!(Accented, r"é{1,2}", push);

/// A reader that yields at most `n` bytes per call, so the layer's block loop
/// meets boundaries that fall wherever they like.
struct Dribble<R> {
    inner: R,
    n: usize,
}

impl<R: Read> Read for Dribble<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let take = buf.len().min(self.n);
        self.inner.read(&mut buf[..take])
    }
}

/// A reader that reports `Interrupted` before every real read, which the layer
/// is supposed to retry rather than surface.
struct Flaky<R> {
    inner: R,
    interrupt: bool,
}

impl<R: Read> Read for Flaky<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.interrupt = !self.interrupt;
        if self.interrupt {
            return Err(io::Error::new(ErrorKind::Interrupted, "try again"));
        }
        self.inner.read(buf)
    }
}

/// A writer that fails after `ok` bytes.
#[derive(Debug)]
struct Failing {
    ok: usize,
}

impl Write for Failing {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.ok == 0 {
            return Err(io::Error::new(ErrorKind::BrokenPipe, "no"));
        }
        let n = buf.len().min(self.ok);
        self.ok -= n;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A few megabytes with matches scattered through it, plus long stretches of
/// nothing so the window slides many times between them.
fn big_input() -> Vec<u8> {
    let mut out = Vec::new();
    let filler = b"the quick brown fox jumps over the lazy dog 1234 5678 ";
    let mut n = 0u32;
    while out.len() < 4 * 1024 * 1024 {
        out.extend_from_slice(filler);
        n = n.wrapping_add(1);
        if n % 37 == 0 {
            out.extend_from_slice(format!("{:04}-1111-2222-3333", n % 10000).as_bytes());
        }
    }
    out
}

#[test]
fn a_multi_megabyte_filter_matches_a_contiguous_replace_all() {
    let input = big_input();
    let want = Card
        .replace_all(input.as_slice(), &b"[redacted]"[..])
        .into_owned();

    let mut out = Vec::new();
    let mut p = Card::pusher();
    let n = replace_all(&mut p, Cursor::new(&input), &mut out, &b"[redacted]"[..])
        .expect("test fixture must compile or produce the expected match");

    assert_eq!(out, want, "the filtered stream differs from replace_all");
    assert_eq!(n as usize, want.len(), "the reported byte count is wrong");
    assert!(
        want.len() != input.len(),
        "the fixture replaced nothing, so this proves nothing"
    );
}

/// The block loop must not depend on how much a read returns. One byte at a time
/// is the worst case and exercises every boundary in the input.
#[test]
fn short_reads_do_not_change_the_output() {
    let input = b"a 1111-2222-3333-4444 b 5555-6666-7777-8888".to_vec();
    let want = Card.replace_all(input.as_slice(), &b"#"[..]).into_owned();

    for n in [1usize, 2, 3, 7, 16, 64, 4096] {
        let mut out = Vec::new();
        let mut p = Card::pusher();
        let src = Dribble {
            inner: Cursor::new(&input),
            n,
        };
        replace_all(&mut p, src, &mut out, &b"#"[..])
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(out, want, "reads of {n} bytes changed the output");
    }
}

/// A `str` matcher over a reader gets bytes, and a read can stop half-way
/// through a character. The layer holds the fragment back rather than handing
/// the matcher something that is not a `str`.
#[test]
fn reads_that_split_a_character_are_rejoined() {
    let input = "xéyééz aéé".repeat(200);
    let want = Accented.replace_all(input.as_str(), "E").into_owned();

    for n in [1usize, 2, 3, 5, 33] {
        let mut out = Vec::new();
        let mut p = Accented::pusher();
        let src = Dribble {
            inner: Cursor::new(input.as_bytes()),
            n,
        };
        replace_all(&mut p, src, &mut out, "E")
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(
            String::from_utf8(out)
                .expect("test fixture must compile or produce the expected match"),
            want,
            "reads of {n} bytes split a character"
        );
    }
}

#[test]
fn interrupted_reads_are_retried() {
    let input = b"1111-2222-3333-4444 tail".to_vec();
    let want = Card.replace_all(input.as_slice(), &b"#"[..]).into_owned();

    let mut out = Vec::new();
    let mut p = Card::pusher();
    let src = Flaky {
        inner: Dribble {
            inner: Cursor::new(&input),
            n: 3,
        },
        interrupt: false,
    };
    replace_all(&mut p, src, &mut out, &b"#"[..])
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(out, want);
}

/// Input that is not valid UTF-8 cannot be fed to a `str` matcher, and the layer
/// says so rather than panicking inside the window.
#[test]
fn malformed_input_for_a_str_matcher_is_an_io_error() {
    let mut out = Vec::new();
    let mut p = Accented::pusher();
    let err = replace_all(&mut p, Cursor::new(b"ok \xff\xfe bad"), &mut out, "E").unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InvalidData);
}

/// Truncation is a different failure from corruption: the bytes were fine, the
/// input just stopped. It is still not a `str`, so it is still an error.
#[test]
fn input_ending_mid_character_is_an_io_error() {
    let mut out = Vec::new();
    let mut p = Accented::pusher();
    // The first two bytes of a three-byte character.
    let err = replace_all(&mut p, Cursor::new(b"ok \xe2\x82"), &mut out, "E").unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InvalidData);
}

/// A write error is held, not lost, and not reported once per chunk.
#[test]
fn a_failing_writer_surfaces_its_first_error() {
    let input = big_input();
    let mut p = Card::pusher();
    let err =
        replace_all(&mut p, Cursor::new(&input), Failing { ok: 4096 }, &b"#"[..]).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::BrokenPipe);
}

/// Splitting to one writer concatenates the fields, dropping the delimiters,
/// which is what the docs promise and what a caller stripping separators wants.
#[test]
fn splitting_to_a_writer_strips_the_delimiters() {
    let input = b"alpha,beta,,gamma,".to_vec();
    let want: Vec<u8> = Field.split(input.as_slice()).flatten().copied().collect();

    let mut out = Vec::new();
    let mut p = Field::pusher();
    split(&mut p, Cursor::new(&input), &mut out)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(out, want);
}

/// The sink is usable on its own, without a matcher, and reports what it wrote.
#[test]
fn the_sink_reports_bytes_and_errors() {
    use regexity::Sink;

    let mut good: IoSink<Vec<u8>> = IoSink::new(Vec::new());
    Sink::<[u8]>::write(&mut good, b"abc");
    Sink::<[u8]>::write(&mut good, b"de");
    assert_eq!(good.written(), 5);
    assert!(!good.is_broken());
    assert_eq!(
        good.finish()
            .expect("test fixture must compile or produce the expected match"),
        b"abcde"
    );

    let mut bad = IoSink::new(Failing { ok: 2 });
    Sink::<[u8]>::write(&mut bad, b"abcd");
    assert!(bad.is_broken(), "a short-then-failing writer should latch");
    assert_eq!(bad.finish().unwrap_err().kind(), ErrorKind::BrokenPipe);
}
