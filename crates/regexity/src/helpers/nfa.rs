//! Running a compiled Thompson NFA program with Pike's algorithm.
//!
//! The compiler emits the program (see `crate::dfa::pike` and
//! `regexity_macros_impl::emit::nfa`); this is the loop that walks it. Shared
//! verbatim with `regexity_macros_impl` for the same reason [`super::dfa`] is:
//! the compiler's own tests run patterns through this loop, and a drifted
//! second copy would let them agree with a loop the generated code does not
//! use.
//!
//! # Why this exists beside the DFA tier
//!
//! [`super::dfa`] determinizes at build time, which is worst-case exponential
//! in table size even though it costs the *compiler* nothing -- a blow-up just
//! falls back. This is the tier underneath that floor: it never determinizes,
//! so it can never blow up, and its cost is `O(haystack bytes × program
//! states)` rather than `O(1)` per byte. It exists for the patterns wide enough
//! that the DFA tier's table would be too large to emit, and as the bounded
//! floor beneath every backend that can still fail open into unbounded search.
//!
//! # The algorithm
//!
//! A classic Pike VM: an ordered list of active threads, each a program
//! position and the haystack offset its candidate match began at. Every byte,
//! the list is epsilon-closed (splits and zero-width look conditions expanded
//! in priority order, a `Match` found part-way through discarding everything
//! lower priority still on the stack -- the same truncation rule
//! `regexity_macros_impl::dfa::determinize` documents at length, applied to a
//! thread list instead of a subset-construction stack) and then advanced by the
//! byte in hand.
//!
//! Unlike the DFA tier's automaton, this program is *anchored*: it matches only
//! at its own start state, with no self-restarting "skip a character and try
//! again" loop built in. An unanchored search instead injects a fresh thread at
//! the current position, at the lowest priority there is, on every step where
//! no match has yet been found. That is what lets a thread's start offset be
//! *tracked* rather than *encoded structurally*.
//!
//! Because the restart lives in the loop rather than in the program, the loop
//! is also what has to honour the haystack's own alphabet: over a `str` a seed
//! is injected only at a UTF-8 character boundary, so a reported span can never
//! begin inside a character the way a byte-level restart would let it. See
//! [`PikeTables::utf8`].
//!
//! # Three loops over one program
//!
//! [`find_span`] is the capture-erased forward search: a thread carries its
//! start offset and nothing else. [`find_span_captures`] is the tagged
//! forward search: a thread carries a slot vector the program's `Save`
//! instructions write into, which is what gives `captures`, `replace` and
//! `split` a bounded backend on an *ambiguous* pattern, where the one-pass
//! tier ([`super::onepass`]) has nothing to offer. [`find_start`] walks a
//! mirrored program right to left from a known end, which is what a wholly
//! end-constrained pattern's reverse candidate is built on. All three walk
//! the same instruction encoding and share the same closure rules, so a
//! difference between them is a defect rather than a design.
//!
//! # Bounded, not amortized
//!
//! The active list and its membership stamps are sized to the program once per
//! call and never grow past it, so memory is `O(states)` regardless of the
//! haystack. Nothing here is a cache with an eviction policy to reason about.

// This file is compiled into both crates. In the runtime these items are
// re-exported and genuinely public; in the compiler the module is private and
// exists only so the tier's tests run the same loop the generated code will.
// The lint is right about one of those and wrong about the other, and there is
// no attribute that is right about both.
#![allow(
    unreachable_pub,
    dead_code,
    clippy::allow_attributes,
    reason = "shared verbatim between the runtime, which exports these, and the \
              compiler, whose copy of the module is private and, until codegen \
              selects the tier, reached only from its tests"
)]
// The explicit `alloc` imports below are redundant once this file is compiled
// into the `regexity_macros_impl` copy (a plain `std` crate, where `Vec` is
// already in the prelude) or into `regexity` with the `std` feature on. They
// are not redundant in `regexity`'s `no_std` + `alloc` build, which is the one
// that would otherwise fail to compile, so the import stays and the warning is
// silenced rather than the import removed.
#[allow(redundant_imports, clippy::allow_attributes, reason = "see above")]
use alloc::{vec, vec::Vec};

/// Consume any byte in `[arg_a, arg_b]`, then continue at `arg_c`.
pub const PIKE_BYTE: u8 = 0;
/// Continue at each of `arg_b` targets starting at offset `arg_a` in
/// [`PikeTables::splits`], in priority order, without consuming a byte.
/// `arg_c` is zero for an ordinary split; otherwise it is one plus the exit
/// state an unbounded loop takes when its body makes no progress.
pub const PIKE_SPLIT: u8 = 1;
/// Continue at `arg_b` if the zero-width condition named by `arg_a` holds.
pub const PIKE_LOOK: u8 = 2;
/// The pattern has matched.
pub const PIKE_MATCH: u8 = 3;
/// Record this position into capture slot `arg_a`, then continue at `arg_b`.
///
/// Present only in a program the compiler built in its tagged form (see
/// `regexity_macros_impl::dfa::pike::compile_tagged`); a capture-erased
/// program contains none. [`find_span`] treats it as a plain epsilon to
/// `arg_b` so that one loop can walk either form; [`find_span_captures`] is
/// the loop that acts on it.
pub const PIKE_SAVE: u8 = 4;
/// An ordinary split whose targets are all byte states, indexed by the next
/// byte. `arg_a` points to 257 absolute offsets in [`PikeTables::splits`];
/// adjacent offsets select the ordered targets for each byte. At end of input
/// it has no targets. `arg_b` and `arg_c` are zero.
pub const PIKE_BYTE_SPLIT: u8 = 5;
const PIKE_REPLAY: u32 = 1 << 31;

/// `\A` -- the very start of the haystack.
pub const LOOK_START: u8 = 0;
/// `\z` -- the very end.
pub const LOOK_END: u8 = 1;
/// `^` in multiline mode.
pub const LOOK_START_LINE: u8 = 2;
/// `$` in multiline mode.
pub const LOOK_END_LINE: u8 = 3;
/// `\b` -- the two sides differ in word-ness.
pub const LOOK_WORD_BOUNDARY: u8 = 4;
/// `\B` -- the two sides agree.
pub const LOOK_NOT_WORD_BOUNDARY: u8 = 5;
/// `\<` -- a word character follows and none precedes.
pub const LOOK_WORD_START: u8 = 6;
/// `\>` -- a word character precedes and none follows.
pub const LOOK_WORD_END: u8 = 7;
/// `^` in multiline CRLF mode.
pub const LOOK_START_LINE_CRLF: u8 = 8;
/// `$` in multiline CRLF mode.
pub const LOOK_END_LINE_CRLF: u8 = 9;
/// `^` with an encoded dialect terminator set.
pub const LOOK_START_LINE_ANY: u8 = 10;
/// `$` with an encoded dialect terminator set.
pub const LOOK_END_LINE_ANY: u8 = 11;
/// `\Z` with the configured terminator.
pub const LOOK_END_Z: u8 = 12;
/// `\Z` with an encoded dialect terminator set.
pub const LOOK_END_Z_ANY: u8 = 13;
/// `\b` using Rust/UTS#18 Unicode word semantics.
pub const LOOK_UNICODE_WORD_BOUNDARY: u8 = 14;
/// `\B` using Rust/UTS#18 Unicode word semantics.
pub const LOOK_NOT_UNICODE_WORD_BOUNDARY: u8 = 15;
/// `\b` using Python's Unicode word semantics.
pub const LOOK_WORD_BOUNDARY_PYTHON: u8 = 16;
/// `\B` using Python's Unicode word semantics.
pub const LOOK_NOT_PYTHON_WORD_BOUNDARY: u8 = 17;
/// `\b` using .NET's Unicode word semantics.
pub const LOOK_WORD_BOUNDARY_DOTNET: u8 = 18;
/// `\B` using .NET's Unicode word semantics.
pub const LOOK_NOT_DOTNET_WORD_BOUNDARY: u8 = 19;
/// `\b` using Java's boundary semantics.
pub const LOOK_WORD_BOUNDARY_JAVA: u8 = 20;
/// `\B` using Java's boundary semantics.
pub const LOOK_NOT_JAVA_WORD_BOUNDARY: u8 = 21;
/// `\<` using Rust/UTS#18 Unicode word semantics.
pub const LOOK_UNICODE_WORD_START: u8 = 22;
/// `\>` using Rust/UTS#18 Unicode word semantics.
pub const LOOK_UNICODE_WORD_END: u8 = 23;
/// Python 3.12 `\B` with ASCII words, excluding empty input.
pub const LOOK_NOT_PYTHON_ASCII_WORD_BOUNDARY: u8 = 24;

/// The flattened Thompson program the compiler emits, in either its
/// capture-erased or its tagged form.
///
/// Every instruction is `(tag, arg_a, arg_b, arg_c)`, whose meaning depends on
/// `tag` (one of the `PIKE_*` constants); see them for what each argument
/// means. All four are parallel arrays rather than a struct-per-instruction
/// `Vec` so that the compiler can emit them as four packed byte-string
/// literals -- one token each -- instead of one token per field per
/// instruction.
#[derive(Clone, Copy, Debug)]
pub struct PikeTables<'a> {
    /// One tag per instruction, indexed by program state id.
    pub tags: &'a [u8],
    /// First argument, meaning dependent on `tags[i]`.
    pub arg_a: &'a [u32],
    /// Second argument, meaning dependent on `tags[i]`.
    pub arg_b: &'a [u32],
    /// Third argument, meaning dependent on `tags[i]`. [`PIKE_BYTE`] stores
    /// its continuation; [`PIKE_SPLIT`] optionally stores one plus an
    /// unbounded loop's zero-progress exit.
    pub arg_c: &'a [u32],
    /// The flattened target lists every [`PIKE_SPLIT`] instruction slices
    /// into, addressed by `(arg_a, arg_b)` as `(offset, length)`, and the
    /// byte-indexed offsets and targets used by [`PIKE_BYTE_SPLIT`].
    pub splits: &'a [u32],
    /// The program's single entry state. The program is anchored; see the
    /// module docs for how an unanchored search is built on top of it.
    pub start: u32,
    /// The byte that terminates a line for `^`/`$` in multiline mode.
    pub terminator: u8,
    /// Whether the haystack this program is run over is a `str` rather than a
    /// byte slice.
    ///
    /// The compiler knows which of the two a matcher was generated for and
    /// packs the answer here (see
    /// `regexity_macros_impl::emit::nfa::emit_pike_tables`), because the
    /// *loop*, not the program, is what decides where an unanchored search may
    /// begin: an anchored program has no self-restarting prefix to encode the
    /// rule in, the way the DFA tier's `(?s:.)*?` prefix does by construction.
    /// With this set, [`find_span`] and [`find_span_captures`] inject a fresh
    /// thread only at UTF-8 character boundaries, so no reported span can begin
    /// inside a multi-byte character and `Match::as_str` cannot be handed an
    /// unsliceable range. `a|(?-u:\B)` on `a\u{e9}` is the witness: the `\B`
    /// branch holds between the two bytes of `é`, and a seed there would report
    /// an empty match at an interior offset.
    pub utf8: bool,
}

