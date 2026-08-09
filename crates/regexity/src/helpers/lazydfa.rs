//! Running the bounded lazy DFA backend (F2) over a haystack.
//!
//! The compiler emits two flattened, capture-erased Thompson programs (see
//! `regexity_macros_impl::dfa::lazy`); this is the driver that lazily
//! determinizes them at search time behind an explicit, per-call state cache
//! ceiling. Shared verbatim with `regexity_macros_impl` for the same reason
//! [`super::nfa`] is: the compiler's own tests run a pattern through this
//! exact loop, so a drifted second copy would let them agree with a loop the
//! generated code does not use.
//!
//! # Why lazy rather than eager or purely linear
//!
//! [`super::dfa`] enumerates every reachable subset-construction state at
//! *build* time, which is free to abandon on a blow-up but still bounds that
//! tier to patterns whose full reachable state count is itself small.
//! [`super::nfa`] never determinizes at all, so it can never blow up, but it
//! pays a fresh epsilon-closure walk on every byte, including bytes that
//! revisit a state it has already closed.
//!
//! This is the middle ground: a DFA state (an ordered, deduplicated set of
//! pending program positions, paired with the left-context class the search
//! is in) is discovered and its whole transition row computed the first time a
//! search reaches it, then reused by hash-map lookup for as long as the cache
//! has room. The cache is sized once *per search call* -- there is no
//! cross-call persistence, no warmup, and no eviction policy to reason about --
//! and once its ceiling is reached, a newly discovered state is simply not
//! remembered: its one needed transition is still computed directly, at the
//! same per-byte cost [`super::nfa`] already pays, rather than the search
//! failing or hanging. See [`MAX_LAZY_CACHE_STATES`].
//!
//! # Two passes, not one, exactly as the eager tier
//!
//! A DFA state, lazy or eager, has forgotten the path it took to reach it, so
//! a forward pass can say where a match *ends* but not where it began.
//! [`find_end`] runs the forward program to get the end; [`find_start`] then
//! runs the *reverse* program (built from the mirrored pattern) backward from
//! there to get the start. The asymmetry between the two -- forward stops at
//! the first match in priority order, reverse keeps every alternative alive
//! and wants the furthest one, because the earliest start is the longest
//! reverse match -- is the same one [`super::dfa`]'s module docs describe, and
//! for the identical reason.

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
// See the identical note in `super::nfa`: redundant once compiled into
// `regexity_macros_impl` (plain `std`), load-bearing in `regexity`'s `no_std` +
// `alloc` build.
#[allow(redundant_imports, clippy::allow_attributes, reason = "see above")]
use alloc::{collections::BTreeMap, vec, vec::Vec};

/// Consume any byte in `[arg_a, arg_b]`, then continue at `arg_c`.
///
/// Numerically identical to `PikeProgram::flat_arrays`'s encoding (see
/// `super::nfa`'s own `PIKE_BYTE`); duplicated rather than imported because
/// this file is spliced into two different module trees (see the module
/// docs) and a relative path that resolves in one does not resolve in the
/// other.
const TAG_BYTE: u8 = 0;
/// Continue at each of `arg_b` targets starting at offset `arg_a` in
/// [`LazyDirTables::splits`], in priority order, without consuming a byte.
const TAG_SPLIT: u8 = 1;
/// Continue at `arg_b` if the zero-width condition named by `arg_a` holds.
const TAG_LOOK: u8 = 2;
/// The pattern has matched.
const TAG_MATCH: u8 = 3;

/// `\A` -- the very start of the haystack.
const LOOK_START: u8 = 0;
/// `\z` -- the very end.
const LOOK_END: u8 = 1;
/// `^` in multiline mode.
const LOOK_START_LINE: u8 = 2;
/// `$` in multiline mode.
const LOOK_END_LINE: u8 = 3;
/// `\b` -- the two sides differ in word-ness.
const LOOK_WORD_BOUNDARY: u8 = 4;
/// `\B` -- the two sides agree.
const LOOK_NOT_WORD_BOUNDARY: u8 = 5;
/// `\<` -- a word character follows and none precedes.
const LOOK_WORD_START: u8 = 6;
/// `\>` -- a word character precedes and none follows.
const LOOK_WORD_END: u8 = 7;

