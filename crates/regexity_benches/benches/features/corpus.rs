// Deterministic haystacks for the feature-level benchmark suite.
//
// Included (via `include!`) by `benches/features.rs`. Every corpus is either
// compiled in or generated from a fixed recipe, so a case measured today and the
// same case measured on another machine see byte-identical input. That is what
// makes the checked-in instruction-count baseline meaningful.
//
// The corpora are deliberately small (~64 KB). A feature benchmark isolates one
// scanner or one construct; it does not need a novel to do that, and instrumented
// Gungraun measurements run far slower than native, so a 595 KB haystack would
// make a full refresh take a coffee break rather than a minute.

use std::fmt::Write as _;
use std::sync::OnceLock;

/// Target size for every generated corpus.
pub(crate) const CORPUS_BYTES: usize = 64 * 1024;

/// Target size for [`Corpus::Stream`], the one corpus that has to span many
/// blocks rather than fit in one.
pub(crate) const STREAM_BYTES: usize = 1024 * 1024;

/// Which haystack a case runs against.
///
/// Cases come in pairs that differ only in the corpus, so that "does this
/// scanner reach its vector main loop" is a separate measurement from "what does
/// this scanner cost per call".
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Corpus {
    /// ~64 KB of English prose. The general-purpose case.
    Prose,
    /// The first 64 bytes of `Prose`. Per-call overhead, not throughput.
    ProseShort,
    /// The first 1 KiB of `Prose`, for scaling curves.
    Prose1k,
    /// ASCII lowercase only: dense for `[a-z]`, empty for everything else.
    Lower,
    /// Digits and separators: dense for `\d`, sparse for letters.
    Digits,
    /// Latin, Greek, Cyrillic and CJK interleaved: multi-byte scanning.
    Unicode,
    /// Russian prose: every letter is two bytes and *no* byte is ASCII except
    /// the spaces and punctuation. [`Self::Unicode`] interleaves scripts and so
    /// is about 44% non-ASCII; this one is about 85%, which is the density the
    /// rebar Russian haystacks have and the density at which a scanner that
    /// stops on every high byte stops on nearly every byte.
    Cyrillic,
    /// Prose with no letter above `\x7f` and no digit at all: the corpus a
    /// non-matching case can be sure of.
    Barren,
    /// Newline-separated 36-character UUIDs. Short records, one per line, for
    /// workloads whose cost is per call rather than per byte.
    Uuids,
    /// [`Self::Uuids`] with one character cut from each record, so every line
    /// is 35 characters: the right shape, the wrong length.
    UuidsShort,
    /// 1 MiB of prose. The only corpus above [`CORPUS_BYTES`], and it exists for
    /// one reason: the streaming layers are about what happens *across* blocks,
    /// and a corpus smaller than a few blocks cannot show that. Sized so that
    /// [`crate::io::DEFAULT_BLOCK_SIZE`]-sized blocks run sixteen times.
    Stream,
    /// 64 KB of non-UTF-8 binary with an 8-byte signature buried two thirds of
    /// the way in. The only corpus that is not valid UTF-8, and so the only one
    /// a byte-mode case can use to measure a literal search over data that is
    /// genuinely not text. Has no [`text`](Self::text).
    Binary,
    /// Python source, in the shape `04-ruff-noqa` searches: mostly ordinary
    /// lines, with a `# noqa` suppression comment on every sixteenth. The
    /// comment is rare and has no leading literal the pattern can be entered
    /// on, which is the property the case is about.
    Code,
    /// Title-case text: long runs of capitalised words separated by ordinary
    /// lowercase ones. English prose has no run of ten capitalised words in it,
    /// so `(?:[A-Z][a-z]+\s*){10,100}` finds nothing there and the case would
    /// measure a scan that never enters the loop; the rebar haystack for that
    /// benchmark does contain such runs, and this reproduces them.
    Capitals,
    /// Date-like tokens, including valid and invalid month names, for the
    /// captured DFA path used by rebar's `03-date`.
    DateTokens,
    /// `x=` followed by ten thousand `x`, byte for byte the rebar
    /// `cloud-flare-redos` haystack. Its point is that the only `=` is at the
    /// very front, so an engine that tries every split of two adjacent
    /// unbounded wildcards does quadratic work here and nothing else does.
    Redos,
    /// The first hundred bytes of [`Self::Redos`]. The pair exists to measure
    /// *scaling*: a cost that is linear in the haystack shows the same
    /// instructions per byte in both, and one that is not does not.
    RedosShort,
    /// One repeated byte for capture-slot reset cases that must fail at every
    /// candidate start without a prefilter.
    Reset,
    /// The first 1 KiB of [`Self::Reset`], for scaling curves.
    Reset1k,
    /// Log traffic in the shape `customer_suite`'s redaction scenarios publish:
    /// mostly ordinary request lines, with a 32-character secret on every
    /// eighth. The distinguishing property is the run-length distribution --
    /// runs of `[A-Za-z0-9+/]` are two to eight bytes long everywhere except
    /// the secrets, so a scanner that measures runs skips almost the whole
    /// corpus and one that only finds members skips none of it.
    Logs,
}