/// May an unanchored search inject a fresh thread at `pos`?
///
/// In byte mode every position is a legal start. Over a `str` only character
/// boundaries are, and a boundary is exactly a position that is not a UTF-8
/// continuation byte (`0b10xxxxxx`); the end of the haystack is one too. The
/// test is written on the byte rather than by decoding forward so that it is
/// still total -- and still terminating -- on a haystack that is not valid
/// UTF-8, which only a caller that lied about the mode can produce.
#[inline]
fn starts_here(utf8: bool, haystack: &[u8], pos: usize) -> bool {
    !utf8 || haystack.get(pos).is_none_or(|&b| (b & 0xC0) != 0x80)
}

#[inline]
fn byte_split_targets<'a>(prog: &PikeTables<'a>, state: usize, byte: Option<u8>) -> &'a [u32] {
    let Some(byte) = byte else {
        return &[];
    };
    let index = prog.arg_a[state] as usize + usize::from(byte);
    let begin = prog.splits[index] as usize;
    let end = prog.splits[index + 1] as usize;
    &prog.splits[begin..end]
}

/// Prove an absolute-start assertion along a deterministic epsilon prefix.
#[inline]
pub(super) fn starts_at_zero(prog: &PikeTables<'_>) -> bool {
    let mut state = prog.start as usize;
    for _ in 0..prog.tags.len() {
        match prog.tags[state] {
            PIKE_SAVE => state = prog.arg_b[state] as usize,
            PIKE_LOOK if prog.arg_a[state] == u32::from(LOOK_START) => return true,
            PIKE_LOOK => state = prog.arg_b[state] as usize,
            _ => return false,
        }
    }
    false
}

/// Is `b` a word byte under the ASCII rule?
///
/// The only rule a byte automaton can apply; see
/// `regexity_macros_impl::dfa::pike::PikeProgram::quit_non_ascii` for who is
/// responsible for declining a pattern that needs more than this.
#[inline]
fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Does the zero-width condition `look` hold at `pos` in `haystack`?
#[inline]
fn look_holds(encoded: u32, terminator: u8, utf8: bool, haystack: &[u8], pos: usize) -> bool {
    let look = encoded as u8;
    let payload = encoded >> 8;
    if look == LOOK_NOT_PYTHON_ASCII_WORD_BOUNDARY {
        return !haystack.is_empty() && !super::unicode::is_boundary_ascii(haystack, pos);
    }
    if look >= LOOK_START_LINE_CRLF {
        if utf8 {
            match look {
                LOOK_UNICODE_WORD_BOUNDARY => return super::unicode::is_boundary(haystack, pos),
                LOOK_NOT_UNICODE_WORD_BOUNDARY => {
                    return !super::unicode::is_boundary(haystack, pos);
                }
                LOOK_WORD_BOUNDARY_PYTHON => {
                    return super::unicode::is_boundary_python(haystack, pos);
                }
                LOOK_NOT_PYTHON_WORD_BOUNDARY => {
                    return !haystack.is_empty()
                        && !super::unicode::is_boundary_python(haystack, pos);
                }
                LOOK_WORD_BOUNDARY_DOTNET => {
                    return super::unicode::is_boundary_dotnet(haystack, pos);
                }
                LOOK_NOT_DOTNET_WORD_BOUNDARY => {
                    return !super::unicode::is_boundary_dotnet(haystack, pos);
                }
                LOOK_WORD_BOUNDARY_JAVA => {
                    return super::unicode::is_boundary_java(haystack, pos);
                }
                LOOK_NOT_JAVA_WORD_BOUNDARY => {
                    return !super::unicode::is_boundary_java(haystack, pos);
                }
                LOOK_UNICODE_WORD_START => return super::unicode::is_word_start(haystack, pos),
                LOOK_UNICODE_WORD_END => return super::unicode::is_word_end(haystack, pos),
                _ => {}
            }
        }
        return positional_look_holds(look, payload, terminator, utf8, haystack, pos, false);
    }
    let prev = if pos == 0 {
        None
    } else {
        Some(haystack[pos - 1])
    };
    let next = haystack.get(pos).copied();
    look_holds_between(look, terminator, prev, next)
}

/// [`look_holds`], for a program walked right to left over `haystack`.
///
/// The mirrored program a reverse search runs (see
/// `regexity_macros_impl::dfa::reverse`) is built to be read over the
/// *reversed* haystack, and `crate::reduce::mirror` has already swapped
/// `\A`/`\z` and the two word-edge assertions to suit. So nothing here
/// re-swaps a condition: the only change is which physical byte plays the
/// "preceding" role. In the reversed stream that is the byte to the right of
/// `pos`, exactly as `super::dfa::find_start` selects its start-state context
/// from `haystack[end]`.
#[inline]
fn look_holds_reverse(
    encoded: u32,
    terminator: u8,
    utf8: bool,
    haystack: &[u8],
    pos: usize,
) -> bool {
    let look = encoded as u8;
    let payload = encoded >> 8;
    if look == LOOK_NOT_PYTHON_ASCII_WORD_BOUNDARY {
        return !haystack.is_empty() && !super::unicode::is_boundary_ascii(haystack, pos);
    }
    if look >= LOOK_START_LINE_CRLF {
        if utf8 {
            match look {
                LOOK_UNICODE_WORD_BOUNDARY => return super::unicode::is_boundary(haystack, pos),
                LOOK_NOT_UNICODE_WORD_BOUNDARY => {
                    return !super::unicode::is_boundary(haystack, pos);
                }
                LOOK_WORD_BOUNDARY_PYTHON => {
                    return super::unicode::is_boundary_python(haystack, pos);
                }
                LOOK_NOT_PYTHON_WORD_BOUNDARY => {
                    return !haystack.is_empty()
                        && !super::unicode::is_boundary_python(haystack, pos);
                }
                LOOK_WORD_BOUNDARY_DOTNET => {
                    return super::unicode::is_boundary_dotnet(haystack, pos);
                }
                LOOK_NOT_DOTNET_WORD_BOUNDARY => {
                    return !super::unicode::is_boundary_dotnet(haystack, pos);
                }
                LOOK_WORD_BOUNDARY_JAVA => {
                    return super::unicode::is_boundary_java(haystack, pos);
                }
                LOOK_NOT_JAVA_WORD_BOUNDARY => {
                    return !super::unicode::is_boundary_java(haystack, pos);
                }
                LOOK_UNICODE_WORD_START => return super::unicode::is_word_start(haystack, pos),
                LOOK_UNICODE_WORD_END => return super::unicode::is_word_end(haystack, pos),
                _ => {}
            }
        }
        return positional_look_holds(look, payload, terminator, utf8, haystack, pos, true);
    }
    let prev = haystack.get(pos).copied();
    let next = if pos == 0 {
        None
    } else {
        Some(haystack[pos - 1])
    };
    look_holds_between(look, terminator, prev, next)
}

#[inline]
fn positional_look_holds(
    look: u8,
    payload: u32,
    terminator: u8,
    utf8: bool,
    haystack: &[u8],
    pos: usize,
    reverse: bool,
) -> bool {
    let mask = payload as u8;
    let pair_crlf = payload & (1 << 8) != 0;
    let at_end = payload & (1 << 9) != 0;
    let bol_crlf = || {
        pos == 0
            || haystack[pos - 1] == b'\n'
            || (haystack[pos - 1] == b'\r' && (pos >= haystack.len() || haystack[pos] != b'\n'))
    };
    let eol_crlf = || {
        pos == haystack.len()
            || haystack[pos] == b'\r'
            || (haystack[pos] == b'\n' && (pos == 0 || haystack[pos - 1] != b'\r'))
    };
    let bol_any = || {
        (pos == 0 || prev_char(haystack, pos).is_some_and(|c| terminator_mask_contains(mask, c)))
            && (!pair_crlf || !in_crlf_pair(haystack, pos))
            && (at_end || pos != haystack.len())
    };
    let eol_any = || {
        (pos == haystack.len()
            || next_char(haystack, pos, utf8).is_some_and(|c| terminator_mask_contains(mask, c)))
            && (!pair_crlf || !in_crlf_pair(haystack, pos))
    };
    match (look, reverse) {
        (LOOK_START_LINE_CRLF, false) | (LOOK_END_LINE_CRLF, true) => bol_crlf(),
        (LOOK_END_LINE_CRLF, false) | (LOOK_START_LINE_CRLF, true) => eol_crlf(),
        // `mirror` cannot exchange the asymmetric Any variants without
        // dropping `at_end`, so reverse programs retain their source names.
        (LOOK_START_LINE_ANY, _) => bol_any(),
        (LOOK_END_LINE_ANY, _) => eol_any(),
        (LOOK_END_Z, _) => {
            pos == haystack.len() || (pos + 1 == haystack.len() && haystack[pos] == terminator)
        }
        (LOOK_END_Z_ANY, _) => is_end_z_any_mask(haystack, pos, mask, utf8),
        _ => false,
    }
}

#[inline]
fn terminator_mask_contains(mask: u8, c: char) -> bool {
    let bit = match c {
        '\n' => 1 << 0,
        '\r' => 1 << 1,
        '\u{85}' => 1 << 2,
        '\u{2028}' => 1 << 3,
        '\u{2029}' => 1 << 4,
        _ => return false,
    };
    mask & bit != 0
}

