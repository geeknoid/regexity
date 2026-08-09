use crate::{Haystack, Sink};
use std::io::{self, Write};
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

/// One impl for both haystack kinds: bytes are what a writer takes, and a
/// haystack is bytes.
impl<H: Haystack + ?Sized, W: Write> Sink<H> for IoSink<W> {
    fn write(&mut self, chunk: &H) {
        self.put(chunk.as_bytes());
    }
}