/// What the previous byte was, as far as any look condition can tell.
///
/// Mirrors `regexity_macros_impl::dfa::determinize::Prev` in spirit: four
/// values are all any look condition ever asks for, and folding the
/// surrounding context into the state identity (rather than re-deriving it
/// from an absolute haystack position) is exactly what lets a state be
/// reused across positions at all.
const PREV_START: u8 = 0;
const PREV_WORD: u8 = 1;
const PREV_TERMINATOR: u8 = 2;
const PREV_OTHER: u8 = 3;

/// Is `b` a word byte under the ASCII rule?
#[inline]
fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// The left-context class of the byte at `haystack[pos - 1]`, or
/// [`PREV_START`] if `pos == 0`.
#[inline]
fn prev_ctx_at(haystack: &[u8], pos: usize, terminator: u8) -> u8 {
    if pos == 0 {
        PREV_START
    } else {
        let b = haystack[pos - 1];
        if b == terminator {
            PREV_TERMINATOR
        } else if is_word_byte(b) {
            PREV_WORD
        } else {
            PREV_OTHER
        }
    }
}

/// One direction's flattened program plus its compile-time byte classes.
#[derive(Clone, Copy, Debug)]
pub struct LazyDirTables<'a> {
    /// One tag per instruction, indexed by program state id.
    pub tags: &'a [u8],
    /// First argument, meaning dependent on `tags[i]`.
    pub arg_a: &'a [u32],
    /// Second argument, meaning dependent on `tags[i]`.
    pub arg_b: &'a [u32],
    /// Third argument, meaning dependent on `tags[i]`. Only [`TAG_BYTE`] uses
    /// this.
    pub arg_c: &'a [u32],
    /// The flattened target lists every [`TAG_SPLIT`] instruction slices into.
    pub splits: &'a [u32],
    /// The program's single entry state.
    pub start: u32,
    /// Which equivalence class each byte belongs to.
    pub classes: &'a [u8; 256],
    /// How many classes there are.
    pub class_count: u32,
}

/// Both directions the bounded lazy DFA backend needs.
#[derive(Clone, Copy, Debug)]
pub struct LazyTables<'a> {
    /// The pattern, run left to right, unanchored, finding where a match ends.
    pub forward: LazyDirTables<'a>,
    /// The mirrored pattern, run right to left, finding where it began.
    pub reverse: LazyDirTables<'a>,
    /// The byte that terminates a line for `^`/`$` in multiline mode.
    pub terminator: u8,
    /// Whether the search must refuse a haystack containing non-ASCII bytes.
    pub quit_non_ascii: bool,
}

/// The most on-demand states one direction of one search call may discover
/// before the cache stops growing.
///
/// This is a code-size-and-memory judgement, not a proof, exactly like
/// `regexity_macros_impl::dfa::MAX_TABLE_BYTES` and
/// `regexity_macros_impl::dfa::pike::MAX_PIKE_STATES`: each discovered state
/// holds one `Vec<u32>` transition target per byte class, so worst-case memory
/// for one direction of one call is bounded by
/// `MAX_LAZY_CACHE_STATES * class_count * (average target-set length + 1)`
/// words. A pattern whose search visits more distinct states than this within
/// one call does not fail -- see the module docs -- it simply stops being
/// cached past this point and pays the linear-scan cost the tier beneath it
/// already pays for every state.
pub const MAX_LAZY_CACHE_STATES: usize = 256;

/// What a pass concluded. Mirrors `super::dfa::DfaOutcome` exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LazyOutcome {
    /// A match boundary was found at this offset.
    Found(usize),
    /// The searched region contains no match.
    NoMatch,
    /// The search must refuse this haystack; use the fallback matcher.
    Quit,
}

