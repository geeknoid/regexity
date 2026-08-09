//! `std::io` adapters: point an incremental matcher at a reader and a writer.
//!
//! The core deliberately does no io, which is what makes it usable from an async
//! runtime or an interrupt handler. But most callers reaching for incremental
//! matching have a file or a socket, and without an adapter every one of them
//! hand-writes the same loop — allocate a buffer, read, handle short reads and
//! [`ErrorKind::Interrupted`], push, call finish. This is that loop, once.
//!
//! Nothing here adds matching logic: it is a reader on one side, [`IoSink`] on
//! the other, and the same [`Push`] methods in between. `no_std` callers get the
//! identical capability by driving those methods themselves, which is why this
//! is a convenience rather than the ergonomic path.
//!
//! # Two decisions
//!
//! **Errors are [`io::Error`], not a crate error wrapping it.** The core cannot
//! fail, so every failure here came from the reader or the writer and already
//! has a type. Writing goes through [`IoSink`], which holds the first error and
//! surrenders it at the end rather than making [`Sink::write`] fallible for the
//! benefit of one implementation.
//!
//! **The block size is an io decision, not a pattern one.** It is how much to
//! ask the operating system for, and the pattern already decides the only
//! pattern-shaped quantity — the window it retains, which is unrelated and
//! usually far smaller. So it defaults to [`DEFAULT_BLOCK_SIZE`] rather than
//! being derived from `WINDOW`, and callers who know better pass their own.
//!
//! [`ErrorKind::Interrupted`]: std::io::ErrorKind::Interrupted

use std::io::{self, ErrorKind, Read, Write};
use std::vec::Vec;

use crate::{Haystack, Push, Replacer, Sink};

/// How much to read at a time when the caller does not say: 64 KiB.
///
/// The size is chosen for the *reads*, not for the matching. Matching cost is
/// very nearly independent of it: the `io/push-replace-{4k,64k,256k}` cases in
/// `benches/features.rs` run the identical replacement over the identical 1 MiB
/// input and differ only in block size, and across that 64x range they span
/// 0.015% (88,012,400 to 88,025,274 instructions). Per-block overhead is
/// therefore not what fixes the default; a smaller block would cost proportionally
/// more `read` calls without buying anything back.
///
/// So 64 KiB is picked to amortise syscalls on an unbuffered reader while
/// staying small enough to keep the two heap buffers off any cache the caller
/// cares about. The adapter starts with a smaller initialized region and grows
/// to this ceiling after full reads, so short streams do not pay to zero 64 KiB
/// they never use.
pub const DEFAULT_BLOCK_SIZE: usize = 64 * 1024;

const INITIAL_BLOCK_SIZE: usize = 8 * 1024;

/// A [`Sink`] that writes to an [`io::Write`], keeping the first error.
///
/// Writing to a sink cannot fail, because making it fallible would put a
/// `Result` on every step of a matching core that has nothing to fail at. So
/// this holds the first error instead, stops writing, and hands it back from
/// [`finish`](Self::finish) — the same shape as [`io::BufWriter`]'s deferred
/// errors, and it means a failure is reported once rather than at every
/// subsequent chunk.
#[derive(Debug)]
pub struct IoSink<W> {
    writer: W,
    error: Option<io::Error>,
    written: u64,
}

impl<W: Write> IoSink<W> {
    /// Wrap a writer.
    pub const fn new(writer: W) -> Self {
        Self {
            writer,
            error: None,
            written: 0,
        }
    }

    /// Bytes successfully written so far.
    pub const fn written(&self) -> u64 {
        self.written
    }

    /// Whether a write has already failed, so a driver can stop reading input it
    /// has nowhere to put.
    pub const fn is_broken(&self) -> bool {
        self.error.is_some()
    }

    /// Flush and give back the writer, or the first error that occurred.
    ///
    /// # Errors
    ///
    /// The first write error, if any, otherwise any error from the final flush.
    pub fn finish(mut self) -> io::Result<W> {
        if let Some(e) = self.error.take() {
            return Err(e);
        }
        self.writer.flush()?;
        Ok(self.writer)
    }