#[inline]
fn in_crlf_pair(bytes: &[u8], pos: usize) -> bool {
    pos > 0 && pos < bytes.len() && bytes[pos - 1] == b'\r' && bytes[pos] == b'\n'
}

#[inline]
fn next_char(bytes: &[u8], pos: usize, utf8: bool) -> Option<char> {
    if utf8 {
        super::anchor::next_char(bytes, pos)
    } else {
        // Byte-mode assertions historically reject an invalid remaining suffix.
        core::str::from_utf8(bytes.get(pos..)?).ok()?.chars().next()
    }
}

#[inline]
fn prev_char(bytes: &[u8], pos: usize) -> Option<char> {
    let start = pos.checked_sub(1)?;
    if bytes[start].is_ascii() {
        return Some(bytes[start] as char);
    }
    let floor = pos.saturating_sub(4);
    let mut lead = start;
    while bytes[lead] & 0b1100_0000 == 0b1000_0000 {
        if lead == floor {
            return None;
        }
        lead -= 1;
    }
    core::str::from_utf8(&bytes[lead..pos]).ok()?.chars().next()
}

#[inline]
fn is_end_z_any_mask(bytes: &[u8], pos: usize, mask: u8, utf8: bool) -> bool {
    if pos == bytes.len() {
        return true;
    }
    if terminator_mask_contains(mask, '\r') && in_crlf_pair(bytes, pos) {
        return false;
    }
    let Some(c) = next_char(bytes, pos, utf8) else {
        return false;
    };
    if !terminator_mask_contains(mask, c) {
        return false;
    }
    let rest = pos + c.len_utf8();
    rest == bytes.len() || (c == '\r' && bytes.get(rest..) == Some(b"\n"))
}

/// Does `look` hold between the bytes `prev` and `next`, either of which is
/// `None` at the corresponding end of the stream?
#[inline]
fn look_holds_between(look: u8, terminator: u8, prev: Option<u8>, next: Option<u8>) -> bool {
    let prev_is_word = prev.is_some_and(is_word_byte);
    let next_is_word = next.is_some_and(is_word_byte);
    match look {
        LOOK_START => prev.is_none(),
        LOOK_END => next.is_none(),
        LOOK_START_LINE => prev.is_none() || prev == Some(terminator),
        LOOK_END_LINE => next.is_none() || next == Some(terminator),
        LOOK_WORD_BOUNDARY => prev_is_word != next_is_word,
        LOOK_NOT_WORD_BOUNDARY => prev_is_word == next_is_word,
        LOOK_WORD_START => !prev_is_word && next_is_word,
        LOOK_WORD_END => prev_is_word && !next_is_word,
        // A well-formed program never emits another code; a corrupt one should
        // reject every position rather than accept on garbage.
        _ => false,
    }
}

/// Find the leftmost-first match at or after `at`, or `None` if the haystack
/// has none.
///
/// This is the whole search: unlike the DFA tier's separate forward and
/// reverse passes, a thread's start offset is tracked as it runs, so one pass
/// finds both ends of the span. Bounded: the active-thread list and its
/// membership stamps are sized once to the program's state count and never
/// grow, so this is `O((haystack.len() - at) × prog.tags.len())` time and
/// `O(prog.tags.len())` additional memory, regardless of the haystack.
///
/// Returns `None` if `at` is past the end of `haystack`.
#[must_use]
pub fn find_span(prog: &PikeTables<'_>, haystack: &[u8], at: usize) -> Option<(usize, usize)> {
    find_span_impl::<false, false>(prog, &[], &[], haystack, at)
}

/// [`find_span`] for tables containing [`PIKE_BYTE_SPLIT`] instructions.
#[must_use]
pub fn find_span_indexed(
    prog: &PikeTables<'_>,
    haystack: &[u8],
    at: usize,
) -> Option<(usize, usize)> {
    find_span_impl::<false, true>(prog, &[], &[], haystack, at)
}

/// [`find_span`] with expression-static epsilon closures supplied by codegen.
///
/// `closure_offsets` has `prog.tags.len() + 1` entries indexing
/// `closure_states`. Each closure is an ordered sequence of byte-state ids;
/// `u32::MAX` marks a reachable match.
#[must_use]
pub fn find_span_static(
    prog: &PikeTables<'_>,
    closure_offsets: &[u32],
    closure_states: &[u32],
    haystack: &[u8],
    at: usize,
) -> Option<(usize, usize)> {
    assert!(
        closure_offsets.len() == prog.tags.len() + 1,
        "static Pike closure offsets have the wrong length"
    );
    find_span_impl::<true, false>(prog, closure_offsets, closure_states, haystack, at)
}

fn find_span_impl<const STATIC_CLOSURE: bool, const INDEXED: bool>(
    prog: &PikeTables<'_>,
    closure_offsets: &[u32],
    closure_states: &[u32],
    haystack: &[u8],
    at: usize,
) -> Option<(usize, usize)> {
    if at > haystack.len() {
        return None;
    }
    let n = prog.tags.len();
    if n == 0 {
        return None;
    }
    if starts_at_zero(prog) {
        if at != 0 {
            return None;
        }
        find_span_walk::<STATIC_CLOSURE, true, INDEXED>(
            prog,
            closure_offsets,
            closure_states,
            haystack,
            at,
        )
    } else {
        find_span_walk::<STATIC_CLOSURE, false, INDEXED>(
            prog,
            closure_offsets,
            closure_states,
            haystack,
            at,
        )
    }
}

// Expand the same walk over owned search buffers or borrowed Count buffers.
// Ordinary searches retain their allocation and epoch code.
macro_rules! span_walk {
    ($prog:ident, $closure_offsets:ident, $closure_states:ident, $haystack:ident,
     $at:ident, $visited:ident, $epoch:ident, $seeds:ident, $next_seeds:ident,
     $stack:ident, $increment:block, $static_closure:expr, $single_start:expr,
     $indexed:expr) => {{
    let mut best: Option<(usize, usize)> = None;

    let mut pos = $at;
    loop {
        // A fresh thread at the lowest priority there is -- lower than every
        // thread already carried forward -- unless a match already dominates
        // it. Once `best` is set, a start at this or a later position can
        // never win: leftmost-first prefers the earlier one unconditionally.
        // Over a `str` a position interior to a character is not a legal
        // start at all; see [`PikeTables::utf8`].
        if best.is_none() && (!$single_start || pos == $at) && starts_here($prog.utf8, $haystack, pos) {
            $seeds.push(($prog.start, pos));
        }
        if $seeds.is_empty() {
            // Nothing is live here. Either a match already dominates every
            // later start and no carried thread survived to this position
            // (the original reason this loop ends), or this position is
            // interior to a character and so was offered no seed -- in which
            // case the search resumes at the next byte rather than ending,
            // since a later boundary may still start a match. A single-start
            // search cannot retry once its carried threads die.
            if $single_start || best.is_some() || pos >= $haystack.len() {
                break;
            }
            pos += 1;
            continue;
        }

        $increment
        // A later match retains these higher-priority byte continuations.
        let byte = $haystack.get(pos).copied();
        if $static_closure {
            let mut matched = false;
            for &(seed, start) in $seeds.iter() {
                let begin = $closure_offsets[seed as usize] as usize;
                let end = $closure_offsets[seed as usize + 1] as usize;
                for &state in &$closure_states[begin..end] {
                    if state == u32::MAX {
                        best = Some((start, pos));
                        matched = true;
                        break;
                    }
                    let idx = state as usize;
                    if $visited[idx] != $epoch {
                        $visited[idx] = $epoch;
                        if let Some(byte) = byte
                            && $prog.arg_a[idx] as u8 <= byte
                            && byte <= $prog.arg_b[idx] as u8
                        {
                            $next_seeds.push(($prog.arg_c[idx], start));
                        }
                    }
                }
                if matched {
                    break;
                }
            }
            $seeds.clear();
        } else {
            $stack.clear();
            if !$indexed {
                // Pushed in reverse so they pop in priority order, exactly as
                // `regexity_macros_impl::dfa::determinize::Determinizer::closure`
                // does for the same reason.
                $stack.extend($seeds.iter().rev().copied());
                $seeds.clear();
            }
            let mut seed_index = 0;
            'closure: loop {
                let (mut state, start) = if let Some(thread) = $stack.pop() {
                    thread
                } else if $indexed {
                    // Pending seeds are lower priority than every descendant
                    // of the current seed, so finish its DFS before advancing.
                    let Some(&thread) = $seeds.get(seed_index) else {
                        break;
                    };
                    seed_index += 1;
                    thread
                } else {
                    break;
                };
                loop {
                    let idx = state as usize;
                    if $visited[idx] == $epoch {
                        break;
                    }
                    $visited[idx] = $epoch;
                    if $indexed && $prog.tags[idx] == PIKE_BYTE_SPLIT {
                        // Indexed targets already match this byte. Consume them in
                        // priority order without another stack round trip.
                        for &target in byte_split_targets($prog, idx, byte) {
                            let target = target as usize;
                            if $visited[target] != $epoch {
                                $visited[target] = $epoch;
                                $next_seeds.push(($prog.arg_c[target], start));
                            }
                        }
                        break;
                    }
                    match $prog.tags[idx] {
                        PIKE_BYTE => {
                            if let Some(byte) = byte
                                && $prog.arg_a[idx] as u8 <= byte
                                && byte <= $prog.arg_b[idx] as u8
                            {
                                $next_seeds.push(($prog.arg_c[idx], start));
                            }
                            break;
                        }
                        PIKE_SPLIT => {
                            let off = $prog.arg_a[idx] as usize;
                            let len = $prog.arg_b[idx] as usize;
                            let Some((&first, rest)) = $prog.splits[off..off + len].split_first() else {
                                break;
                            };
                            for &target in rest.iter().rev() {
                                let idx = target as usize;
                                if $prog.tags[idx] == PIKE_BYTE
                                    && !byte.is_some_and(|byte| {
                                        $prog.arg_a[idx] as u8 <= byte && byte <= $prog.arg_b[idx] as u8
                                    })
                                {
                                    continue;
                                }
                                $stack.push((target, start));
                            }
                            // The first branch is next in DFS order; only its
                            // lower-priority siblings need an explicit frame.
                            state = first;
                        }
                        PIKE_LOOK => {
                            if !look_holds($prog.arg_a[idx], $prog.terminator, $prog.utf8, $haystack, pos) {
                                break;
                            }
                            state = $prog.arg_b[idx];
                        }
                        PIKE_SAVE => state = $prog.arg_b[idx],
                        _ => {
                            // `PIKE_MATCH` beats every alternative still pending.
                            best = Some((start, pos));
                            $stack.clear();
                            break 'closure;
                        }
                    }
                }
            }
            if $indexed {
                $seeds.clear();
            }
        }

        if pos >= $haystack.len() {
            break;
        }
        core::mem::swap(&mut $seeds, &mut $next_seeds);
        $next_seeds.clear();
        pos += 1;
    }
    best
    }};
}