/// What the two-pass span search concluded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LazySpanOutcome {
    /// The leftmost match span.
    Found(usize, usize),
    /// The searched region contains no match.
    NoMatch,
    /// The search must refuse this haystack; use the fallback matcher.
    Quit,
}

/// One transition from an interned lazy-DFA state.
#[derive(Clone)]
enum Target {
    /// A state held by [`Cache::states`].
    Cached(usize),
    /// A state discovered after the cache reached its bound.
    Uncached { raw: Vec<u32>, prev_ctx: u8 },
    /// No NFA state remains active.
    Dead,
}

impl Target {
    fn is_dead(&self) -> bool {
        matches!(self, Self::Dead)
    }
}

/// One cache entry: a target state id and match flag per byte class.
struct Row {
    class: Vec<(Target, bool)>,
    eoi_matched: bool,
}

struct CachedState {
    raw: Vec<u32>,
    prev_ctx: u8,
    row: Option<Row>,
}

/// The bounded, per-call lazy determinization cache.
struct Cache {
    ids: BTreeMap<(Vec<u32>, u8), usize>,
    states: Vec<CachedState>,
}

impl Cache {
    fn new() -> Self {
        Self {
            ids: BTreeMap::new(),
            states: Vec::new(),
        }
    }

    fn intern(&mut self, raw: Vec<u32>, prev_ctx: u8) -> Target {
        if raw.is_empty() {
            return Target::Dead;
        }
        if let Some(&id) = self.ids.get(&(raw.clone(), prev_ctx)) {
            return Target::Cached(id);
        }
        if self.states.len() >= MAX_LAZY_CACHE_STATES {
            return Target::Uncached { raw, prev_ctx };
        }
        let id = self.states.len();
        self.ids.insert((raw.clone(), prev_ctx), id);
        self.states.push(CachedState {
            raw,
            prev_ctx,
            row: None,
        });
        Target::Cached(id)
    }
}

/// Scratch buffers reused across every step of one search call, so a wide
/// program's own state count is paid once in allocation rather than once per
/// byte.
struct Scratch {
    visited: Vec<u32>,
    epoch: u32,
    stack: Vec<u32>,
    closed: Vec<u32>,
    next: Vec<u32>,
    reps: Vec<u8>,
}

impl Scratch {
    fn new(dir: &LazyDirTables<'_>) -> Self {
        let n = dir.tags.len();
        Self {
            visited: vec![0u32; n],
            epoch: 0,
            stack: Vec::with_capacity(n),
            closed: Vec::with_capacity(n),
            next: Vec::with_capacity(n),
            reps: first_byte_per_class(dir.classes, dir.class_count as usize),
        }
    }
}

/// One representative byte per class, found once per call rather than once
/// per discovered state.
fn first_byte_per_class(classes: &[u8; 256], class_count: usize) -> Vec<u8> {
    let mut reps = vec![0u8; class_count];
    let mut seen = vec![false; class_count];
    for b in 0u16..256 {
        let byte = b as u8;
        let c = classes[usize::from(byte)] as usize;
        if !seen[c] {
            seen[c] = true;
            reps[c] = byte;
        }
    }
    reps
}