impl Corpus {
    /// The haystack, generated once per process.
    ///
    /// # Panics
    ///
    /// Panics for the binary corpus; use [`Self::bytes`] instead.
    #[expect(
        clippy::panic,
        reason = "requesting UTF-8 text from a deliberately binary benchmark corpus is fixture misuse"
    )]
    #[must_use]
    pub(crate) fn text(self) -> &'static str {
        match self {
            Self::Prose => prose(),
            Self::ProseShort => &prose()[..64],
            Self::Prose1k => &prose()[..1024],
            Self::Lower => generated(&LOWER, |b| fill(b, "abcdefghijklmnopqrstuvwxyz")),
            Self::Digits => generated(&DIGITS, |b| fill(b, "0123456789-.,:/ ")),
            Self::Unicode => generated(&UNICODE, |b| {
                fill(
                    b,
                    "abc \u{e9}\u{f1} \u{3b1}\u{3b2} \u{440}\u{443} \u{4e16}\u{754c} ",
                );
            }),
            Self::Cyrillic => generated(&CYRILLIC, |b| {
                fill(
                    b,
                    "\u{412}\u{441}\u{451} \u{441}\u{43c}\u{435}\u{448}\u{430}\u{43b}\u{43e}\u{441}\u{44c} \u{438} \u{432}\u{440}\u{430}\u{449}\u{430}\u{43b}\u{43e}\u{441}\u{44c}, \u{428}\u{435}\u{440}\u{43b}\u{43e}\u{43a} \u{425}\u{43e}\u{43b}\u{43c}\u{441} \u{441}\u{442}\u{43e}\u{44f}\u{43b} \u{443} \u{43e}\u{43a}\u{43d}\u{430} ",
                );
            }),
            Self::Barren => generated(&BARREN, |b| fill(b, "qq wz vk xj ")),
            Self::Uuids => generated(&UUIDS, |b| {
                fill(b, "550e8400-e29b-41d4-a716-446655440000\n");
            }),
            Self::UuidsShort => generated(&UUIDS_SHORT, |b| {
                fill(b, "550e8400-e29b-41d4-a716-44665544000\n");
            }),
            Self::Stream => generated(&STREAM, |b| {
                while b.len() < STREAM_BYTES {
                    b.push_str(prose());
                }
                let mut end = STREAM_BYTES;
                while !b.is_char_boundary(end) {
                    end -= 1;
                }
                b.truncate(end);
            }),
            Self::Code => generated(&CODE, |b| {
                let mut i = 0usize;
                while b.len() < CORPUS_BYTES {
                    if i.is_multiple_of(16) {
                        let _ = writeln!(b, "    value = compute(x, y)  # noqa: E501, F401");
                    } else {
                        let _ = writeln!(b, "    result = handler.process(item_{i}, timeout=30)");
                    }
                    i += 1;
                }
            }),
            Self::Capitals => generated(&CAPITALS, |b| {
                let mut i = 0usize;
                while b.len() < CORPUS_BYTES {
                    if i.is_multiple_of(4) {
                        b.push_str(
                            "The Quick Brown Fox Jumps Over Lazy Dogs While Every \
                             Watchful Heron Waits Beside Calm Water ",
                        );
                    } else {
                        b.push_str("and then the rest of it ran on quietly for a while ");
                    }
                    i += 1;
                }
                let mut end = CORPUS_BYTES;
                while !b.is_char_boundary(end) {
                    end -= 1;
                }
                b.truncate(end);
            }),
            Self::DateTokens => generated(&DATE_TOKENS, |b| fill(b, "3jan 12feb 9zzz 7sun ")),
            Self::Redos => generated(&REDOS, |b| {
                b.push_str("x=");
                for _ in 0..10_000 {
                    b.push('x');
                }
            }),
            Self::RedosShort => generated(&REDOS_SHORT, |b| {
                b.push_str("x=");
                for _ in 0..98 {
                    b.push('x');
                }
            }),
            Self::Reset => generated(&RESET, |b| fill(b, "y")),
            Self::Reset1k => &generated(&RESET, |b| fill(b, "y"))[..1024],
            Self::Logs => generated(&LOGS, |b| {
                let mut i = 0usize;
                while b.len() < CORPUS_BYTES {
                    if i.is_multiple_of(8) {
                        let _ = writeln!(b, "{i} auth token=abcdefghijklmnopqrstuvwxyz012345 ok");
                    } else {
                        let _ = writeln!(b, "{i} request path=/api/v1/items/{i} status=200");
                    }
                    i += 1;
                }
            }),
            Self::Binary => panic!("{} is not valid UTF-8; use bytes()", self.tag()),
        }
    }

    /// The haystack as bytes.
    ///
    /// Every corpus but [`Self::Binary`] is valid UTF-8, so this is normally
    /// just the text. Byte-mode cases go through here so that one of them can be
    /// binary without the others having to care.
    #[must_use]
    pub(crate) fn bytes(self) -> &'static [u8] {
        match self {
            Self::Binary => binary(),
            _ => self.text().as_bytes(),
        }
    }

    /// Materialise the corpus and return its length, without running any
    /// workload. The `--empty` calibration run uses this so that corpus
    /// generation is inside the part of the measurement that gets subtracted.
    #[must_use]
    pub(crate) fn materialize(self) -> usize {
        self.bytes().len()
    }

    /// A short name for reports and case ids.
    #[must_use]
    pub(crate) fn tag(self) -> &'static str {
        match self {
            Self::Prose => "prose",
            Self::ProseShort => "short",
            Self::Prose1k => "prose-1k",
            Self::Lower => "lower",
            Self::Digits => "digits",
            Self::Unicode => "unicode",
            Self::Cyrillic => "cyrillic",
            Self::Barren => "barren",
            Self::Uuids => "uuids",
            Self::UuidsShort => "uuids-short",
            Self::Stream => "stream",
            Self::Binary => "binary",
            Self::Code => "code",
            Self::Capitals => "capitals",
            Self::DateTokens => "date-tokens",
            Self::Redos => "redos",
            Self::RedosShort => "redos-short",
            Self::Reset => "reset",
            Self::Reset1k => "reset-1k",
            Self::Logs => "logs",
        }
    }
}

