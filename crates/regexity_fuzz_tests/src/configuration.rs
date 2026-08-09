/// Longest haystack the fuzzer will feed to either engine.
///
/// This is the single most effective structural guard: backtracking cost grows
/// exponentially in the *haystack* length, so halving the cap squares-roots the
/// worst case. 24 bytes is far longer than any generated pattern needs in order
/// to exercise every branch, quantifier bound and anchor.
pub const MAX_HAYSTACK: usize = 24;

/// Longest haystack the *long* pools will feed to either engine.
///
/// 24 bytes is far too short to reach the scanners' main loops: the SSE2 and
/// NEON backends consume 16-byte chunks and AVX2 consumes 32, so the default cap
/// drives at most one SSE2 iteration and never a single full AVX2 one. The
/// multi-chunk loop, the chunk-to-tail transition, and the handoff from a
/// scanner's answer to the backtracker that consumes it therefore went
/// unexercised end to end. (Each scanner is separately property-tested against a
/// scalar oracle on long inputs across every backend in `TEST_BACKENDS`; what was
/// missing is the *composition*, not the primitive.)
///
/// 256 bytes gives several full AVX2 iterations plus a ragged tail. It is a
/// second cap rather than a raised one: backtracking cost is exponential in
/// haystack length, so this is only ever applied to drivers whose oracle is
/// linear-time or is regexity itself, never to the `fancy-regex` pool. The
/// watchdog still stands behind it either way.
pub const MAX_HAYSTACK_LONG: usize = 256;

/// Longest haystack fed to an *external* oracle.
///
/// A third cap, between [`MAX_HAYSTACK`] and [`MAX_HAYSTACK_LONG`], and it exists
/// because the external oracles sit on the wrong side of the line
/// [`MAX_HAYSTACK_LONG`] draws. Node, `CPython` and .NET are backtrackers, like
/// `fancy-regex` and unlike `regex`; unlike `fancy-regex` they take no step
/// limit from us, they run in a subprocess this harness does not time out, and
/// the watchdog guards *this* process, not that one. Feeding them 256 bytes
/// would put the suite's only unbounded runaway path outside every guard the
/// crate has.
///
/// 96 bytes is chosen against the two lane widths named in
/// [`NARROW_LANES`](crate::NARROW_LANES) and [`WIDE_LANES`](crate::WIDE_LANES):
/// six full 16-byte chunks, three full 32-byte ones, and a tail at every phase
/// in between. That is enough for the main loop to iterate, exit, and hand off
/// to the tail -- which is the composition [`MAX_HAYSTACK`] never reaches -- at
/// four times the exponential exposure rather than the eleven times 256 would
/// be.
pub const MAX_HAYSTACK_EXTERNAL: usize = 96;

/// The narrow vector width every SIMD backend has: SSE2 and NEON, 16 bytes.
///
/// Named here, rather than left implicit in a haystack length, so that retuning
/// a scanner moves the corpus with it instead of silently leaving the sweep back
/// on the scalar tail. See `helpers::simd`, where each backend spells this as a
/// local `LANES`.
pub const NARROW_LANES: usize = 16;

/// The wide vector width: AVX2, 32 bytes. The counterpart to [`NARROW_LANES`].
pub const WIDE_LANES: usize = 32;

/// Backtracking steps allowed to the `fancy-regex` oracle before it gives up.
///
/// Omitting this is exactly what let the previous harness consume 36 GB: the
/// default is effectively unbounded. On overrun `fancy-regex` returns an error,
/// which we treat as "no verdict" and skip.
pub const BACKTRACK_LIMIT: usize = 100_000;