fn find_span_walk<const STATIC_CLOSURE: bool, const ANCHORED: bool, const INDEXED: bool>(
    prog: &PikeTables<'_>,
    closure_offsets: &[u32],
    closure_states: &[u32],
    haystack: &[u8],
    at: usize,
) -> Option<(usize, usize)> {
    let n = prog.tags.len();
    let mut visited = vec![0u32; n];
    let mut epoch = 0u32;
    let mut seeds: Vec<(u32, usize)> = Vec::with_capacity(n);
    let mut next_seeds: Vec<(u32, usize)> = Vec::with_capacity(n);
    let mut stack: Vec<(u32, usize)> = Vec::with_capacity(n);
    span_walk!(
        prog,
        closure_offsets,
        closure_states,
        haystack,
        at,
        visited,
        epoch,
        seeds,
        next_seeds,
        stack,
        {
            epoch += 1;
        },
        STATIC_CLOSURE,
        ANCHORED,
        INDEXED
    )
}

pub(super) struct SpanWorkspace {
    // Stamps identify closure generations, not states; program width is unrestricted.
    visited: Vec<u16>,
    epoch: u16,
    seeds: Vec<(u32, usize)>,
    next_seeds: Vec<(u32, usize)>,
    stack: Vec<(u32, usize)>,
}

impl SpanWorkspace {
    pub(super) fn new(n: usize) -> Self {
        Self {
            visited: vec![0; n],
            epoch: 0,
            seeds: Vec::with_capacity(n),
            next_seeds: Vec::with_capacity(n),
            stack: Vec::with_capacity(n),
        }
    }

    // SINGLE_START seeds only at `at`, without changing the assertion context.
    pub(super) fn find<const SINGLE_START: bool>(
        &mut self,
        prog: &PikeTables<'_>,
        haystack: &[u8],
        at: usize,
    ) -> Option<(usize, usize)> {
        let closure_offsets: &[u32] = &[];
        let closure_states: &[u32] = &[];
        let visited = &mut self.visited;
        let mut epoch = self.epoch;
        let mut seeds = &mut self.seeds;
        let mut next_seeds = &mut self.next_seeds;
        let stack = &mut self.stack;
        seeds.clear();
        next_seeds.clear();
        stack.clear();
        let span = span_walk!(
            prog,
            closure_offsets,
            closure_states,
            haystack,
            at,
            visited,
            epoch,
            seeds,
            next_seeds,
            stack,
            {
                if epoch == u16::MAX {
                    visited.fill(0);
                    epoch = 1;
                } else {
                    epoch += 1;
                }
            },
            false,
            SINGLE_START,
            true
        );
        self.epoch = epoch;
        span
    }
}

/// One frame of the explicit epsilon-closure walk [`find_span_captures`] runs.
///
/// The capture-erased closure in [`find_span`] can push bare state ids,
/// because nothing it carries has to be undone. A tagged walk does: a `Save`
/// applies to the sub-tree below it and to nothing else, so leaving that
/// sub-tree has to put the slot back. Making the undo a *frame* rather than a
/// recursive call is what keeps closure depth a property of the program (it
/// is bounded by twice the state count, since every state is visited once and
/// contributes at most one restore) instead of of the call stack.
#[derive(Clone, Copy)]
enum Frame {
    /// Walk this program state.
    Visit(u32),
    /// Re-walk a zero-progress loop exit with the capture history produced by
    /// the final empty iteration.
    Revisit(u32),
    /// Put this slot back to the value it held before the `Save` that pushed
    /// this frame.
    Restore(u32, Option<usize>),
    /// Apply a byte, assertion, save, or match action reached by a static
    /// split-only closure segment.
    Action(u32),
}

/// An ordered list of threads: one program state each, beside a flat arena
/// holding every thread's capture slots `width` entries apart.
///
/// A `Vec<Vec<_>>` would allocate once per thread; this allocates twice per
/// list, and both allocations are sized once to the program and never grow,
/// which is what makes the tagged walk's `O(states × slots)` memory bound a
/// fact about the type rather than a property of how it is used.
struct Threads {
    states: Vec<u32>,
    slots: Vec<Option<usize>>,
    width: usize,
}

impl Threads {
    fn new(states: usize, width: usize) -> Self {
        Self {
            states: Vec::with_capacity(states),
            slots: Vec::with_capacity(states * width),
            width,
        }
    }

    fn clear(&mut self) {
        self.states.clear();
        self.slots.clear();
    }

    fn is_empty(&self) -> bool {
        self.states.is_empty()
    }

    fn push(&mut self, state: u32, slots: &[Option<usize>]) {
        self.states.push(state);
        self.slots.extend_from_slice(slots);
    }

    fn replace_or_push(&mut self, state: u32, slots: &[Option<usize>]) {
        if let Some(index) = self.states.iter().position(|&existing| existing == state) {
            let start = index * self.width;
            self.slots[start..start + self.width].copy_from_slice(slots);
        } else {
            self.push(state, slots);
        }
    }

    /// A fresh thread whose only recorded position is the match start it
    /// begins at, in slot `0`.
    #[inline(always)]
    fn push_seed(&mut self, state: u32, pos: usize) {
        self.states.push(state);
        let base = self.slots.len();
        self.slots.resize(base + self.width, None);
        self.slots[base] = Some(pos);
    }

    fn slots_at(&self, i: usize) -> &[Option<usize>] {
        &self.slots[i * self.width..(i + 1) * self.width]
    }
}

/// The state of one tagged epsilon closure, reused across positions.
struct Closure {
    /// One stamp per program state; equal to the current epoch once the state
    /// has been added to this position's closure.
    visited: Vec<u32>,
    /// Separate stamps for the single zero-progress exit re-walk.
    revisited: Vec<u32>,
    epoch: u32,
    /// The `Visit`/`Restore` frames still to process.
    stack: Vec<Frame>,
    /// The slot values along the path currently being walked.
    work: Vec<Option<usize>>,
}

/// What one seed's closure ended in.
enum Closed {
    /// Every reachable byte-consuming state was collected; keep going.
    Exhausted,
    /// A `Match` was reached, at the position and with the slots recorded in
    /// `best`/`slots` by the caller. Everything of lower priority is
    /// discarded, which means the rest of this seed *and* every seed after it.
    Matched,
}

/// Epsilon-close `seed` at `pos`, appending matching byte-consuming states to
/// `next` with the capture history the path to each carried.
/// Inlining keeps scratch-state accesses visible to each specialized walk.
#[inline(always)]
fn close_tagged<const INDEXED: bool>(
    prog: &PikeTables<'_>,
    haystack: &[u8],
    pos: usize,
    seed: u32,
    c: &mut Closure,
    next: &mut Threads,
) -> Closed {
    let byte = haystack.get(pos).copied();
    c.stack.clear();
    c.stack.push(Frame::Visit(seed));
    while let Some(frame) = c.stack.pop() {
        let (state, revisit) = match frame {
            Frame::Restore(slot, previous) => {
                c.work[slot as usize] = previous;
                continue;
            }

            Frame::Visit(state) => (state, false),
            Frame::Revisit(state) => (state, true),
            Frame::Action(_) => unreachable!("dynamic closures do not use static actions"),
        };
        let idx = state as usize;
        let stamps = if revisit {
            &mut c.revisited
        } else {
            &mut c.visited
        };
        if stamps[idx] == c.epoch {
            if !revisit && prog.arg_c[idx] & PIKE_REPLAY != 0 {
                c.stack.push(Frame::Revisit(state));
            } else if !revisit && prog.tags[idx] == PIKE_SPLIT && prog.arg_c[idx] != 0 {
                c.stack.push(Frame::Visit(prog.arg_c[idx] - 1));
            }
            continue;
        }
        stamps[idx] = c.epoch;
        if INDEXED && prog.tags[idx] == PIKE_BYTE_SPLIT {
            // The index contains only byte states matching this byte, in
            // priority order. None writes captures or expands a closure.
            for &target in byte_split_targets(prog, idx, byte) {
                let target_idx = target as usize;
                if stamps[target_idx] == c.epoch {
                    continue;
                }
                stamps[target_idx] = c.epoch;
                if revisit {
                    next.replace_or_push(target, &c.work);
                } else {
                    next.push(target, &c.work);
                }
            }
            continue;
        }
        match prog.tags[idx] {
            PIKE_BYTE => {
                if byte.is_some_and(|byte| {
                    prog.arg_a[idx] as u8 <= byte && byte <= prog.arg_b[idx] as u8
                }) {
                    if revisit {
                        next.replace_or_push(state, &c.work);
                    } else {
                        next.push(state, &c.work);
                    }
                }
            }
            PIKE_SPLIT => {
                if revisit && prog.arg_c[idx] != 0 && prog.arg_c[idx] & PIKE_REPLAY == 0 {
                    c.stack.push(Frame::Revisit(prog.arg_c[idx] - 1));
                    continue;
                }
                let off = prog.arg_a[idx] as usize;
                let len = prog.arg_b[idx] as usize;
                for &target in prog.splits[off..off + len].iter().rev() {
                    c.stack.push(if revisit {
                        Frame::Revisit(target)
                    } else {
                        Frame::Visit(target)
                    });
                }
            }
            PIKE_LOOK => {
                if look_holds(prog.arg_a[idx], prog.terminator, prog.utf8, haystack, pos) {
                    c.stack.push(if revisit {
                        Frame::Revisit(prog.arg_b[idx])
                    } else {
                        Frame::Visit(prog.arg_b[idx])
                    });
                }
            }
            PIKE_SAVE => {
                let slot = prog.arg_a[idx];
                // The restore frame is pushed *first* so it pops last: every
                // frame the sub-tree below `next` pushes lands above it, so
                // the slot is put back exactly when that sub-tree is finished
                // with.
                c.stack.push(Frame::Restore(slot, c.work[slot as usize]));
                c.work[slot as usize] = Some(pos);
                c.stack.push(if revisit {
                    Frame::Revisit(prog.arg_b[idx])
                } else {
                    Frame::Visit(prog.arg_b[idx])
                });
            }
            // `PIKE_MATCH`, with `find_span`'s truncation rule.
            _ => return Closed::Matched,
        }
    }
    Closed::Exhausted
}

