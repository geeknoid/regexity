//! The sliding-window buffer the generated push matchers delegate to.

use core::fmt::Debug;
use core::fmt::Formatter;

use core::marker::PhantomData;

use crate::Match;
use crate::captures::Captures;
use crate::cursor::{Cursor, Partial, walk};
use crate::haystack::Haystack;
use crate::push::PushMatch;
use crate::regex::Regex;
use crate::replacer::{Replacer, Template};
use crate::sink::{Discard, Sink};
use core::fmt;

/// The push engine: a sliding window over an inline byte array.
///
/// This is the shared implementation the generated companion types delegate to,
/// so the emitted code per pattern is a wrapper and four constants rather than a
/// copy of the algorithm. It is public because generated code names it, and is
/// not otherwise meant to be used directly.
///
/// `WINDOW` must be at least `RETENTION + 3 + 4` for pushes to be guaranteed to
/// make progress; the macro computes it and there is a debug assertion for the
/// case where generated code and this crate disagree.
pub struct Window<
    R,
    H: Haystack + ?Sized,
    const WINDOW: usize,
    const MAX_MATCH: usize,
    const LOOKBEHIND: usize,
> {
    matcher: R,
    /// Retained bytes: everything still needed as context, or for a match that
    /// might extend into a block not yet pushed.
    buf: [u8; WINDOW],
    /// Bytes of `buf` in use.
    len: usize,
    /// Absolute offset of `buf[0]` in the whole input.
    origin: u64,
    /// Where the walk has reached within the retained bytes. Rebased by
    /// [`trim_in`](Self::trim_in) whenever the window slides, which is what lets the
    /// shared core work in local offsets while matches are reported in absolute
    /// ones.
    cursor: Cursor,
    /// How much of the retained input the streaming drivers have already written
    /// out. Local, like the cursor, and rebased by [`trim_in`](Self::trim_in) for the
    /// same reason. Plain search leaves it pinned to the cursor and never looks
    /// at it.
    flushed: usize,
    /// Set by any `finish*` call, cleared only by [`reset`](Self::reset).
    ///
    /// `finish*` scans with `at_end` set and reports its matches as final. Those
    /// decisions cannot be retracted, so accepting more input afterwards would
    /// let a already-emitted match contradict the bytes that followed it —
    /// `ab$` reports `0..2` at finish, and a later `"x"` makes that match wrong
    /// with no way to take it back. Pushing after finishing is therefore a
    /// programming error rather than a recoverable state, and is reported as
    /// one.
    finished: bool,
    _haystack: PhantomData<fn(&H)>,
}

/// Written by hand rather than derived so that the buffer is reported as a
/// length rather than as content -- it holds a slice of the caller's input --
/// and so that the impl holds for every `R`, not just the ones that are
/// [`Debug`](core::fmt::Debug). Generated matchers do implement `Debug`; a
/// derive would still constrain the impl to `R: Debug` and would print the
/// caller's bytes.
impl<R, H, const WINDOW: usize, const MAX_MATCH: usize, const LOOKBEHIND: usize> Debug
    for Window<R, H, WINDOW, MAX_MATCH, LOOKBEHIND>
where
    H: Haystack + ?Sized,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("Window")
            .field("window", &WINDOW)
            .field("max_match", &MAX_MATCH)
            .field("lookbehind", &LOOKBEHIND)
            .field("buffered", &self.len)
            .field("position", &(self.origin + self.len as u64))
            .finish_non_exhaustive()
    }
}

impl<R, H, const WINDOW: usize, const MAX_MATCH: usize, const LOOKBEHIND: usize>
    Window<R, H, WINDOW, MAX_MATCH, LOOKBEHIND>