/// Epsilon-close `raw` (pending, not-yet-closed program states, in priority
/// order) at a position whose left context is `prev_ctx` and whose right
/// context is described by `next_is_word`/`next_is_terminator`/`next_is_eof`,
/// leaving the byte-consuming states it reaches, deduplicated and in priority
/// order, in `scratch.closed`.
///
/// Mirrors `Determinizer::closure` exactly, translated from a tree of
/// `State`s to this crate's flattened arrays: the same stack-based
/// depth-first walk with children pushed in reverse so they pop in priority
/// order, and the same truncation rule -- everything left on the stack when a
/// match is popped is strictly lower priority, so `truncate_on_match` (set
/// only for the forward pass's leftmost-first semantics) discards it exactly
/// as a backtracker would never have reached it.
#[allow(
    clippy::too_many_arguments,
    reason = "a closure walk over a flattened program has no fewer real parameters than this"
)]
fn closure(
    dir: &LazyDirTables<'_>,
    raw: &[u32],
    prev_ctx: u8,
    next_is_word: bool,
    next_is_terminator: bool,
    next_is_eof: bool,
    truncate_on_match: bool,
    scratch: &mut Scratch,
) -> bool {
    scratch.epoch += 1;
    let epoch = scratch.epoch;
    scratch.stack.clear();
    scratch.closed.clear();
    scratch.stack.extend(raw.iter().rev().copied());
    let mut matched = false;
    while let Some(id) = scratch.stack.pop() {
        let idx = id as usize;
        if scratch.visited[idx] == epoch {
            continue;
        }
        scratch.visited[idx] = epoch;
        match dir.tags[idx] {
            TAG_BYTE => scratch.closed.push(id),
            TAG_SPLIT => {
                let off = dir.arg_a[idx] as usize;
                let len = dir.arg_b[idx] as usize;
                for &target in dir.splits[off..off + len].iter().rev() {
                    scratch.stack.push(target);
                }
            }
            TAG_LOOK => {
                let look = dir.arg_a[idx] as u8;
                let holds = match look {
                    LOOK_START => prev_ctx == PREV_START,
                    LOOK_END => next_is_eof,
                    LOOK_START_LINE => prev_ctx == PREV_START || prev_ctx == PREV_TERMINATOR,
                    LOOK_END_LINE => next_is_eof || next_is_terminator,
                    LOOK_WORD_BOUNDARY => (prev_ctx == PREV_WORD) != next_is_word,
                    LOOK_NOT_WORD_BOUNDARY => (prev_ctx == PREV_WORD) == next_is_word,
                    LOOK_WORD_START => prev_ctx != PREV_WORD && next_is_word,
                    LOOK_WORD_END => prev_ctx == PREV_WORD && !next_is_word,
                    _ => false,
                };
                if holds {
                    scratch.stack.push(dir.arg_b[idx]);
                }
            }
            _ => {
                // TAG_MATCH: leftmost-first (when `truncate_on_match`) means a
                // match reached here beats every alternative not yet popped,
                // and priority order means everything left on the stack is
                // exactly those.
                matched = true;
                if truncate_on_match {
                    scratch.stack.clear();
                }
            }
        }
    }
    matched
}

/// Consume `byte` from `scratch.closed`, leaving the deduplicated, priority-
/// ordered set of next pending states in `scratch.next`.
fn step(dir: &LazyDirTables<'_>, byte: u8, scratch: &mut Scratch) {
    scratch.epoch += 1;
    let epoch = scratch.epoch;
    scratch.next.clear();
    // `scratch.closed` cannot be borrowed immutably while `scratch.next`/
    // `scratch.visited` are borrowed mutably from the same struct, so it is
    // taken out and put back, exactly as `super::dfa`'s eager determinizer
    // does around its own closure/step split.
    let closed = core::mem::take(&mut scratch.closed);
    for &id in &closed {
        let idx = id as usize;
        let lo = dir.arg_a[idx] as u8;
        let hi = dir.arg_b[idx] as u8;
        if lo <= byte && byte <= hi {
            let target = dir.arg_c[idx];
            if scratch.visited[target as usize] != epoch {
                scratch.visited[target as usize] = epoch;
                scratch.next.push(target);
            }
        }
    }
    scratch.closed = closed;
}