#[inline(always)]
fn close_tagged_static(
    prog: &PikeTables<'_>,
    closure_offsets: &[u32],
    closure_states: &[u32],
    haystack: &[u8],
    pos: usize,
    seed: u32,
    c: &mut Closure,
    next: &mut Threads,
) -> Closed {
    let byte = haystack.get(pos).copied();
    c.stack.clear();
    c.stack.push(Frame::Visit(seed));
    while let Some(frame) = c.stack.pop() {
        let state = match frame {
            Frame::Restore(slot, previous) => {
                c.work[slot as usize] = previous;
                continue;
            }
            Frame::Visit(state) => {
                let begin = closure_offsets[state as usize] as usize;
                let end = closure_offsets[state as usize + 1] as usize;
                c.stack.extend(
                    closure_states[begin..end]
                        .iter()
                        .rev()
                        .map(|&state| Frame::Action(state)),
                );
                continue;
            }
            Frame::Action(state) => state,
            Frame::Revisit(_) => unreachable!("static closures exclude replay programs"),
        };
        let idx = state as usize;
        if c.visited[idx] == c.epoch {
            continue;
        }
        c.visited[idx] = c.epoch;
        match prog.tags[idx] {
            PIKE_BYTE => {
                if byte.is_some_and(|byte| {
                    prog.arg_a[idx] as u8 <= byte && byte <= prog.arg_b[idx] as u8
                }) {
                    next.push(state, &c.work);
                }
            }
            PIKE_LOOK => {
                if look_holds(prog.arg_a[idx], prog.terminator, prog.utf8, haystack, pos) {
                    c.stack.push(Frame::Visit(prog.arg_b[idx]));
                }
            }
            PIKE_SAVE => {
                let slot = prog.arg_a[idx];
                c.stack.push(Frame::Restore(slot, c.work[slot as usize]));
                c.work[slot as usize] = Some(pos);
                c.stack.push(Frame::Visit(prog.arg_b[idx]));
            }
            PIKE_MATCH => return Closed::Matched,
            PIKE_SPLIT | PIKE_BYTE_SPLIT => unreachable!("static closure segment ended at a split"),
            _ => unreachable!("invalid Pike instruction"),
        }
    }
    Closed::Exhausted
}

/// Find the leftmost-first match at or after `at`, publishing capture groups
/// into `slots`.
///
/// `slots` must be `2 * (group_count + 1)` long for the tagged program's own
/// group count: slot `0`/`1` are the whole match's start/end and slot `2 * g`
/// / `2 * g + 1` are group `g`'s. It is overwritten in full, so a caller need
/// not reset it. A group that did not participate is left `None`.
///
/// # Only the histories leftmost-first can report
///
/// Two threads that reach the *same* program state at the same position are
/// indistinguishable to everything downstream of that state, so only the
/// higher-priority one's capture history can ever surface -- the lower one
/// would have to out-rank it later, and priority order is fixed. The epoch
/// stamp that already deduplicates states therefore does the whole job: at
/// most one slot vector is kept per state per position, and memory is
/// `O(states × slots)` rather than one vector per live path. This is the
/// "preserves only the histories required by leftmost-first semantics" bound
/// P8 asks for, and it is the reason a tagged walk stays bounded rather than
/// becoming a backtracker with extra steps.
///
/// # Panics
///
/// If `at` is past the end of `haystack`, or if `slots` is shorter than the
/// two whole-match slots every program has.
#[must_use]
pub fn find_span_captures(
    prog: &PikeTables<'_>,
    haystack: &[u8],
    at: usize,
    slots: &mut [Option<usize>],
) -> Option<(usize, usize)> {
    find_span_captures_impl::<false>(prog, &[], &[], haystack, at, slots)
}

/// [`find_span_captures`] for tables containing [`PIKE_BYTE_SPLIT`] instructions.
#[must_use]
pub fn find_span_captures_indexed(
    prog: &PikeTables<'_>,
    haystack: &[u8],
    at: usize,
    slots: &mut [Option<usize>],
) -> Option<(usize, usize)> {
    find_span_captures_impl::<true>(prog, &[], &[], haystack, at, slots)
}

/// [`find_span_captures`] with split-only closure segments supplied by
/// codegen. Save and assertion actions remain dynamic and ordered.
#[must_use]
pub fn find_span_captures_static(
    prog: &PikeTables<'_>,
    closure_offsets: &[u32],
    closure_states: &[u32],
    haystack: &[u8],
    at: usize,
    slots: &mut [Option<usize>],
) -> Option<(usize, usize)> {
    assert!(
        closure_offsets.len() == prog.tags.len() + 1,
        "static Pike closure offsets have the wrong length"
    );
    find_span_captures_impl::<false>(prog, closure_offsets, closure_states, haystack, at, slots)
}

fn find_span_captures_impl<const INDEXED: bool>(
    prog: &PikeTables<'_>,
    closure_offsets: &[u32],
    closure_states: &[u32],
    haystack: &[u8],
    at: usize,
    slots: &mut [Option<usize>],
) -> Option<(usize, usize)> {
    assert!(
        at <= haystack.len(),
        "search start past the end of the haystack"
    );
    assert!(
        slots.len() >= 2,
        "a tagged pike search needs at least the two whole-match slots"
    );
    let n = prog.tags.len();
    if n == 0 {
        return None;
    }
    slots.fill(None);
    if starts_at_zero(prog) {
        if at != 0 {
            return None;
        }
        find_span_captures_walk::<true, INDEXED>(
            prog,
            closure_offsets,
            closure_states,
            haystack,
            at,
            slots,
        )
    } else {
        find_span_captures_walk::<false, INDEXED>(
            prog,
            closure_offsets,
            closure_states,
            haystack,
            at,
            slots,
        )
    }
}

fn find_span_captures_walk<const ANCHORED: bool, const INDEXED: bool>(
    prog: &PikeTables<'_>,
    closure_offsets: &[u32],
    closure_states: &[u32],
    haystack: &[u8],
    at: usize,
    slots: &mut [Option<usize>],
) -> Option<(usize, usize)> {
    let n = prog.tags.len();
    let width = slots.len();
    let mut c = Closure {
        visited: vec![0u32; n],
        revisited: vec![0u32; n],
        epoch: 0,
        stack: Vec::with_capacity(2 * n + closure_states.len()),
        work: vec![None; width],
    };
    let mut seeds = Threads::new(n, width);
    let mut closed = Threads::new(n, width);
    let mut best: Option<(usize, usize)> = None;

    let mut pos = at;
    loop {
        // A fresh thread at the lowest priority there is, unless a match
        // already dominates it -- the identical rule `find_span` states, with
        // the start position written into slot `0` rather than carried beside
        // the state, and the identical `str` boundary restriction on where a
        // seed may be injected at all.
        if best.is_none() && (!ANCHORED || pos == 0) && starts_here(prog.utf8, haystack, pos) {
            seeds.push_seed(prog.start, pos);
        }
        if seeds.is_empty() {
            if ANCHORED || best.is_some() || pos >= haystack.len() {
                break;
            }
            pos += 1;
            continue;
        }

        c.epoch += 1;
        closed.clear();
        for i in 0..seeds.states.len() {
            c.work.copy_from_slice(seeds.slots_at(i));
            let result = if closure_offsets.is_empty() {
                close_tagged::<INDEXED>(prog, haystack, pos, seeds.states[i], &mut c, &mut closed)
            } else {
                close_tagged_static(
                    prog,
                    closure_offsets,
                    closure_states,
                    haystack,
                    pos,
                    seeds.states[i],
                    &mut c,
                    &mut closed,
                )
            };
            if matches!(result, Closed::Matched) {
                // Leftmost-first: everything of lower priority is discarded,
                // which here means the rest of this seed's closure and every
                // seed after it, since the seeds are themselves in priority
                // order.
                c.work[1] = Some(pos);
                slots.copy_from_slice(&c.work);
                best = Some((c.work[0].unwrap_or(at), pos));
                break;
            }
        }
        seeds.clear();

        if pos >= haystack.len() {
            break;
        }
        // Replay replaces histories by byte-state identity, so keep those keys
        // until the entire closure has finished before advancing in place.
        for state in &mut closed.states {
            *state = prog.arg_c[*state as usize];
        }
        core::mem::swap(&mut seeds, &mut closed);
        pos += 1;
    }
    best
}

/// Find where the match ending at `end` begins, searching no earlier than
/// `floor`, by walking the *mirrored* program right to left.
///
/// `prog` must be the reverse program
/// `regexity_macros_impl::dfa::reverse::compile` builds: anchored, mirrored
/// and byte-reversed. This is the Pike-VM counterpart of
/// `super::dfa::find_start` and `super::lazydfa::find_start`, and it answers
/// the same question they do, so a reverse candidate can pick whichever tier
/// its pattern affords without the driver around it changing.
///
/// # Longest, not leftmost-first
///
/// The forward passes stop caring about alternatives ranked below a match
/// they already found. This one must not: the *earliest* start is the
/// *longest* reverse match, so every alternative stays alive and the furthest
/// position a `Match` was reachable at is the answer. That asymmetry is the
/// same one `super::dfa`'s two tables bake in at compile time; here it is the
/// difference between recording `last` and truncating the stack.
///
/// Bounded exactly as [`find_span`] is: `O((end - floor) × prog.tags.len())`
/// time and `O(prog.tags.len())` memory, with no per-position restart.
///
/// # Panics
///
/// If `end` is past the end of `haystack`.
#[must_use]
pub fn find_start(
    prog: &PikeTables<'_>,
    haystack: &[u8],
    end: usize,
    floor: usize,
) -> Option<usize> {
    find_start_impl::<false>(prog, haystack, end, floor)
}