where
    H: Haystack + ?Sized,
    R: Regex<H>,
{
    /// The retained-input bound this window was sized for.
    pub const RETENTION: usize = MAX_MATCH + LOOKBEHIND;

    // A trim keeps `MAX_MATCH` bytes at the tail (plus up to 3 when `keep_from`
    // walks back to a UTF-8 boundary) and at least `max(LOOKBEHIND, 1)` bytes
    // before `keep_from` (so `\A` cannot match mid-stream, plus up to 3 when
    // `drop` walks back to a UTF-8 boundary). Leaving room for one more
    // character (`4` bytes for `str`, `1` for `[u8]`) guarantees forward
    // progress on every push.
    const VALID_WINDOW: () = {
        let leading = if LOOKBEHIND > 0 { LOOKBEHIND } else { 1 };
        let alignment_and_step = if H::UTF8 { 3 + 3 + 4 } else { 1 };
        let min_window = match MAX_MATCH.checked_add(leading) {
            Some(retention) => retention.checked_add(alignment_and_step),
            None => None,
        };
        assert!(
            matches!(min_window, Some(min) if WINDOW >= min),
            "window is too small to guarantee progress"
        );
    };

    /// Start an empty window over `matcher`.
    #[must_use]
    pub fn new(matcher: R) -> Self {
        let () = Self::VALID_WINDOW;
        Self {
            matcher,
            buf: [0; WINDOW],
            len: 0,
            origin: 0,
            cursor: Cursor::new(!R::MATCH_START_RESET),
            flushed: 0,
            finished: false,
            _haystack: PhantomData,
        }
    }

    /// Total bytes accepted so far.
    #[must_use]
    pub const fn position(&self) -> u64 {
        self.origin + self.len as u64
    }

    /// Forget everything and start over.
    ///
    /// This is the only way out of the finished state, and the intended way to
    /// reuse one window across many inputs: it clears the bookkeeping without
    /// touching the buffer, so no allocation or zeroing happens.
    pub fn reset(&mut self) {
        self.len = 0;
        self.origin = 0;
        self.cursor = Cursor::new(!R::MATCH_START_RESET);
        self.flushed = 0;
        self.finished = false;
    }

    /// Panic if input is pushed after the stream was declared finished.
    ///
    /// # Panics
    ///
    /// Always, when called after any `finish*` without an intervening
    /// [`reset`](Self::reset).
    fn assert_not_finished(&self) {
        assert!(
            !self.finished,
            "push after finish: the stream was already declared ended, and matches \
             reported by `finish` are final and cannot be retracted. Call `reset` \
             to start a new input."
        );
    }

    /// Accept a block, reporting matches that can no longer change.
    ///
    /// The block is copied into the window in pieces rather than scanned where
    /// it lies, because a match may span the boundary between two blocks and
    /// [`PushMatch::text`] has to be one contiguous borrow. The window always has
    /// room for at least one more character after a trim, so this terminates.
    ///
    /// # Panics
    ///
    /// If called after [`finish`](Self::finish) without an intervening
    /// [`reset`](Self::reset).
    pub fn push<F: FnMut(PushMatch<'_, H>)>(&mut self, block: &H, mut on_match: F) {
        self.assert_not_finished();
        let total = block.as_bytes().len();
        let mut at = 0;
        while at < total {
            if at >= self.len {
                // Every retained byte came from `block[at - self.len..at]`, so
                // scan the remaining slice directly as `&H` without copying
                // through `self.buf` or revalidating UTF-8.
                let hay = block.slice(at - self.len, total);
                let hay_len = hay.as_bytes().len();
                let drop = {
                    let Self {
                        matcher,
                        origin,
                        cursor,
                        flushed,
                        ..
                    } = self;
                    Self::scan_in(matcher, hay, cursor, *origin, false, &mut on_match);
                    Self::trim_in(hay, hay_len, cursor, flushed, &mut Discard)
                };
                self.finish_direct(hay, drop);
                break;
            }
            let free = WINDOW - self.len;
            // Cut on a character boundary, so the window is always valid `H`.
            let take = block.floor_valid((at + free).min(total));
            assert!(take > at, "push made no progress");
            let piece = block.slice(at, take).as_bytes();
            self.buf[self.len..self.len + piece.len()].copy_from_slice(piece);
            self.len += piece.len();
            at = take;

            // One `H` view per fill, shared by the search and the trim: over
            // `str`, materializing it revalidates the whole window, and
            // `#![deny(unsafe_code)]` leaves no way to skip that, so it is done
            // once rather than once each.
            let drop = {
                let Self {
                    matcher,
                    buf,
                    len,
                    origin,
                    cursor,
                    flushed,
                    ..
                } = self;
                let len = *len;
                let hay = H::from_bytes(&buf[..len]);
                Self::scan_in(matcher, hay, cursor, *origin, false, &mut on_match);
                Self::trim_in(hay, len, cursor, flushed, &mut Discard)
            };
            self.apply_trim(drop);
        }
    }

    /// Report everything left, knowing no more input is coming.
    ///
    /// Terminal: the matches reported here are final, so pushing more input
    /// afterwards panics. Calling `finish` again before [`reset`](Self::reset)
    /// is an idempotent no-op.
    pub fn finish<F: FnMut(PushMatch<'_, H>)>(&mut self, mut on_match: F) {
        if self.finished {
            return;
        }
        self.scan(true, &mut on_match);
        self.finished = true;
    }

    /// Search the retained window, reporting matches that cannot change.
    ///
    /// The enumeration rule — leftmost-first, non-overlapping, empty matches
    /// suppressed at the previous match end — is not implemented here; it is
    /// [`cursor::step`], the same code the in-memory iterators run. What this
    /// adds is the two rules that windowing needs and a whole haystack does not,
    /// both carried by [`Partial`]:
    ///
    /// - **A match is final only once every extension of it is retained, and it
    ///   does not touch the window end.** Both halves are load-bearing, and each
    ///   alone is wrong. `(a{1,2}?b){1,3}` on `aaba` matches `aab`, and a further
    ///   `b` would have made it match `aabab`, so a match starting at `s` is only
    ///   decidable once `s + MAX_MATCH` bytes are present — the furthest it could
    ///   reach. But `$` compiles to `pos == len`, so a match *ending* at the
    ///   window end may have satisfied an end anchor that more input would
    ///   falsify, however far its start is from the end. `ab$` needs only two
    ///   bytes, yet `ab` followed by `x` must not match.
    /// - **Running out of matches is not the end.** More input may produce more,
    ///   so the cursor must not latch, which is what `Partial::TERMINAL` denies
    ///   and `Complete::TERMINAL` grants.
    ///
    /// A third rule lives in [`trim`] rather than here: **the search never starts
    /// at window offset 0 once anything has been discarded.** `\A` compiles to
    /// `pos == 0`, so searching from 0 in a later window would assert
    /// start-of-input in the middle of it.
    ///
    /// [`cursor::step`]: crate::cursor::step
    /// [`trim`]: Self::trim_in
    fn scan<F: FnMut(PushMatch<'_, H>)>(&mut self, at_end: bool, on_match: &mut F) {
        // Destructured so the borrow of `buf` and the cursor updates are disjoint
        // field borrows rather than two overlapping borrows of `self`.
        let Self {
            matcher,
            buf,
            len,
            origin,
            cursor,
            ..
        } = self;
        let hay = H::from_bytes(&buf[..*len]);
        Self::scan_in(matcher, hay, cursor, *origin, at_end, on_match);
    }

    /// [`scan`](Self::scan) over a view of the window the caller already holds.
    ///
    /// The fill loops search and then trim, and both need the retained bytes as
    /// `H`; taking the view as an argument is what lets one validation serve
    /// both.
    fn scan_in<F: FnMut(PushMatch<'_, H>)>(
        matcher: &R,
        hay: &H,
        cursor: &mut Cursor,
        origin: u64,
        at_end: bool,
        on_match: &mut F,
    ) {
        let extent = Partial {
            max_match: MAX_MATCH,
            at_end,
        };

        walk(
            hay.as_bytes(),
            H::UTF8,
            cursor,
            &extent,
            |at| matcher.find_at(hay, at).map(|m| (m, m.start(), m.end())),
            |m| {
                on_match(PushMatch::new(
                    origin + m.start() as u64,
                    origin + m.end() as u64,
                    hay.slice(m.start(), m.end()),
                ));
            },
        );
    }

    /// Accept a block, replacing every match that has become certain.
    ///
    /// Output goes to `out` as it settles, so nothing is buffered beyond the
    /// window: bytes before a final match are written once the match is final,
    /// and bytes in a stretch with no match are written once [`trim`] has proven
    /// no match can start there.
    ///
    /// [`trim`]: Self::trim_in
    pub fn push_replace<P: Replacer<H>, S: Sink<H> + ?Sized>(
        &mut self,
        block: &H,
        replacement: &mut P,
        out: &mut S,
    ) {
        if let Some(literal) = replacement.as_literal() {
            self.blocks_matches(block, out, &mut |_, out| out.write(literal));
        } else if let Some(text) = replacement.as_template() {
            let template = Template::compile(text);
            if let Some(literal) = template.literal() {
                self.blocks_matches(block, out, &mut |_, out| out.write(literal));
            } else {
                self.blocks(block, out, &mut |caps, out| template.expand(caps, out));
            }
        } else {
            self.blocks(block, out, &mut |caps, out| {
                replacement.replace_append(caps, out);
            });
        }
    }

    /// Replace what is left, knowing no more input is coming.
    ///
    /// Terminal: pushing more input afterwards panics. Calling `finish_replace`
    /// again before [`reset`](Self::reset) is an idempotent no-op.
    pub fn finish_replace<P: Replacer<H>, S: Sink<H> + ?Sized>(
        &mut self,
        replacement: &mut P,
        out: &mut S,
    ) {
        if self.finished {
            return;
        }
        if let Some(literal) = replacement.as_literal() {
            self.stream_matches(true, out, &mut |_, out| out.write(literal));
        } else if let Some(text) = replacement.as_template() {
            let template = Template::compile(text);
            if let Some(literal) = template.literal() {
                self.stream_matches(true, out, &mut |_, out| out.write(literal));
            } else {
                self.stream(true, out, &mut |caps, out| template.expand(caps, out));
            }
        } else {
            self.stream(true, out, &mut |caps, out| {
                replacement.replace_append(caps, out);
            });
        }
        self.flush_to(self.len, out);
        self.finished = true;
    }

    /// Accept a block, writing the text between matches and ending a field at
    /// each one.
    ///
    /// A field is the text *between* matches and so has no bound — it can be
    /// longer than the window, and longer than any block. It therefore reaches
    /// the sink in pieces, and only [`Sink::end_field`] says where one field
    /// stops and the next begins.
    pub fn push_split<S: Sink<H> + ?Sized>(&mut self, block: &H, out: &mut S) {
        self.blocks_matches(block, out, &mut |_, out| out.end_field());
    }

    /// Emit the trailing field, knowing no more input is coming.
    ///
    /// Always ends one more field, even if the input ended on a match or was
    /// empty, which is what makes this agree with
    /// [`Regex::split`](crate::Regex::split): splitting `"a,"` on `","` is two
    /// fields, the second of them empty.
    ///
    /// Terminal: pushing more input afterwards panics. Calling `finish_split`
    /// again before [`reset`](Self::reset) is an idempotent no-op.
    pub fn finish_split<S: Sink<H> + ?Sized>(&mut self, out: &mut S) {
        if self.finished {
            return;
        }
        self.stream_matches(true, out, &mut |_, out| out.end_field());
        self.flush_to(self.len, out);
        out.end_field();
        self.finished = true;
    }

    /// Copy a block through the window in window-sized pieces, streaming as it
    /// goes. The piece loop is [`push`](Self::push)'s, for the same reason: a
    /// match may span a block boundary, so it has to be searched in one
    /// contiguous buffer.
    fn blocks<S: Sink<H> + ?Sized>(
        &mut self,
        block: &H,
        out: &mut S,
        on_match: &mut impl FnMut(&Captures<'_, H>, &mut S),
    ) {
        self.assert_not_finished();
        let total = block.as_bytes().len();
        let mut at = 0;
        while at < total {
            if at >= self.len {
                let hay = block.slice(at - self.len, total);
                let hay_len = hay.as_bytes().len();
                let drop = {
                    let Self {
                        matcher,
                        cursor,
                        flushed,
                        ..
                    } = self;
                    Self::stream_in(matcher, hay, cursor, flushed, false, out, on_match);
                    Self::trim_in(hay, hay_len, cursor, flushed, out)
                };
                self.finish_direct(hay, drop);
                break;
            }
            let free = WINDOW - self.len;
            let take = block.floor_valid((at + free).min(total));
            assert!(take > at, "push made no progress");
            let piece = block.slice(at, take).as_bytes();
            self.buf[self.len..self.len + piece.len()].copy_from_slice(piece);
            self.len += piece.len();
            at = take;

            // One `H` view per fill; see the note in `push`.
            let drop = {
                let Self {
                    matcher,
                    buf,
                    len,
                    cursor,
                    flushed,
                    ..
                } = self;
                let len = *len;
                let hay = H::from_bytes(&buf[..len]);
                Self::stream_in(matcher, hay, cursor, flushed, false, out, on_match);
                Self::trim_in(hay, len, cursor, flushed, out)
            };
            self.apply_trim(drop);
        }
    }

    fn blocks_matches<S: Sink<H> + ?Sized>(
        &mut self,
        block: &H,
        out: &mut S,
        on_match: &mut impl FnMut(&Match<'_, H>, &mut S),
    ) {
        self.assert_not_finished();
        let total = block.as_bytes().len();
        let mut at = 0;
        while at < total {
            if at >= self.len {
                let hay = block.slice(at - self.len, total);
                let hay_len = hay.as_bytes().len();
                let drop = {
                    let Self {
                        matcher,
                        cursor,
                        flushed,
                        ..
                    } = self;
                    Self::stream_matches_in(matcher, hay, cursor, flushed, false, out, on_match);
                    Self::trim_in(hay, hay_len, cursor, flushed, out)
                };
                self.finish_direct(hay, drop);
                break;
            }
            let free = WINDOW - self.len;
            let take = block.floor_valid((at + free).min(total));
            assert!(take > at, "push made no progress");
            let piece = block.slice(at, take).as_bytes();
            self.buf[self.len..self.len + piece.len()].copy_from_slice(piece);
            self.len += piece.len();
            at = take;

            let drop = {
                let Self {
                    matcher,
                    buf,
                    len,
                    cursor,
                    flushed,
                    ..
                } = self;
                let len = *len;
                let hay = H::from_bytes(&buf[..len]);
                Self::stream_matches_in(matcher, hay, cursor, flushed, false, out, on_match);
                Self::trim_in(hay, len, cursor, flushed, out)
            };
            self.apply_trim(drop);
        }
    }

    /// Search the retained window, writing out everything that has settled.
    ///
    /// The same walk as [`scan`](Self::scan) — same cursor, same [`Partial`]
    /// extent, so the two agree on which matches exist by construction — except
    /// that it also emits the text *between* matches, and reports each match as
    /// [`Captures`] so a `$1` template can be expanded. Splitting and literal
    /// replacement use the parallel match-only walk below.
    fn stream<S: Sink<H> + ?Sized>(
        &mut self,
        at_end: bool,
        out: &mut S,
        on_match: &mut impl FnMut(&Captures<'_, H>, &mut S),
    ) {
        let Self {
            matcher,
            buf,
            len,
            cursor,
            flushed,
            ..
        } = self;
        let hay = H::from_bytes(&buf[..*len]);
        Self::stream_in(matcher, hay, cursor, flushed, at_end, out, on_match);
    }

    fn stream_matches<S: Sink<H> + ?Sized>(
        &mut self,
        at_end: bool,
        out: &mut S,
        on_match: &mut impl FnMut(&Match<'_, H>, &mut S),
    ) {
        let Self {
            matcher,
            buf,
            len,
            cursor,
            flushed,
            ..
        } = self;
        let hay = H::from_bytes(&buf[..*len]);
        Self::stream_matches_in(matcher, hay, cursor, flushed, at_end, out, on_match);
    }

    /// [`stream`](Self::stream) over a view of the window the caller already
    /// holds, for the same reason as [`scan_in`](Self::scan_in).
    fn stream_in<S: Sink<H> + ?Sized>(
        matcher: &R,
        hay: &H,
        cursor: &mut Cursor,
        flushed: &mut usize,
        at_end: bool,
        out: &mut S,
        on_match: &mut impl FnMut(&Captures<'_, H>, &mut S),
    ) {
        let extent = Partial {
            max_match: MAX_MATCH,
            at_end,
        };

        walk(
            hay.as_bytes(),
            H::UTF8,
            cursor,
            &extent,
            |at| {
                matcher.captures_at(hay, at).map(|c| {
                    let m = c.overall();
                    (c, m.start(), m.end())
                })
            },
            |caps| {
                let m = caps.overall();
                if m.start() > *flushed {
                    out.write(hay.slice(*flushed, m.start()));
                }
                on_match(&caps, out);
                // The matched text is consumed, not emitted: replacement has
                // just written something in its place, and splitting drops the
                // delimiter.
                *flushed = m.end();
            },
        );
    }

    fn stream_matches_in<S: Sink<H> + ?Sized>(
        matcher: &R,
        hay: &H,
        cursor: &mut Cursor,
        flushed: &mut usize,
        at_end: bool,
        out: &mut S,
        on_match: &mut impl FnMut(&Match<'_, H>, &mut S),
    ) {
        let extent = Partial {
            max_match: MAX_MATCH,
            at_end,
        };

        walk(
            hay.as_bytes(),
            H::UTF8,
            cursor,
            &extent,
            |at| matcher.find_at(hay, at).map(|m| (m, m.start(), m.end())),
            |m| {
                if m.start() > *flushed {
                    out.write(hay.slice(*flushed, m.start()));
                }
                on_match(&m, out);
                *flushed = m.end();
            },
        );
    }

    /// Discard input that can no longer take part in a match.
    ///
    /// A position `p` is a *proven* non-start once `p + MAX_MATCH` bytes are
    /// retained and the scan passed over it, because every match that could begin
    /// there was entirely present and would have been found. So the earliest
    /// position still worth keeping is whichever is later of the scan cursor and
    /// `len - MAX_MATCH`, and the cursor can be advanced to meet it — without
    /// that advance an input containing no matches at all would pin the window at
    /// offset 0 and fill it.
    ///
    /// `LOOKBEHIND` bytes before that point are kept, because `^`, `\b` and
    /// lookbehind read to the left of where they are evaluated.
    ///
    /// That same proof is what makes those bytes *emittable*, so this is also
    /// where the streaming drivers flush: a position proven to start no match,
    /// in a stretch where no match was found at all, is a position whose byte is
    /// output and will never be revised. Search passes [`Discard`] rather than
    /// getting a second copy of this function without a sink in it; the cost is
    /// one slice per window fill, against a `copy_within` of up to `WINDOW`
    /// bytes in the same call.
    ///
    /// Split in two so that the whole of the decision is made while the caller's
    /// `H` view of the window is alive and only the buffer move outlives it:
    /// this half flushes and returns how much to discard,
    /// [`apply_trim`](Self::apply_trim) performs the move.
    fn trim_in<S: Sink<H> + ?Sized>(
        hay: &H,
        len: usize,
        cursor: &mut Cursor,
        flushed: &mut usize,
        out: &mut S,
    ) -> usize {
        let cursor_at = cursor.at();
        let retention_floor = len.saturating_sub(MAX_MATCH);
        let keep_from = if cursor_at >= retention_floor {
            cursor_at
        } else {
            hay.floor_valid(retention_floor)
        };
        cursor.seek(keep_from);

        let mut drop = keep_from.saturating_sub(LOOKBEHIND);
        if drop > 0 {
            // Leave at least one byte behind the cursor, so the next search
            // starts at a non-zero offset and `\A` cannot assert start-of-input
            // in the middle of the input.
            drop = drop.min(keep_from - 1);
        }

        if keep_from > *flushed {
            out.write(hay.slice(*flushed, keep_from));
            *flushed = keep_from;
        }
        hay.floor_valid(drop)
    }

    /// Slide the window down by `drop` bytes, the move [`trim_in`](Self::trim_in)
    /// decided on.
    fn apply_trim(&mut self, drop: usize) {
        if drop == 0 {
            return;
        }
        let len = self.len;
        self.buf.copy_within(drop..len, 0);
        self.len = len - drop;
        self.origin += drop as u64;
        self.cursor.rebase(drop);
        // Always exact rather than clamping: `drop` never exceeds `keep_from`,
        // and the flush in `trim_in` has just brought `flushed` up to it.
        self.flushed -= drop;
    }

    /// Retain the post-trim tail of a direct-scanned block slice.
    fn finish_direct(&mut self, hay: &H, drop: usize) {
        let tail = &hay.as_bytes()[drop..];
        self.buf[..tail.len()].copy_from_slice(tail);
        self.len = tail.len();
        self.origin += drop as u64;
        self.cursor.rebase(drop);
        self.flushed -= drop;
    }

    /// Write out retained bytes up to `upto` that no match claimed.
    fn flush_to<S: Sink<H> + ?Sized>(&mut self, upto: usize, out: &mut S) {
        if upto > self.flushed {
            let hay = H::from_bytes(&self.buf[..self.len]);
            out.write(hay.slice(self.flushed, upto));
            self.flushed = upto;
        }
    }
}