    /// Write bytes unless a previous write already failed.
    fn put(&mut self, bytes: &[u8]) {
        if self.error.is_some() {
            return;
        }
        match self.writer.write_all(bytes) {
            Ok(()) => self.written += bytes.len() as u64,
            Err(e) => self.error = Some(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{self, Cursor, Read};

    use super::{DEFAULT_BLOCK_SIZE, INITIAL_BLOCK_SIZE, blocks};

    struct RecordingReader {
        inner: Cursor<Vec<u8>>,
        requested: Vec<usize>,
    }

    impl Read for RecordingReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.requested.push(buf.len());
            self.inner.read(buf)
        }
    }

    #[test]
    fn read_buffer_grows_to_its_bounded_ceiling() {
        let input = vec![b'a'; DEFAULT_BLOCK_SIZE * 3];
        let mut reader = RecordingReader {
            inner: Cursor::new(input.clone()),
            requested: Vec::new(),
        };
        let mut seen = Vec::new();

        blocks::<[u8], _>(&mut reader, DEFAULT_BLOCK_SIZE, |block| {
            seen.extend_from_slice(block);
            false
        })
        .unwrap();

        assert_eq!(seen, input);
        assert_eq!(
            &reader.requested[..4],
            &[
                INITIAL_BLOCK_SIZE,
                INITIAL_BLOCK_SIZE * 2,
                INITIAL_BLOCK_SIZE * 4,
                DEFAULT_BLOCK_SIZE,
            ]
        );
        assert!(
            reader
                .requested
                .iter()
                .all(|&requested| requested <= DEFAULT_BLOCK_SIZE)
        );
    }
}

/// One impl for both haystack kinds: bytes are what a writer takes, and a
/// haystack is bytes.
impl<H: Haystack + ?Sized, W: Write> Sink<H> for IoSink<W> {
    fn write(&mut self, chunk: &H) {
        self.put(chunk.as_bytes());
    }
}

/// Replace every match read from `src`, writing the result to `dst`.
///
/// The streaming counterpart of
/// [`Regex::replace_all`](crate::Regex::replace_all) over a reader: the output
/// is byte-identical to replacing the whole input at once, however the reads
/// happened to land. Memory is the matcher's window plus one block, whatever the
/// size of the input.
///
/// # Errors
///
/// Any error from `src`, or the first error from `dst`. `ErrorKind::Interrupted`
/// is retried rather than reported. For a `str` matcher, input that is not valid
/// UTF-8 is [`ErrorKind::InvalidData`].
///
/// # Examples
///
/// ```no_run
/// use std::fs::File;
/// use regexity::{io::replace_all, regex, Push, Pushable};
///
/// regex!(Card, r"\d{4}-\d{4}-\d{4}-\d{4}", bytes, push);
///
/// let mut redact = Card::pusher();
/// let n = replace_all(&mut redact, File::open("log")?, std::io::stdout(), &b"[redacted]"[..])?;
/// # Ok::<_, std::io::Error>(())
/// ```
pub fn replace_all<H, P, R, W, T>(
    matcher: &mut P,
    src: R,
    dst: W,
    mut replacement: T,
) -> io::Result<u64>
where
    H: Haystack + ?Sized,
    P: Push<H>,
    R: Read,
    W: Write,
    T: Replacer<H>,
{
    let mut sink = IoSink::new(dst);
    blocks::<H, _>(src, DEFAULT_BLOCK_SIZE, |block| {
        matcher.push_replace(block, &mut replacement, &mut sink);
        sink.is_broken()
    })?;
    matcher.finish_replace(&mut replacement, &mut sink);
    let written = sink.written();
    sink.finish()?;
    Ok(written)
}

/// Split everything read from `src`, writing the fields to `dst`.
///
/// [`IoSink`] is one stream, so the fields arrive concatenated and the matches
/// between them are dropped — which is what splitting a stream to a file means:
/// the delimiters are stripped. To keep the fields apart, drive
/// [`Push::push_split`] with a sink that implements
/// [`end_field`](Sink::end_field), such as [`Fields`](crate::Fields).
///
/// # Errors
///
/// As [`replace_all`].
pub fn split<H, P, R, W>(matcher: &mut P, src: R, dst: W) -> io::Result<u64>
where
    H: Haystack + ?Sized,
    P: Push<H>,
    R: Read,
    W: Write,
{
    let mut sink = IoSink::new(dst);
    blocks::<H, _>(src, DEFAULT_BLOCK_SIZE, |block| {
        matcher.push_split(block, &mut sink);
        sink.is_broken()
    })?;
    matcher.finish_split(&mut sink);
    let written = sink.written();
    sink.finish()?;
    Ok(written)
}

/// Read `src` in blocks of about `block_size`, handing each to `on_block` as an
/// `H`. `on_block` returns `true` to stop early.
///
/// A read can stop part-way through a character, so what is handed over is the
/// longest complete prefix and the remainder is carried into the next block.
/// That is the only reason this is generic over `H` rather than being a plain
/// byte loop: for `[u8]` the carry is always empty.
fn blocks<H, R>(
    mut src: R,
    block_size: usize,
    mut on_block: impl FnMut(&H) -> bool,
) -> io::Result<()>
where
    H: Haystack + ?Sized,
    R: Read,
{
    // Reserve the ceiling once, but initialize only the region each read can
    // use. This keeps short streams from paying to zero the full buffer while
    // guaranteeing that growth to the ceiling never reallocates.
    let mut read_size = block_size.min(INITIAL_BLOCK_SIZE).max(1);
    let mut buf = Vec::with_capacity(block_size.saturating_add(4));
    buf.resize(read_size + 4, 0);
    let mut held = 0usize;
    loop {
        if buf.len() < held + read_size {
            buf.resize(held + read_size, 0);
        }
        let n = match src.read(&mut buf[held..held + read_size]) {
            Ok(0) => {
                if held > 0 {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        "input ended part-way through a character",
                    ));
                }
                return Ok(());
            }
            Ok(n) => n,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        let filled = held + n;
        let Some((block, valid)) = H::valid_prefix(&buf[..filled]) else {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "input is not valid UTF-8",
            ));
        };
        if on_block(block) {
            return Ok(());
        }
        held = filled - valid;
        buf.copy_within(valid..filled, 0);
        if n == read_size && read_size < block_size {
            read_size = read_size.saturating_mul(2).min(block_size);
        }
    }
}