/// [`find_start`] for reverse tables containing [`PIKE_BYTE_SPLIT`] instructions.
#[must_use]
pub fn find_start_indexed(
    prog: &PikeTables<'_>,
    haystack: &[u8],
    end: usize,
    floor: usize,
) -> Option<usize> {
    find_start_impl::<true>(prog, haystack, end, floor)
}

fn find_start_impl<const INDEXED: bool>(
    prog: &PikeTables<'_>,
    haystack: &[u8],
    end: usize,
    floor: usize,
) -> Option<usize> {
    assert!(
        end <= haystack.len(),
        "reverse search end past the end of the haystack"
    );
    let n = prog.tags.len();
    if n == 0 || floor > end {
        return None;
    }
    let mut visited = vec![0u32; n];
    let mut epoch = 0u32;
    let mut seeds: Vec<u32> = Vec::with_capacity(n);
    let mut closed: Vec<u32> = Vec::with_capacity(n);
    let mut next_seeds: Vec<u32> = Vec::with_capacity(n);
    let mut stack: Vec<u32> = Vec::with_capacity(n);
    let mut last: Option<usize> = None;

    let mut pos = end;
    seeds.push(prog.start);
    loop {
        epoch += 1;
        closed.clear();
        stack.clear();
        stack.extend(seeds.iter().rev().copied());
        seeds.clear();
        while let Some(state) = stack.pop() {
            let idx = state as usize;
            if visited[idx] == epoch {
                continue;
            }
            visited[idx] = epoch;
            if INDEXED && prog.tags[idx] == PIKE_BYTE_SPLIT {
                let byte = pos.checked_sub(1).and_then(|at| haystack.get(at)).copied();
                for &target in byte_split_targets(prog, idx, byte).iter().rev() {
                    stack.push(target);
                }
                continue;
            }
            match prog.tags[idx] {
                PIKE_BYTE => closed.push(state),
                PIKE_SPLIT => {
                    let off = prog.arg_a[idx] as usize;
                    let len = prog.arg_b[idx] as usize;
                    for &target in prog.splits[off..off + len].iter().rev() {
                        stack.push(target);
                    }
                }
                PIKE_LOOK => {
                    if look_holds_reverse(
                        prog.arg_a[idx],
                        prog.terminator,
                        prog.utf8,
                        haystack,
                        pos,
                    ) {
                        stack.push(prog.arg_b[idx]);
                    }
                }
                PIKE_SAVE => stack.push(prog.arg_b[idx]),
                // `PIKE_MATCH`: record and keep going; see the docs above on
                // why nothing is discarded here.
                _ => last = Some(pos),
            }
        }
        // Read before the floor is honoured, exactly as `super::dfa::find_start`
        // reads its match flag first: the floor is the last position a match
        // may begin at, not one past it.
        if pos == 0 || pos == floor {
            return last;
        }
        let byte = haystack[pos - 1];
        for &state in &closed {
            let idx = state as usize;
            let lo = prog.arg_a[idx] as u8;
            let hi = prog.arg_b[idx] as u8;
            if lo <= byte && byte <= hi {
                next_seeds.push(prog.arg_c[idx]);
            }
        }
        core::mem::swap(&mut seeds, &mut next_seeds);
        next_seeds.clear();
        if seeds.is_empty() {
            return last;
        }
        pos -= 1;
    }
}