/// Compute the complete transition row for the state `(raw, prev_ctx)`: one
/// `(next pending states, matched)` pair per byte class, plus the end-of-input
/// outcome. Discovering a state costs one closure per class rather than one
/// per byte -- the whole reason byte classes exist -- and is paid at most
/// once per state per search call, cached or not.
fn compute_row(
    dir: &LazyDirTables<'_>,
    raw: &[u32],
    prev_ctx: u8,
    terminator: u8,
    truncate_on_match: bool,
    scratch: &mut Scratch,
) -> (Vec<(Vec<u32>, bool)>, bool) {
    let class_count = scratch.reps.len();
    let mut class = Vec::with_capacity(class_count);
    for i in 0..class_count {
        let b = scratch.reps[i];
        let is_word = is_word_byte(b);
        let is_terminator = b == terminator;
        let matched = closure(
            dir,
            raw,
            prev_ctx,
            is_word,
            is_terminator,
            false,
            truncate_on_match,
            scratch,
        );
        step(dir, b, scratch);
        class.push((scratch.next.clone(), matched));
    }
    let eoi_matched = closure(
        dir,
        raw,
        prev_ctx,
        false,
        false,
        true,
        truncate_on_match,
        scratch,
    );
    (class, eoi_matched)
}

fn next_prev_ctx(byte: u8, terminator: u8) -> u8 {
    if byte == terminator {
        PREV_TERMINATOR
    } else if is_word_byte(byte) {
        PREV_WORD
    } else {
        PREV_OTHER
    }
}

/// Materialize an interned state's complete transition row once.
fn ensure_row(
    dir: &LazyDirTables<'_>,
    cache: &mut Cache,
    id: usize,
    terminator: u8,
    truncate_on_match: bool,
    scratch: &mut Scratch,
) {
    if cache.states[id].row.is_some() {
        return;
    }
    let raw = cache.states[id].raw.clone();
    let prev_ctx = cache.states[id].prev_ctx;
    let (raw_class, eoi_matched) =
        compute_row(dir, &raw, prev_ctx, terminator, truncate_on_match, scratch);
    let mut class = Vec::with_capacity(raw_class.len());
    for (index, (next, matched)) in raw_class.into_iter().enumerate() {
        let prev = next_prev_ctx(scratch.reps[index], terminator);
        class.push((cache.intern(next, prev), matched));
    }
    cache.states[id].row = Some(Row { class, eoi_matched });
}

/// Follow one transition. Cached paths copy only an integer state id; state
/// vectors are retained once in the cache rather than cloned for every byte.
#[allow(
    clippy::too_many_arguments,
    reason = "the transition lookup needs every piece of a lazily-discovered DFA state's identity"
)]
fn transition(
    dir: &LazyDirTables<'_>,
    cache: &mut Cache,
    state: &Target,
    class: usize,
    byte: u8,
    terminator: u8,
    truncate_on_match: bool,
    scratch: &mut Scratch,
) -> (Target, bool) {
    match state {
        Target::Cached(id) => {
            ensure_row(dir, cache, *id, terminator, truncate_on_match, scratch);
            cache.states[*id]
                .row
                .as_ref()
                .expect("row initialized above")
                .class[class]
                .clone()
        }
        Target::Uncached { raw, prev_ctx } => {
            let matched = closure(
                dir,
                raw,
                *prev_ctx,
                is_word_byte(byte),
                byte == terminator,
                false,
                truncate_on_match,
                scratch,
            );
            step(dir, byte, scratch);
            (
                cache.intern(scratch.next.clone(), next_prev_ctx(byte, terminator)),
                matched,
            )
        }
        Target::Dead => (Target::Dead, false),
    }
}

