//! Tuning constants shared by the emitter passes.
//!
//! `MAX_UNROLL` and `MEMO_THRESHOLD` are ceilings on how much work a single
//! pattern may cost at match time, and both are set by the same argument: a
//! shape whose cost doubles per layer is affordable for a dozen layers and
//! ruinous past that. `MAX_EMIT_FUNCS` is a ceiling on what it costs to *build*,
//! which is the user's `rustc` rather than the user's search.

/// Maximum number of optional copies we will unroll for a finite-max general loop
/// before switching to a counter (`Emitter::emit_counted_general_loop`).
///
/// Unrolling is the faster shape when it is safe, because each copy inlines, but
/// it is quadratically larger and — worse — *exponential* on a near-miss. The
/// unrolled chain lets an iteration be skipped and then resumed, so the paths to
/// a given layer are every subset rather than every prefix: `(?:abc){1,n}` against
/// `"abc" * (n-1) + "abd"` costs 4.2 us at n=16, 48.6 us at n=20 and 523.6 us at
/// n=24, and does not finish at n=64. The counted form admits one path per count
/// and answers the n=64 case in 0.75 us.
///
/// 12 is the same reasoning as `MEMO_THRESHOLD`: k optional layers cost at most
/// 2^k, so a dozen is a few thousand steps and invisible, while the growth past
/// it is not.
pub(super) const MAX_UNROLL: u32 = 12;

/// How many functions one pattern may emit before unrolling gives way to
/// counting.
///
/// `MAX_UNROLL` bounds the *optional* layers of a loop and nothing else. The
/// mandatory `min` copies were emitted straight-line whatever the count, which
/// is true of match time — they run once each either way — and false of emitted
/// size. Nothing bounded `min`: the parser accepts up to `u32::MAX`, and nesting
/// multiplies, so `(?:(?:abc){1000}){1000}` asks for a million copies of the
/// body's matcher functions.
///
/// Measured, at ~272 emitted bytes and ~67k of the macro's own retired
/// instructions per copy of a three-character body, and paid a second time by
/// `rustc`, which is where the growth actually hurts:
///
/// | copies | rustc time | peak RSS |
/// |--------|-----------|----------|
/// | 512    | 0.81 s    | 130 MB   |
/// | 1 024  | 0.67 s    | 159 MB   |
/// | 2 048  | 0.89 s    | 179 MB   |
/// | 4 096  | 1.39 s    | 245 MB   |
/// | 8 192  | 2.45 s    | 369 MB   |
/// | 16 384 | 4.32 s    | 805 MB   |
///
/// Flat to about two thousand and then doubling in memory per octave — and the
/// nested form reaches the far end of that table from two small-looking
/// integers. This is the same hazard `MAX_REDUCE_WORK` guards, and for the same
/// stated reason: the work would have been spent inside the user's `rustc`.
///
/// 512 is eight times the largest case in the codegen corpus — `ipv4` emits 54
/// functions, `apache-log` 40, `url` 34, and the deliberately awkward
/// `mandatory-open-64` 67 — so no pattern anyone writes comes near it, while
/// `rustc` at that size is still at its floor. Past it the emitter keeps
/// working; it just stops choosing the shape that is faster and larger over the
/// one that is flat.
///
/// The unit is emitted functions rather than copies because a copy is not a
/// fixed cost: a body containing an alternation emits several functions, and
/// counting copies would bound the wrong thing. Spending against the meter and
/// checking it, rather than predicting the cost up front, is what makes this a
/// bound rather than an estimate.
pub(super) const MAX_EMIT_FUNCS: usize = 512;

/// How many chained ambiguity points a pattern needs before it is compiled with
/// failure memoization.
///
/// Each point is a place the matcher can carry on in more than one way, so a
/// chain of `k` of them is worth up to `2^k` attempts at a position. Real
/// patterns sit far below this line — `ipv4` has 8, `url` 7, `email` 4, and a
/// few hundred wasted attempts is not something any measurement can see. It is
/// the long chains that are fatal: the 30-point pattern in the regression suite
/// took 2 seconds on 38 bytes and over 12 minutes on 200.
///
/// The threshold is what keeps the memo machinery out of ordinary patterns
/// entirely, so they pay nothing for it in generated code. Patterns above it pay
/// only in code size, because the table itself is allocated lazily and a search
/// that does not explode never touches it.
pub(super) const MEMO_THRESHOLD: usize = 12;