/// Repeat `seed` until the buffer reaches [`CORPUS_BYTES`], truncating on a
/// character boundary so the result is always valid UTF-8.
fn fill(buf: &mut String, seed: &str) {
    while buf.len() < CORPUS_BYTES {
        buf.push_str(seed);
    }
    let mut end = CORPUS_BYTES;
    while !buf.is_char_boundary(end) {
        end -= 1;
    }
    buf.truncate(end);
}

fn generated(cell: &'static OnceLock<String>, build: fn(&mut String)) -> &'static str {
    cell.get_or_init(|| {
        let mut s = String::with_capacity(CORPUS_BYTES + 32);
        build(&mut s);
        s
    })
}

static LOWER: OnceLock<String> = OnceLock::new();
static DIGITS: OnceLock<String> = OnceLock::new();
static UNICODE: OnceLock<String> = OnceLock::new();
static CYRILLIC: OnceLock<String> = OnceLock::new();
static BARREN: OnceLock<String> = OnceLock::new();
static UUIDS: OnceLock<String> = OnceLock::new();
static UUIDS_SHORT: OnceLock<String> = OnceLock::new();
static PROSE: OnceLock<&'static str> = OnceLock::new();
static STREAM: OnceLock<String> = OnceLock::new();
static BINARY: OnceLock<Vec<u8>> = OnceLock::new();
static LOGS: OnceLock<String> = OnceLock::new();
static CODE: OnceLock<String> = OnceLock::new();
static CAPITALS: OnceLock<String> = OnceLock::new();
static DATE_TOKENS: OnceLock<String> = OnceLock::new();
static REDOS: OnceLock<String> = OnceLock::new();
static REDOS_SHORT: OnceLock<String> = OnceLock::new();
static RESET: OnceLock<String> = OnceLock::new();

/// The binary corpus: a byte cycle with a PNG signature spliced in once.
///
/// The cycle length is coprime with 8, so the signature occurs exactly once and
/// no prefix of it occurs by accident. It mirrors `customer_suite::binary_haystack`
/// deliberately -- that scenario is the one published number this suite could not
/// reach, so the deterministic case has to be the same shape to say anything
/// about it.
fn binary() -> &'static [u8] {
    BINARY.get_or_init(|| {
        let mut v: Vec<u8> = (0..CORPUS_BYTES)
            .map(|i| u8::try_from(i % 251).expect("i % 251 < 256"))
            .collect();
        let at = CORPUS_BYTES / 4 * 3;
        v.splice(at..at, *b"\x89PNG\r\n\x1a\n");
        v
    })
}

/// The prose corpus: a fixed-length prefix of the sherlock haystack, cut on a
/// character boundary.
fn prose() -> &'static str {
    PROSE.get_or_init(|| {
        let full = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/benches/sherlock/sherlock.txt"
        ));
        let mut end = CORPUS_BYTES;
        while !full.is_char_boundary(end) {
            end -= 1;
        }
        &full[..end]
    })
}