/// End-of-input outcome for `(raw, prev_ctx)`, served from `cache` when the
/// state was already discovered by a byte transition, computed directly
/// otherwise. Reaching end of haystack is comparatively rare next to the
/// per-byte path, so this does not itself grow the cache.
fn eoi_matched(
    dir: &LazyDirTables<'_>,
    cache: &Cache,
    state: &Target,
    truncate_on_match: bool,
    scratch: &mut Scratch,
) -> bool {
    let (raw, prev_ctx) = match state {
        Target::Cached(id) => {
            let cached = &cache.states[*id];
            if let Some(row) = &cached.row {
                return row.eoi_matched;
            }
            (&cached.raw, cached.prev_ctx)
        }
        Target::Uncached { raw, prev_ctx } => (raw, *prev_ctx),
        Target::Dead => return false,
    };
    closure(
        dir,
        raw,
        prev_ctx,
        false,
        false,
        true,
        truncate_on_match,
        scratch,
    )
}

/// Find where the leftmost match at or after `at` ends, searching `dir`
/// forward and lazily determinizing as it goes.
///
/// `dir` must be built unanchored: exactly like `super::dfa::find_end`, the
/// skip-forward loop is part of the automaton's own lowest-priority
/// alternative, not a driver-level restart, so this scans for the match in
/// one pass rather than being invoked once per candidate start.
#[must_use]
pub fn find_end(
    dir: &LazyDirTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
) -> LazyOutcome {
    find_end_cached(
        dir,
        haystack,
        at,
        terminator,
        &mut Cache::new(),
        &mut Scratch::new(dir),
    )
}

fn find_end_cached(
    dir: &LazyDirTables<'_>,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    cache: &mut Cache,
    scratch: &mut Scratch,
) -> LazyOutcome {
    if at > haystack.len() {
        return LazyOutcome::NoMatch;
    }
    let mut state = cache.intern(vec![dir.start], prev_ctx_at(haystack, at, terminator));
    let mut last = LazyOutcome::NoMatch;
    let mut pos = at;
    loop {
        if pos >= haystack.len() {
            if eoi_matched(dir, cache, &state, true, scratch) {
                last = LazyOutcome::Found(pos);
            }
            break;
        }
        let byte = haystack[pos];
        let class = usize::from(dir.classes[usize::from(byte)]);
        let (next, matched) =
            transition(dir, cache, &state, class, byte, terminator, true, scratch);
        if matched {
            last = LazyOutcome::Found(pos);
        }
        if next.is_dead() {
            break;
        }
        state = next;
        pos += 1;
    }
    last
}

/// Find where the match ending at `end` begins, searching no earlier than
/// `floor`, by lazily determinizing `dir` (the *reverse*, mirrored-pattern
/// program) walking right to left from `end`.
///
/// Mirrors `super::dfa::find_start` exactly: running the mirrored pattern's
/// program right to left over the haystack is the same thing as running it
/// left to right over the reversed haystack, so nothing here has to swap an
/// anchor or a boundary condition to compensate.
#[must_use]
pub fn find_start(
    dir: &LazyDirTables<'_>,
    haystack: &[u8],
    end: usize,
    floor: usize,
    terminator: u8,
) -> LazyOutcome {
    find_start_cached(
        dir,
        haystack,
        end,
        floor,
        terminator,
        &mut Cache::new(),
        &mut Scratch::new(dir),
    )
}

fn find_start_cached(
    dir: &LazyDirTables<'_>,
    haystack: &[u8],
    end: usize,
    floor: usize,
    terminator: u8,
    cache: &mut Cache,
    scratch: &mut Scratch,
) -> LazyOutcome {
    let initial_prev_ctx =
    // In the reversed haystack the byte before `end` is the one to its right.
    if end == haystack.len() {
        PREV_START
    } else {
        let b = haystack[end];
        if b == terminator {
            PREV_TERMINATOR
        } else if is_word_byte(b) {
            PREV_WORD
        } else {
            PREV_OTHER
        }
    };
    let mut state = cache.intern(vec![dir.start], initial_prev_ctx);
    let mut last = LazyOutcome::NoMatch;
    let mut i = end;
    loop {
        if i == 0 {
            if eoi_matched(dir, cache, &state, false, scratch) {
                last = LazyOutcome::Found(0);
            }
            return last;
        }
        let byte = haystack[i - 1];
        let class = usize::from(dir.classes[usize::from(byte)]);
        let (next, matched) =
            transition(dir, cache, &state, class, byte, terminator, false, scratch);
        if matched {
            last = LazyOutcome::Found(i);
        }
        if i == floor {
            return last;
        }
        if next.is_dead() {
            return last;
        }
        state = next;
        i -= 1;
    }
}