/// Decode `N` `u32`s from the little-endian bytes the compiler emitted.
///
/// See [`super::dfa::decode_u16s`] for why the table crosses the proc-macro
/// bridge as a byte string rather than as individual integer literals; the
/// reasoning is identical here.
///
/// # Panics
///
/// If `bytes` is not exactly `4 * N` long, which only a defect in the emitter
/// could produce.
#[must_use]
pub const fn decode_u32s<const N: usize>(bytes: &[u8]) -> [u32; N] {
    assert!(bytes.len() == N * 4, "pike table has the wrong length");
    let mut out = [0u32; N];
    let mut i = 0;
    while i < N {
        out[i] = u32::from_le_bytes([
            bytes[i * 4],
            bytes[i * 4 + 1],
            bytes[i * 4 + 2],
            bytes[i * 4 + 3],
        ]);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{
        LOOK_END, LOOK_NOT_WORD_BOUNDARY, LOOK_START, LOOK_START_LINE, PIKE_BYTE, PIKE_LOOK,
        PIKE_MATCH, PIKE_SAVE, PIKE_SPLIT, PikeTables, decode_u32s, find_span, find_span_captures,
        find_span_static, find_start, starts_at_zero,
    };

    /// `a+`, anchored: one mandatory `Byte('a')`, then a greedy `Split` that
    /// prefers looping back over exiting.
    fn a_plus() -> (Vec<u8>, Vec<u32>, Vec<u32>, Vec<u32>, Vec<u32>) {
        // state 0: byte 'a'..'a' -> 1 (the mandatory first repetition)
        // state 1: split -> [0, 2], state 0 (loop again) listed first: greedy
        // state 2: match
        (
            vec![PIKE_BYTE, PIKE_SPLIT, PIKE_MATCH],
            vec![u32::from(b'a'), 0, 0],
            vec![u32::from(b'a'), 2, 0],
            vec![1, 0, 0],
            vec![0, 2],
        )
    }

    #[test]
    fn reused_span_buffers_clear_threads_and_wrap_stamps() {
        let (tags, arg_a, arg_b, arg_c, splits) = a_plus();
        let prog = PikeTables {
            tags: &tags,
            arg_a: &arg_a,
            arg_b: &arg_b,
            arg_c: &arg_c,
            splits: &splits,
            start: 0,
            terminator: b'\n',
            utf8: true,
        };
        let mut workspace = super::SpanWorkspace::new(tags.len());
        let haystack = "aaa é aa a".as_bytes();
        for at in [0, 3, 6, 8, 10, 0] {
            workspace.seeds.push((0, usize::MAX));
            workspace.next_seeds.push((0, usize::MAX));
            workspace.stack.push((2, usize::MAX));
            assert_eq!(
                workspace.find::<false>(&prog, haystack, at),
                super::find_span_indexed(&prog, haystack, at),
            );
        }
        workspace.visited.fill(1);
        workspace.epoch = u16::MAX;
        assert_eq!(workspace.find::<false>(&prog, b"a", 0), Some((0, 1)));
        assert_eq!(workspace.epoch, 2);
        assert_eq!(workspace.find::<false>(&prog, b"xx", 0), None);
        assert_eq!(workspace.find::<false>(&prog, b"aa", 0), Some((0, 2)));
    }

    #[test]
    fn single_start_at_nonzero_offset_preserves_original_assertion_context() {
        let prog = PikeTables {
            tags: &[PIKE_LOOK, PIKE_BYTE, PIKE_MATCH],
            arg_a: &[u32::from(LOOK_START), u32::from(b'a'), 0],
            arg_b: &[1, u32::from(b'a'), 0],
            arg_c: &[0, 2, 0],
            splits: &[],
            start: 0,
            terminator: b'\n',
            utf8: true,
        };
        let mut workspace = super::SpanWorkspace::new(prog.tags.len());
        for (look, haystack, at, expected) in [
            (LOOK_START, b"!a".as_slice(), 1, None),
            (LOOK_START, b"a".as_slice(), 0, Some((0, 1))),
            (LOOK_START_LINE, b"\na".as_slice(), 1, Some((1, 2))),
            (LOOK_START_LINE, b"!a".as_slice(), 1, None),
            (LOOK_NOT_WORD_BOUNDARY, b"xa".as_slice(), 1, Some((1, 2))),
            (LOOK_NOT_WORD_BOUNDARY, b"!a".as_slice(), 1, None),
            (super::LOOK_WORD_BOUNDARY, b"!a".as_slice(), 1, Some((1, 2))),
            (super::LOOK_WORD_BOUNDARY, b"xa".as_slice(), 1, None),
        ] {
            let arg_a = [u32::from(look), u32::from(b'a'), 0];
            let prog = PikeTables {
                arg_a: &arg_a,
                ..prog
            };
            assert_eq!(workspace.find::<true>(&prog, haystack, at), expected);
        }
    }

    #[test]
    fn single_start_does_not_seed_later_matches_or_interior_utf8_positions() {
        let (tags, arg_a, arg_b, arg_c, splits) = a_plus();
        let prog = PikeTables {
            tags: &tags,
            arg_a: &arg_a,
            arg_b: &arg_b,
            arg_c: &arg_c,
            splits: &splits,
            start: 0,
            terminator: b'\n',
            utf8: true,
        };
        let mut workspace = super::SpanWorkspace::new(tags.len());
        assert_eq!(workspace.find::<true>(&prog, b"!aaa!aa", 1), Some((1, 4)));
        assert_eq!(workspace.find::<true>(&prog, b"!!aaa", 1), None);
        assert_eq!(workspace.find::<false>(&prog, b"!!aaa", 1), Some((2, 5)));
        assert_eq!(workspace.find::<true>(&prog, "\u{e9}a".as_bytes(), 1), None);
        assert_eq!(
            workspace.find::<true>(&prog, "\u{e9}a".as_bytes(), 2),
            Some((2, 3))
        );
        let empty = PikeTables {
            tags: &[PIKE_MATCH],
            arg_a: &[0],
            arg_b: &[0],
            arg_c: &[0],
            splits: &[],
            ..prog
        };
        let mut workspace = super::SpanWorkspace::new(1);
        for (haystack, at) in [(b"".as_slice(), 0), (b"!".as_slice(), 1)] {
            assert_eq!(workspace.find::<true>(&empty, haystack, at), Some((at, at)));
        }
        assert_eq!(workspace.find::<true>(&empty, "\u{e9}".as_bytes(), 1), None);
    }

    #[test]
    fn wide_state_ids_survive_repeated_workspace_stamp_wraps() {
        let n = 65_537;
        let start = u32::try_from(n - 1).unwrap();
        let mut tags = vec![PIKE_MATCH; n];
        let mut arg_a = vec![0; n];
        let mut arg_b = vec![0; n];
        let arg_c = vec![0; n];
        tags[n - 1] = PIKE_BYTE;
        arg_a[n - 1] = u32::from(b'a');
        arg_b[n - 1] = u32::from(b'a');
        let prog = PikeTables {
            tags: &tags,
            arg_a: &arg_a,
            arg_b: &arg_b,
            arg_c: &arg_c,
            splits: &[],
            start,
            terminator: b'\n',
            utf8: true,
        };
        let mut workspace = super::SpanWorkspace::new(n);
        let epoch_max = workspace.epoch.wrapping_sub(1);
        for _ in 0..2 {
            workspace.visited.fill(1);
            workspace.epoch = epoch_max;
            workspace.seeds.push((start, usize::MAX));
            workspace.next_seeds.push((start, usize::MAX));
            workspace.stack.push((0, usize::MAX));
            assert_eq!(workspace.find::<false>(&prog, b"a", 0), Some((0, 1)));
            assert_eq!(workspace.epoch, 2);
            assert_eq!(workspace.visited[n - 1], 1);
            assert_eq!(workspace.visited[0], 2);
            assert_eq!(workspace.visited[n / 2], 0);
            assert_eq!(workspace.find::<false>(&prog, b"x", 0), None);
            assert_eq!(workspace.find::<false>(&prog, b"xa", 0), Some((1, 2)));
        }
        workspace.visited.fill(1);
        workspace.epoch = epoch_max - 1;
        assert_eq!(workspace.find::<false>(&prog, b"xa", 0), Some((1, 2)));
        assert_eq!(workspace.epoch, 2);
        assert_eq!(workspace.visited[n / 2], 0);
    }

    #[test]
    fn one_or_more_matches_the_longest_run_from_the_leftmost_start() {
        let (tags, arg_a, arg_b, arg_c, splits) = a_plus();
        let prog = PikeTables {
            tags: &tags,
            arg_a: &arg_a,
            arg_b: &arg_b,
            arg_c: &arg_c,
            splits: &splits,
            start: 0,
            terminator: b'\n',
            utf8: false,
        };
        // The leftmost run of one or more `a`s, not merely *a* run: greedy
        // means the whole "aaa" is reported, not just its first byte.
        assert_eq!(find_span(&prog, b"xxaaay", 0), Some((2, 5)));
        assert_eq!(find_span(&prog, b"xxx", 0), None);
    }

    #[test]
    fn byte_continuations_survive_only_higher_priority_than_an_empty_match() {
        let prog = PikeTables {
            tags: &[PIKE_SPLIT, PIKE_BYTE, PIKE_SPLIT, PIKE_MATCH, PIKE_BYTE],
            arg_a: &[0, u32::from(b'a'), 3, 0, u32::from(b'b')],
            arg_b: &[3, u32::from(b'a'), 2, 0, u32::from(b'b')],
            arg_c: &[0, 2, 0, 0, 3],
            splits: &[1, 3, 4, 1, 3],
            start: 0,
            terminator: b'\n',
            utf8: true,
        };
        let offsets = [0, 2, 3, 5, 6, 7];
        let states = [1, u32::MAX, 1, 1, u32::MAX, u32::MAX, 4];
        for (bytes, at, expected) in [
            (b"".as_slice(), 0, Some((0, 0))),
            (b"aaa", 0, Some((0, 3))),
            (b"aab", 0, Some((0, 2))),
            (b"baaa", 0, Some((0, 0))),
            (b"baaa", 1, Some((1, 4))),
            ("éaa".as_bytes(), 1, Some((2, 4))),
            ("éaa".as_bytes(), 4, Some((4, 4))),
        ] {
            assert_eq!(find_span(&prog, bytes, at), expected);
            assert_eq!(
                find_span_static(&prog, &offsets, &states, bytes, at),
                expected
            );
        }
    }

    #[test]
    fn split_byte_filter_keeps_position_sensitive_and_save_paths() {
        let prog = PikeTables {
            tags: &[
                PIKE_SPLIT, PIKE_BYTE, PIKE_SAVE, PIKE_LOOK, PIKE_MATCH, PIKE_LOOK, PIKE_BYTE,
            ],
            arg_a: &[
                0,
                u32::from(b'a'),
                257,
                u32::from(LOOK_END),
                0,
                u32::from(LOOK_START),
                u32::from(b'b'),
            ],
            arg_b: &[3, u32::from(b'a'), 3, 4, 0, 6, u32::from(b'b')],
            arg_c: &[0, 4, 0, 0, 0, 0, 4],
            splits: &[1, 2, 5],
            start: 0,
            terminator: b'\n',
            utf8: true,
        };
        for (bytes, at, expected) in [
            (b"".as_slice(), 0, Some((0, 0))),
            (b"a", 0, Some((0, 1))),
            (b"b", 0, Some((0, 1))),
            (b"xa", 0, Some((1, 2))),
            (b"x", 0, Some((1, 1))),
            (b"bba", 1, Some((2, 3))),
            (b"a", 1, Some((1, 1))),
        ] {
            assert_eq!(find_span(&prog, bytes, at), expected);
        }
    }

    #[test]
    fn start_and_end_anchors_restrict_the_match() {
        // `\Aa\z`: state 0 look(START)->1, state1 byte 'a'->2, state2
        // look(END)->3, state3 match.
        let tags = vec![PIKE_LOOK, PIKE_BYTE, PIKE_LOOK, PIKE_MATCH];
        let arg_a = vec![
            u32::from(LOOK_START),
            u32::from(b'a'),
            u32::from(LOOK_END),
            0,
        ];
        let arg_b = vec![1, u32::from(b'a'), 3, 0];
        let arg_c = vec![0, 2, 0, 0];
        let prog = PikeTables {
            tags: &tags,
            arg_a: &arg_a,
            arg_b: &arg_b,
            arg_c: &arg_c,
            splits: &[],
            start: 0,
            terminator: b'\n',
            utf8: false,
        };
        assert_eq!(find_span(&prog, b"a", 0), Some((0, 1)));
        assert_eq!(find_span(&prog, b"ba", 0), None);
        assert_eq!(find_span(&prog, b"ab", 0), None);
        assert_eq!(find_span(&prog, b"a", 1), None);
        assert!(starts_at_zero(&prog));
    }

    #[test]
    fn absolute_start_after_saves_preserves_captures_and_clears_rejected_slots() {
        let prog = PikeTables {
            tags: &[
                PIKE_SAVE, PIKE_LOOK, PIKE_SAVE, PIKE_BYTE, PIKE_SAVE, PIKE_LOOK, PIKE_MATCH,
            ],
            arg_a: &[
                0,
                u32::from(LOOK_START),
                2,
                u32::from(b'a'),
                3,
                u32::from(LOOK_END),
                0,
            ],
            arg_b: &[1, 2, 3, u32::from(b'a'), 5, 6, 0],
            arg_c: &[0, 0, 0, 4, 0, 0, 0],
            splits: &[],
            start: 0,
            terminator: b'\n',
            utf8: true,
        };
        assert!(starts_at_zero(&prog));
        let mut slots = [Some(99); 4];
        assert_eq!(find_span_captures(&prog, b"a", 0, &mut slots), Some((0, 1)));
        assert_eq!(slots, [Some(0), Some(1), Some(0), Some(1)]);
        for (haystack, at) in [(b"a".as_slice(), 1), (b"ba".as_slice(), 0)] {
            slots.fill(Some(99));
            assert_eq!(find_span_captures(&prog, haystack, at, &mut slots), None);
            assert_eq!(slots, [None; 4]);
        }
    }

    #[test]
    fn optional_and_line_anchors_do_not_prove_an_absolute_start() {
        let optional = PikeTables {
            tags: &[PIKE_SPLIT, PIKE_LOOK, PIKE_BYTE, PIKE_MATCH],
            arg_a: &[0, u32::from(LOOK_START), u32::from(b'a'), 0],
            arg_b: &[2, 2, u32::from(b'a'), 0],
            arg_c: &[0, 0, 3, 0],
            splits: &[1, 2],
            start: 0,
            terminator: b'\n',
            utf8: true,
        };
        assert!(!starts_at_zero(&optional));
        assert_eq!(find_span(&optional, b"xa", 0), Some((1, 2)));
        let line = PikeTables {
            tags: &[PIKE_LOOK, PIKE_BYTE, PIKE_MATCH],
            arg_a: &[u32::from(LOOK_START_LINE), u32::from(b'a'), 0],
            arg_b: &[1, u32::from(b'a'), 0],
            arg_c: &[0, 2, 0],
            splits: &[],
            ..optional
        };
        assert!(!starts_at_zero(&line));
        assert_eq!(find_span(&line, b"x\na", 0), Some((2, 3)));
    }

    #[test]
    fn absolute_start_proof_terminates_on_an_epsilon_cycle() {
        let prog = PikeTables {
            tags: &[PIKE_SAVE],
            arg_a: &[0],
            arg_b: &[0],
            arg_c: &[0],
            splits: &[],
            start: 0,
            terminator: b'\n',
            utf8: false,
        };
        assert!(!starts_at_zero(&prog));
    }

    #[test]
    fn packed_pike_tables_are_explicitly_little_endian() {
        assert_eq!(
            decode_u32s::<2>(&[0x78, 0x56, 0x34, 0x12, 0, 0, 0, 0]),
            [0x1234_5678, 0]
        );
    }

    /// `(a)`, tagged: `Save(2)` then `Byte('a')` then `Save(3)` then `Match`.
    fn captured_a() -> (Vec<u8>, Vec<u32>, Vec<u32>, Vec<u32>) {
        (
            vec![PIKE_SAVE, PIKE_BYTE, PIKE_SAVE, PIKE_MATCH],
            vec![2, u32::from(b'a'), 3, 0],
            vec![1, u32::from(b'a'), 3, 0],
            vec![0, 2, 0, 0],
        )
    }

    fn tables<'a>(
        tags: &'a [u8],
        arg_a: &'a [u32],
        arg_b: &'a [u32],
        arg_c: &'a [u32],
        splits: &'a [u32],
    ) -> PikeTables<'a> {
        PikeTables {
            tags,
            arg_a,
            arg_b,
            arg_c,
            splits,
            start: 0,
            terminator: b'\n',
            utf8: false,
        }
    }

    /// [`tables`], for a program the compiler built for a `str` haystack.
    fn utf8_tables<'a>(
        tags: &'a [u8],
        arg_a: &'a [u32],
        arg_b: &'a [u32],
        arg_c: &'a [u32],
        splits: &'a [u32],
    ) -> PikeTables<'a> {
        PikeTables {
            utf8: true,
            ..tables(tags, arg_a, arg_b, arg_c, splits)
        }
    }

    #[test]
    fn a_tagged_walk_publishes_the_group_it_saved() {
        let (tags, arg_a, arg_b, arg_c) = captured_a();
        let prog = tables(&tags, &arg_a, &arg_b, &arg_c, &[]);
        let mut slots = [None; 4];
        assert_eq!(
            find_span_captures(&prog, b"xxa", 0, &mut slots),
            Some((2, 3))
        );
        assert_eq!(slots, [Some(2), Some(3), Some(2), Some(3)]);
    }

    #[test]
    fn a_tagged_walk_leaves_a_nonparticipating_slot_unset() {
        // `(a)|b`, tagged: split -> [Save(2) a Save(3) Match, b Match].
        let tags = vec![
            PIKE_SPLIT, PIKE_SAVE, PIKE_BYTE, PIKE_SAVE, PIKE_MATCH, PIKE_BYTE,
        ];
        let arg_a = vec![0, 2, u32::from(b'a'), 3, 0, u32::from(b'b')];
        let arg_b = vec![2, 2, u32::from(b'a'), 4, 0, u32::from(b'b')];
        let arg_c = vec![0, 0, 3, 0, 0, 4];
        let splits = vec![1, 5];
        let prog = tables(&tags, &arg_a, &arg_b, &arg_c, &splits);
        let mut slots = [None; 4];
        assert_eq!(find_span_captures(&prog, b"b", 0, &mut slots), Some((0, 1)));
        assert_eq!(slots, [Some(0), Some(1), None, None]);
    }

    #[test]
    fn a_capture_erased_walk_treats_a_save_as_a_plain_epsilon() {
        let (tags, arg_a, arg_b, arg_c) = captured_a();
        let prog = tables(&tags, &arg_a, &arg_b, &arg_c, &[]);
        assert_eq!(find_span(&prog, b"xxa", 0), Some((2, 3)));
    }

    #[test]
    fn a_reverse_walk_reports_the_earliest_start_not_the_first_one_found() {
        // The mirror of `a+` (which is `a+` again), anchored: one mandatory
        // `Byte('a')`, then a split preferring another iteration. Read
        // backward from the end of "aaa", positions 3, 2, 1 and 0 are all
        // reachable, and the earliest -- the longest reverse match -- is the
        // answer a leftmost search needs.
        let (tags, arg_a, arg_b, arg_c, splits) = a_plus();
        let prog = tables(&tags, &arg_a, &arg_b, &arg_c, &splits);
        assert_eq!(find_start(&prog, b"aaa", 3, 0), Some(0));
        assert_eq!(find_start(&prog, b"xaaa", 4, 0), Some(1));
        assert_eq!(find_start(&prog, b"xxx", 3, 0), None);
    }

    #[test]
    fn a_reverse_walk_stops_at_its_floor() {
        let (tags, arg_a, arg_b, arg_c, splits) = a_plus();
        let prog = tables(&tags, &arg_a, &arg_b, &arg_c, &splits);
        // The floor is the last position a match may begin at, not one past
        // it: reaching it still reports a match beginning there.
        assert_eq!(find_start(&prog, b"aaa", 3, 2), Some(2));
        assert_eq!(find_start(&prog, b"aaa", 3, 1), Some(1));
    }

    /// `a|(?-u:\B)`: a `Split` preferring the byte `'a'` over an ASCII
    /// not-a-word-boundary assertion, both continuing to `Match`.
    ///
    /// The witness shape for [`PikeTables::utf8`]: on `a\u{e9}` the `\B`
    /// branch holds at byte offset 2 -- between the two bytes of `é`, where
    /// neither side is an ASCII word byte -- and at the end of the haystack.
    /// Which of the two an unanchored search reports is decided entirely by
    /// where the loop is allowed to inject a seed.
    fn a_or_ascii_not_word_boundary() -> (Vec<u8>, Vec<u32>, Vec<u32>, Vec<u32>, Vec<u32>) {
        (
            vec![PIKE_SPLIT, PIKE_BYTE, PIKE_LOOK, PIKE_MATCH],
            vec![0, u32::from(b'a'), u32::from(LOOK_NOT_WORD_BOUNDARY), 0],
            vec![2, u32::from(b'a'), 3, 0],
            vec![0, 3, 0, 0],
            vec![1, 2],
        )
    }

    #[test]
    fn a_str_search_never_seeds_inside_a_multibyte_character() {
        let (tags, arg_a, arg_b, arg_c, splits) = a_or_ascii_not_word_boundary();
        let prog = utf8_tables(&tags, &arg_a, &arg_b, &arg_c, &splits);
        // Resuming after the `'a'` at 0..1, the next position the assertion
        // holds at is 2, which is interior to `é`. A span reported there is
        // unsliceable, so the seed belongs at the next boundary instead --
        // the end of the haystack, where the assertion also holds.
        assert_eq!(find_span(&prog, "a\u{e9}".as_bytes(), 1), Some((3, 3)));
        let mut slots = [None; 2];
        assert_eq!(
            find_span_captures(&prog, "a\u{e9}".as_bytes(), 1, &mut slots),
            Some((3, 3))
        );
    }

    #[test]
    fn a_byte_search_still_seeds_at_every_position() {
        let (tags, arg_a, arg_b, arg_c, splits) = a_or_ascii_not_word_boundary();
        let prog = tables(&tags, &arg_a, &arg_b, &arg_c, &splits);
        // The identical program over `&[u8]`, where 2 is an ordinary
        // position and the assertion holding there is the answer.
        assert_eq!(find_span(&prog, "a\u{e9}".as_bytes(), 1), Some((2, 2)));
        let mut slots = [None; 2];
        assert_eq!(
            find_span_captures(&prog, "a\u{e9}".as_bytes(), 1, &mut slots),
            Some((2, 2))
        );
    }

    #[test]
    fn a_str_search_still_finds_a_match_beginning_after_a_skipped_interior_byte() {
        // Nothing matches at 0 or 1 (`x` is not `a`, and 1 is interior), so
        // the search has to survive a position it was offered no seed at and
        // carry on to the `'a'` at 3 rather than stopping.
        let (tags, arg_a, arg_b, arg_c, splits) = a_plus();
        let prog = utf8_tables(&tags, &arg_a, &arg_b, &arg_c, &splits);
        assert_eq!(find_span(&prog, "\u{e9}aa".as_bytes(), 0), Some((2, 4)));
    }

    #[test]
    fn a_reverse_look_reads_the_byte_to_its_right_as_the_preceding_one() {
        // The mirror of `\Aa` is `a\z`, so a reverse walk over "a" must see
        // `Look::End` hold at position 0 -- the end of the *reversed* stream.
        // State 0 byte 'a' -> 1, state 1 look(END) -> 2, state 2 match.
        let tags = vec![PIKE_BYTE, PIKE_LOOK, PIKE_MATCH];
        let arg_a = vec![u32::from(b'a'), u32::from(LOOK_END), 0];
        let arg_b = vec![u32::from(b'a'), 2, 0];
        let arg_c = vec![1, 0, 0];
        let prog = tables(&tags, &arg_a, &arg_b, &arg_c, &[]);
        assert_eq!(find_start(&prog, b"a", 1, 0), Some(0));
        assert_eq!(find_start(&prog, b"xa", 2, 0), None);
    }

    #[test]
    fn byte_indexed_splits_preserve_overlapping_priority_captures_and_reverse_search() {
        let tags = [
            PIKE_SPLIT, PIKE_BYTE, PIKE_BYTE, PIKE_SAVE, PIKE_SAVE, PIKE_MATCH,
        ];
        let arg_a = [0, u32::from(b'a'), u32::from(b'b'), 2, 3, 0];
        let arg_b = [2, u32::from(b'b'), u32::from(b'c'), 5, 5, 0];
        let arg_c = [0, 3, 4, 0, 0, 0];
        let original = tables(&tags, &arg_a, &arg_b, &arg_c, &[1, 2]);
        let mut indexed_tags = tags;
        indexed_tags[0] = super::PIKE_BYTE_SPLIT;
        let mut indexed_arg_b = arg_b;
        indexed_arg_b[0] = 0;
        let mut splits = vec![0; 257];
        for byte in 0..=255u8 {
            splits[usize::from(byte)] = u32::try_from(splits.len()).unwrap();
            for state in [1usize, 2] {
                if arg_a[state] <= u32::from(byte) && u32::from(byte) <= arg_b[state] {
                    splits.push(u32::try_from(state).unwrap());
                }
            }
        }
        splits[256] = u32::try_from(splits.len()).unwrap();
        let indexed = tables(&indexed_tags, &arg_a, &indexed_arg_b, &arg_c, &splits);
        for text in (0..=255u8).map(|byte| vec![b'x', byte]).chain([vec![]]) {
            for at in 0..=text.len() {
                assert_eq!(
                    super::find_span_indexed(&indexed, &text, at),
                    find_span(&original, &text, at)
                );
                let mut original_slots = [None; 4];
                let mut indexed_slots = [None; 4];
                assert_eq!(
                    super::find_span_captures_indexed(&indexed, &text, at, &mut indexed_slots),
                    find_span_captures(&original, &text, at, &mut original_slots)
                );
                assert_eq!(indexed_slots, original_slots);
                assert_eq!(
                    super::find_start_indexed(&indexed, &text, text.len(), at),
                    find_start(&original, &text, text.len(), at)
                );
            }
        }
    }
}