/// Run both passes and return the span of the leftmost match at or after
/// `at`. The generated code calls this rather than the two passes directly,
/// exactly as `super::dfa::find_span` is the one call site the emitted table
/// walk uses.
#[must_use]
pub fn find_span(tables: &LazyTables<'_>, haystack: &[u8], at: usize) -> Option<(usize, usize)> {
    if tables.quit_non_ascii && !haystack.is_ascii() {
        return None;
    }
    let LazyOutcome::Found(end) = find_end(&tables.forward, haystack, at, tables.terminator) else {
        return None;
    };
    let LazyOutcome::Found(start) =
        find_start(&tables.reverse, haystack, end, at, tables.terminator)
    else {
        // A forward match ending at `end` was reached from some start at or
        // after `at`, and the reverse pass explores every path the forward
        // pass could have taken; there is no input for which this branch is
        // correct.
        return None;
    };
    Some((start, end))
}

/// Run both passes while preserving whether the search declined the haystack.
#[must_use]
pub fn try_find_span(tables: &LazyTables<'_>, haystack: &[u8], at: usize) -> LazySpanOutcome {
    if tables.quit_non_ascii && !haystack.is_ascii() {
        return LazySpanOutcome::Quit;
    }
    let end = match find_end(&tables.forward, haystack, at, tables.terminator) {
        LazyOutcome::Found(end) => end,
        LazyOutcome::NoMatch => return LazySpanOutcome::NoMatch,
        LazyOutcome::Quit => return LazySpanOutcome::Quit,
    };
    match find_start(&tables.reverse, haystack, end, at, tables.terminator) {
        LazyOutcome::Found(start) => LazySpanOutcome::Found(start, end),
        LazyOutcome::NoMatch => LazySpanOutcome::NoMatch,
        LazyOutcome::Quit => LazySpanOutcome::Quit,
    }
}

/// Decode `N` `u32`s from the little-endian bytes the compiler emitted. See
/// `super::nfa::decode_u32s` for why the table crosses the proc-macro bridge
/// as a byte string rather than as individual integer literals.
///
/// # Panics
///
/// If `bytes` is not exactly `4 * N` long, which only a defect in the emitter
/// could produce.
#[must_use]
pub const fn decode_u32s<const N: usize>(bytes: &[u8]) -> [u32; N] {
    assert!(bytes.len() == N * 4, "lazy-dfa table has the wrong length");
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

/// Decode the byte-class map the compiler emitted.
///
/// # Panics
///
/// If `bytes` is not exactly 256 long.
#[must_use]
pub const fn decode_classes(bytes: &[u8]) -> [u8; 256] {
    assert!(bytes.len() == 256, "byte-class map has the wrong length");
    let mut out = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        out[i] = bytes[i];
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{
        LOOK_END, LOOK_START, LazyDirTables, LazyTables, TAG_BYTE, TAG_MATCH, TAG_SPLIT,
        decode_u32s, find_span,
    };

    /// `a+`, unanchored: the driver-level restart is baked into the program
    /// itself for this tier (unlike the Pike-VM floor's driver-level
    /// reinjection), exactly as `regexity_macros_impl::dfa::nfa::build`'s
    /// `unanchored: true` construction produces for the eager tier's forward
    /// pass.
    ///
    /// state 0: split -> \[1 (try the pattern), 4 (skip a byte and retry)\],
    /// pattern listed first for priority; state 1: byte 'a'..'a' -> 2 (the
    /// mandatory first repetition); state 2: split -> \[1 (loop for another
    /// `a`), 3 (exit)\], loop listed first for greedy priority; state 3:
    /// match; state 4: byte 0..255 -> 0 (consume any byte, then retry the
    /// unanchored entry).
    fn a_plus_unanchored() -> (Vec<u8>, Vec<u32>, Vec<u32>, Vec<u32>, Vec<u32>, u32) {
        (
            vec![TAG_SPLIT, TAG_BYTE, TAG_SPLIT, TAG_MATCH, TAG_BYTE],
            vec![0, u32::from(b'a'), 2, 0, 0],
            vec![2, u32::from(b'a'), 2, 0, 255],
            vec![0, 2, 0, 0, 0],
            vec![1, 4, 1, 3],
            0,
        )
    }

    /// `a+`, anchored: the mirrored pattern's reverse program, which
    /// `regexity_macros_impl::dfa::nfa::build`'s `unanchored: false`
    /// construction produces for the eager tier's reverse pass -- no
    /// self-restart, because [`super::find_start`] already begins at a fixed
    /// position and walks backward only as far as the pattern requires.
    ///
    /// state 0: byte 'a'..'a' -> 1; state 1: split -> \[0 (loop for another
    /// `a`), 2 (exit)\]; state 2: match.
    fn a_plus_anchored() -> (Vec<u8>, Vec<u32>, Vec<u32>, Vec<u32>, Vec<u32>, u32) {
        (
            vec![TAG_BYTE, TAG_SPLIT, TAG_MATCH],
            vec![u32::from(b'a'), 0, 0],
            vec![u32::from(b'a'), 2, 0],
            vec![1, 0, 0],
            vec![0, 2],
            0,
        )
    }

    fn classes_identity() -> [u8; 256] {
        let mut c = [0u8; 256];
        for (i, slot) in c.iter_mut().enumerate() {
            *slot = u8::try_from(i).unwrap();
        }
        c
    }

    #[test]
    fn one_or_more_matches_the_longest_run_from_the_leftmost_start() {
        let (f_tags, f_arg_a, f_arg_b, f_arg_c, f_splits, f_start) = a_plus_unanchored();
        let (r_tags, r_arg_a, r_arg_b, r_arg_c, r_splits, r_start) = a_plus_anchored();
        let classes = classes_identity();
        let forward = LazyDirTables {
            tags: &f_tags,
            arg_a: &f_arg_a,
            arg_b: &f_arg_b,
            arg_c: &f_arg_c,
            splits: &f_splits,
            start: f_start,
            classes: &classes,
            class_count: 256,
        };
        let reverse = LazyDirTables {
            tags: &r_tags,
            arg_a: &r_arg_a,
            arg_b: &r_arg_b,
            arg_c: &r_arg_c,
            splits: &r_splits,
            start: r_start,
            classes: &classes,
            class_count: 256,
        };
        let tables = LazyTables {
            forward,
            reverse,
            terminator: b'\n',
            quit_non_ascii: false,
        };
        // The leftmost run of one or more `a`s, not merely *a* run: greedy
        // means the whole "aaa" is reported, not just its first byte, and
        // caching a state's row must not make it fall down that priority
        // order any differently than a fresh computation would.
        assert_eq!(find_span(&tables, b"xxaaay", 0), Some((2, 5)));
        assert_eq!(find_span(&tables, b"xxx", 0), None);
    }

    #[test]
    fn packed_lazy_tables_are_explicitly_little_endian() {
        assert_eq!(
            decode_u32s::<2>(&[0x78, 0x56, 0x34, 0x12, 0, 0, 0, 0]),
            [0x1234_5678, 0]
        );
    }

    #[test]
    fn look_and_match_tags_are_reachable_constants() {
        // Exercises the constants directly so a future edit that renumbers
        // one without updating `PikeProgram::flat_arrays`'s encoding shows up
        // as a used-but-wrong value rather than dead code.
        assert_eq!(LOOK_START, 0);
        assert_eq!(LOOK_END, 1);
    }
}
