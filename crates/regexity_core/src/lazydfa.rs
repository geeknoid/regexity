//! Running the bounded lazy DFA backend (F2) over a haystack.
//!
//! The compiler emits native expansion and transition branches for each pattern.
//! This module caches the resulting state sets and byte transitions.
//! Cache misses call generated native code instead of decoding instructions.
//!
//! # Why lazy rather than eager or purely linear
//!
//! [`super::dfa`] enumerates every reachable subset-construction state at
//! *build* time, which is free to abandon on a blow-up but still bounds that
//! tier to patterns whose full reachable state count is itself small.
//! Native Pike state dispatch never determinizes at all, so it cannot blow up, but it
//! pays a fresh epsilon-closure walk on every byte, including bytes that
//! revisit a state it has already closed.
//!
//! This is the middle ground: a DFA state (an ordered, deduplicated set of
//! pending program positions, paired with the left-context class the search
//! is in) is interned when reached. Each byte-class transition is computed
//! only when used, then reused while their cache entries remain live. Unvisited
//! classes neither run a closure nor consume cache entries. When the cache
//! reaches its ceiling, discovering a new state clears the old entries and
//! admits that successor. No transition retains an ID from before the clear,
//! so hot states reached after a long prefix can still acquire cached rows.
//! See [`MAX_LAZY_CACHE_STATES`].
//!
//! # Two passes, not one, exactly as the eager tier
//!
//! A DFA state, lazy or eager, has forgotten the path it took to reach it, so
//! a forward pass can say where a match *ends* but not where it began.
//! [`native_find_end`] runs the forward program to get the end; [`native_find_start`] then
//! runs the *reverse* program (built from the mirrored pattern) backward from
//! there to get the start. The asymmetry between the two -- forward stops at
//! the first match in priority order, reverse keeps every alternative alive
//! and wants the furthest one, because the earliest start is the longest
//! reverse match -- is the same one [`super::dfa`]'s module docs describe, and
//! for the identical reason.

use core::array;
use core::mem;

use alloc::{collections::BTreeMap, vec, vec::Vec};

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

/// Generated native state operations used by the bounded transition cache.
#[doc(hidden)]
pub trait NativeLazyProgram {
    /// Number of compiled states.
    fn state_count(&self) -> usize;
    /// Entry state.
    fn start(&self) -> u32;
    /// Byte equivalence classes.
    fn classes(&self) -> &[u8; 256];
    /// Number of byte equivalence classes.
    fn class_count(&self) -> usize;
    /// Expand one state, returning whether it accepts.
    fn expand(&self, state: u32, closure: &mut NativeLazyClosure<'_>) -> bool;
    /// Consume a byte from a closed state.
    fn advance(&self, state: u32, byte: u8) -> Option<u32>;
}

/// Byte classification on one side of the current position.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct NativeLazyInput {
    /// Whether this side is the input edge in the search direction.
    pub edge: bool,
    /// Whether this side contains a word byte.
    pub word: bool,
    /// Whether this side contains a line terminator.
    pub terminator: bool,
}

/// Work lists and input context for generated epsilon-expansion code.
#[doc(hidden)]
#[derive(Debug)]
pub struct NativeLazyClosure<'a> {
    /// Pending states in reverse priority order.
    pub stack: &'a mut Vec<u32>,
    /// Closed consuming states.
    pub closed: &'a mut Vec<u32>,
    /// Classification before the current position in the search direction.
    pub previous: NativeLazyInput,
    /// Classification after the current position in the search direction.
    pub next: NativeLazyInput,
}

/// The most on-demand states one direction's cache may retain at once.
///
/// This is a code-size-and-memory judgement, not a proof, exactly like
/// `regexity_macros_impl::dfa::MAX_TABLE_BYTES` and
/// `regexity_macros_impl::dfa::pike::MAX_PIKE_STATES`: each discovered state
/// holds one `Vec<u32>` transition target per byte class, so worst-case memory
/// for one direction of one call is bounded by
/// `MAX_LAZY_CACHE_STATES * class_count * (average target-set length + 1)`
/// words. A pattern whose search visits more distinct states than this within
/// one call does not fail: a miss at capacity clears the old entries before
/// admitting the new state.
pub const MAX_LAZY_CACHE_STATES: usize = 2048;

const TRANS_UNCOMPUTED: u32 = u32::MAX;
const TRANS_MATCH_BIT: u32 = 1 << 31;
const TRANS_DEAD: u32 = 0x7FFF_FFFE;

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

/// One transition from an interned lazy-DFA state.
#[derive(Clone)]
enum Target {
    /// A state held by [`Cache::states`].
    Cached(usize),
    /// A pending state discovered after the cache reached its bound.
    Uncached { raw: Vec<u32>, prev_ctx: u8 },
    /// No NFA state remains active.
    Dead,
}

impl Target {
    fn is_dead(&self) -> bool {
        matches!(self, Self::Dead)
    }
}

#[derive(Debug)]
struct CachedState {
    raw: Vec<u32>,
    prev_ctx: u8,
    eoi_matched: Option<bool>,
}

/// The bounded lazy determinization cache.
#[derive(Debug)]
struct Cache {
    ids: [BTreeMap<Vec<u32>, usize>; 4],
    states: Vec<CachedState>,
    trans: Vec<u32>,
    reps: Vec<u8>,
    class_count: usize,
    start_ids: [Option<usize>; 4],
}

impl Cache {
    fn new(program: &impl NativeLazyProgram) -> Self {
        let class_count = program.class_count();
        Self {
            ids: array::from_fn(|_| BTreeMap::new()),
            states: Vec::new(),
            trans: Vec::new(),
            reps: first_byte_per_class(program.classes(), class_count),
            class_count,
            start_ids: [None; 4],
        }
    }

    fn intern(&mut self, raw: impl AsRef<[u32]>, prev_ctx: u8) -> Target {
        let raw = raw.as_ref();
        if raw.is_empty() {
            return Target::Dead;
        }
        let ids = &mut self.ids[usize::from(prev_ctx)];
        if let Some(&id) = ids.get(raw) {
            return Target::Cached(id);
        }
        if self.states.len() >= MAX_LAZY_CACHE_STATES {
            return Target::Uncached {
                raw: raw.to_vec(),
                prev_ctx,
            };
        }
        let id = self.states.len();
        ids.insert(raw.to_vec(), id);
        self.states.push(CachedState {
            raw: raw.to_vec(),
            prev_ctx,
            eoi_matched: None,
        });
        self.trans
            .resize((id + 1) * self.class_count, TRANS_UNCOMPUTED);
        Target::Cached(id)
    }

    /// Admit the successor, reporting whether every previous ID was invalidated.
    fn admit(&mut self, raw: impl AsRef<[u32]>, prev_ctx: u8) -> (Target, bool) {
        match self.intern(raw, prev_ctx) {
            Target::Uncached { raw, prev_ctx } => {
                for ids in &mut self.ids {
                    ids.clear();
                }
                self.states.clear();
                self.trans.clear();
                self.start_ids = [None; 4];
                (self.intern(raw, prev_ctx), true)
            }
            target => (target, false),
        }
    }

    #[inline]
    fn start_state(&mut self, start: u32, prev_ctx: u8) -> Target {
        let slot = usize::from(prev_ctx);
        if let Some(id) = self.start_ids[slot] {
            return Target::Cached(id);
        }
        let (target, _) = self.admit([start], prev_ctx);
        if let Target::Cached(id) = target {
            self.start_ids[slot] = Some(id);
        }
        target
    }
}

/// Scratch buffers reused across search calls, so a wide program's state count
/// is paid once in allocation rather than once per call or per byte.
#[derive(Debug)]
struct Scratch {
    visited: Vec<u32>,
    epoch: u32,
    stack: Vec<u32>,
    closed: Vec<u32>,
    next: Vec<u32>,
}

impl Scratch {
    fn new(dir: &impl NativeLazyProgram) -> Self {
        let n = dir.state_count();
        let initial_work = n.min(256);
        Self {
            visited: vec![0u32; n],
            epoch: 0,
            stack: Vec::with_capacity(initial_work),
            closed: Vec::with_capacity(initial_work),
            next: Vec::with_capacity(initial_work),
        }
    }

    #[inline]
    fn prepare(&mut self, state_count: usize) {
        if self.visited.len() < state_count {
            self.visited.resize(state_count, 0);
        }
    }

    fn next_epoch(&mut self) -> u32 {
        self.epoch = self.epoch.wrapping_add(1);
        if self.epoch == 0 {
            self.visited.fill(0);
            self.epoch = 1;
        }
        self.epoch
    }
}

/// Persistent transition cache for one [`NativeLazyProgram`] direction.
#[doc(hidden)]
#[derive(Debug)]
pub struct NativeLazyCache {
    cache: Cache,
}

impl NativeLazyCache {
    /// Allocates an empty transition cache sized to `program`'s byte classes.
    #[must_use]
    pub fn new(program: &impl NativeLazyProgram) -> Self {
        Self {
            cache: Cache::new(program),
        }
    }
}

/// Reusable scratch buffers shared across [`NativeLazyCache`] searches.
#[doc(hidden)]
#[derive(Debug)]
pub struct NativeLazyScratch {
    scratch: Scratch,
}

impl NativeLazyScratch {
    /// Allocates an empty scratch workspace that grows on demand.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            scratch: Scratch {
                visited: Vec::new(),
                epoch: 0,
                stack: Vec::new(),
                closed: Vec::new(),
                next: Vec::new(),
            },
        }
    }
}

impl Default for NativeLazyScratch {
    fn default() -> Self {
        Self::new()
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
/// context is described by `next`,
/// leaving the byte-consuming states it reaches, deduplicated and in priority
/// order, in `scratch.closed`.
///
/// Mirrors `Determinizer::closure` exactly, translated from a tree of
/// `State`s to generated native state branches: the same stack-based
/// depth-first walk with children pushed in reverse so they pop in priority
/// order, and the same truncation rule -- everything left on the stack when a
/// match is popped is strictly lower priority, so `truncate_on_match` (set
/// only for the forward pass's leftmost-first semantics) discards it exactly
/// as a backtracker would never have reached it.
fn closure(
    dir: &impl NativeLazyProgram,
    raw: &[u32],
    prev_ctx: u8,
    next: NativeLazyInput,
    truncate_on_match: bool,
    scratch: &mut Scratch,
) -> bool {
    let epoch = scratch.next_epoch();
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
        if dir.expand(
            id,
            &mut NativeLazyClosure {
                stack: &mut scratch.stack,
                closed: &mut scratch.closed,
                previous: NativeLazyInput {
                    edge: prev_ctx == PREV_START,
                    word: prev_ctx == PREV_WORD,
                    terminator: prev_ctx == PREV_TERMINATOR,
                },
                next,
            },
        ) {
            matched = true;
            if truncate_on_match {
                scratch.stack.clear();
            }
        }
    }
    matched
}

/// Consume `byte` from `scratch.closed`, leaving the deduplicated, priority-
/// ordered set of next pending states in `scratch.next`.
fn step(dir: &impl NativeLazyProgram, byte: u8, scratch: &mut Scratch) {
    let epoch = scratch.next_epoch();
    scratch.next.clear();
    // `scratch.closed` cannot be borrowed immutably while `scratch.next`/
    // `scratch.visited` are borrowed mutably from the same struct, so it is
    // taken out and put back, exactly as `super::dfa`'s eager determinizer
    // does around its own closure/step split.
    let closed = mem::take(&mut scratch.closed);
    for &id in &closed {
        if let Some(target) = dir.advance(id, byte)
            && scratch.visited[target as usize] != epoch
        {
            scratch.visited[target as usize] = epoch;
            scratch.next.push(target);
        }
    }
    scratch.closed = closed;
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

#[inline]
fn encode_transition(target: &Target, matched: bool, class_count: usize) -> u32 {
    let base = match target {
        Target::Cached(id) => {
            u32::try_from(*id * class_count).expect("cached lazy state offset fits in u31")
        }
        Target::Dead => TRANS_DEAD,
        Target::Uncached { .. } => unreachable!("uncached target is never stored in trans"),
    };
    if matched {
        base | TRANS_MATCH_BIT
    } else {
        base
    }
}

#[inline]
fn decode_transition(entry: u32, class_count: usize) -> (Target, bool) {
    let matched = entry & TRANS_MATCH_BIT != 0;
    let offset = entry & !TRANS_MATCH_BIT;
    let target = if offset == TRANS_DEAD {
        Target::Dead
    } else {
        Target::Cached((offset as usize) / class_count)
    };
    (target, matched)
}

#[inline]
fn skip_same_byte_forward(haystack: &[u8], mut pos: usize, byte: u8) -> usize {
    let word = u64::from_ne_bytes([byte; 8]);
    while pos + 8 <= haystack.len()
        && u64::from_ne_bytes(
            haystack[pos..pos + 8]
                .try_into()
                .expect("8-byte slice fits in [u8; 8]"),
        ) == word
    {
        pos += 8;
    }
    while pos < haystack.len() && haystack[pos] == byte {
        pos += 1;
    }
    pos
}

#[inline]
fn skip_same_byte_backward(haystack: &[u8], mut i: usize, floor: usize, byte: u8) -> usize {
    let word = u64::from_ne_bytes([byte; 8]);
    while i >= floor + 8
        && u64::from_ne_bytes(
            haystack[i - 8..i]
                .try_into()
                .expect("8-byte slice fits in [u8; 8]"),
        ) == word
    {
        i -= 8;
    }
    while i > floor && haystack[i - 1] == byte {
        i -= 1;
    }
    i
}

/// Follow one transition. Cached paths read a packed `u32` state id from the
/// flat transition table rather than cloning state vectors on every byte.
#[expect(
    clippy::too_many_arguments,
    reason = "the transition lookup needs every piece of a lazily-discovered DFA state's identity"
)]
fn transition(
    dir: &impl NativeLazyProgram,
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
            let slot = *id * cache.class_count + class;
            let entry = cache.trans[slot];
            if entry != TRANS_UNCOMPUTED {
                return decode_transition(entry, cache.class_count);
            }
            let representative = cache.reps[class];
            let cached = &cache.states[*id];
            let matched = closure(
                dir,
                &cached.raw,
                cached.prev_ctx,
                NativeLazyInput {
                    edge: false,
                    word: is_word_byte(representative),
                    terminator: representative == terminator,
                },
                truncate_on_match,
                scratch,
            );
            step(dir, representative, scratch);
            let (next, cleared) =
                cache.admit(&scratch.next, next_prev_ctx(representative, terminator));
            // Clearing invalidates the source ID as well as all its old edges.
            if !cleared {
                cache.trans[slot] = encode_transition(&next, matched, cache.class_count);
            }
            (next, matched)
        }
        Target::Uncached { raw, prev_ctx } => {
            let matched = closure(
                dir,
                raw,
                *prev_ctx,
                NativeLazyInput {
                    edge: false,
                    word: is_word_byte(byte),
                    terminator: byte == terminator,
                },
                truncate_on_match,
                scratch,
            );
            step(dir, byte, scratch);
            (
                cache
                    .admit(&scratch.next, next_prev_ctx(byte, terminator))
                    .0,
                matched,
            )
        }
        Target::Dead => (Target::Dead, false),
    }
}

/// Compute the end-of-input outcome only when requested, independently of byte
/// transitions. Retain it for interned states without growing the cache.
fn eoi_matched(
    dir: &impl NativeLazyProgram,
    cache: &mut Cache,
    state: &Target,
    truncate_on_match: bool,
    scratch: &mut Scratch,
) -> bool {
    let (raw, prev_ctx) = match state {
        Target::Cached(id) => {
            let cached = &cache.states[*id];
            if let Some(matched) = cached.eoi_matched {
                return matched;
            }
            (&cached.raw, cached.prev_ctx)
        }
        Target::Uncached { raw, prev_ctx } => (raw, *prev_ctx),
        Target::Dead => return false,
    };
    let matched = closure(
        dir,
        raw,
        prev_ctx,
        NativeLazyInput {
            edge: true,
            word: false,
            terminator: false,
        },
        truncate_on_match,
        scratch,
    );
    if let Target::Cached(id) = state {
        cache.states[*id].eoi_matched = Some(matched);
    }
    matched
}

/// Search a generated native program with a caller-owned transition cache.
#[doc(hidden)]
#[must_use]
pub fn native_find_end_cached(
    program: &impl NativeLazyProgram,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    cache: &mut NativeLazyCache,
    scratch: &mut NativeLazyScratch,
) -> LazyOutcome {
    scratch.scratch.prepare(program.state_count());
    find_end_cached(
        program,
        haystack,
        at,
        terminator,
        &mut cache.cache,
        &mut scratch.scratch,
    )
}

/// Search a generated native program with a bounded transition cache.
///
/// The unanchored program includes its own lowest-priority skip-and-retry
/// alternative, so this scans once rather than restarting at each position.
#[doc(hidden)]
#[must_use]
pub fn native_find_end(
    program: &impl NativeLazyProgram,
    haystack: &[u8],
    at: usize,
    terminator: u8,
) -> LazyOutcome {
    find_end_cached(
        program,
        haystack,
        at,
        terminator,
        &mut Cache::new(program),
        &mut Scratch::new(program),
    )
}

/// Reverse-search a generated native program with a caller-owned cache.
#[doc(hidden)]
#[must_use]
pub fn native_find_start_cached(
    program: &impl NativeLazyProgram,
    haystack: &[u8],
    end: usize,
    floor: usize,
    terminator: u8,
    cache: &mut NativeLazyCache,
    scratch: &mut NativeLazyScratch,
) -> LazyOutcome {
    assert!(
        end <= haystack.len(),
        "reverse search end past the end of the haystack"
    );
    if floor > end {
        return LazyOutcome::NoMatch;
    }
    scratch.scratch.prepare(program.state_count());
    find_start_cached::<false>(
        program,
        haystack,
        end,
        floor,
        terminator,
        &mut cache.cache,
        &mut scratch.scratch,
    )
}

/// Reverse-search a generated native program with a bounded transition cache.
///
/// The mirrored program walks backward from `end`, never before `floor`,
/// retaining the earliest accepting start.
#[doc(hidden)]
#[must_use]
pub fn native_find_start(
    program: &impl NativeLazyProgram,
    haystack: &[u8],
    end: usize,
    floor: usize,
    terminator: u8,
) -> LazyOutcome {
    assert!(
        end <= haystack.len(),
        "reverse search end past the end of the haystack"
    );
    if floor > end {
        return LazyOutcome::NoMatch;
    }
    find_start_cached::<false>(
        program,
        haystack,
        end,
        floor,
        terminator,
        &mut Cache::new(program),
        &mut Scratch::new(program),
    )
}

/// Stop native reverse search at the first accepting state, reusing a
/// caller-owned cache.
#[doc(hidden)]
#[must_use]
pub fn native_find_any_start_cached(
    program: &impl NativeLazyProgram,
    haystack: &[u8],
    end: usize,
    floor: usize,
    terminator: u8,
    cache: &mut NativeLazyCache,
    scratch: &mut NativeLazyScratch,
) -> LazyOutcome {
    assert!(
        end <= haystack.len(),
        "reverse search end past the end of the haystack"
    );
    if floor > end {
        return LazyOutcome::NoMatch;
    }
    scratch.scratch.prepare(program.state_count());
    find_start_cached::<true>(
        program,
        haystack,
        end,
        floor,
        terminator,
        &mut cache.cache,
        &mut scratch.scratch,
    )
}

/// Stop native reverse search at the first accepting state.
#[doc(hidden)]
#[must_use]
pub fn native_find_any_start(
    program: &impl NativeLazyProgram,
    haystack: &[u8],
    end: usize,
    floor: usize,
    terminator: u8,
) -> LazyOutcome {
    assert!(
        end <= haystack.len(),
        "reverse search end past the end of the haystack"
    );
    if floor > end {
        return LazyOutcome::NoMatch;
    }
    find_start_cached::<true>(
        program,
        haystack,
        end,
        floor,
        terminator,
        &mut Cache::new(program),
        &mut Scratch::new(program),
    )
}

/// Find a span through generated native forward and reverse programs.
#[doc(hidden)]
#[must_use]
pub fn native_find_span(
    forward: &impl NativeLazyProgram,
    reverse: &impl NativeLazyProgram,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    quit_non_ascii: bool,
) -> Option<(usize, usize)> {
    if at > haystack.len() || (quit_non_ascii && !haystack.is_ascii()) {
        return None;
    }
    let LazyOutcome::Found(end) = native_find_end(forward, haystack, at, terminator) else {
        return None;
    };
    match native_find_start(reverse, haystack, end, at, terminator) {
        LazyOutcome::Found(start) => Some((start, end)),
        LazyOutcome::NoMatch | LazyOutcome::Quit => None,
    }
}

/// Count non-overlapping non-empty matches of a generated native forward
/// program while reusing a caller-owned transition cache and scratch buffer.
#[doc(hidden)]
#[must_use]
pub fn native_count_nonempty_cached(
    program: &impl NativeLazyProgram,
    haystack: &[u8],
    min_len: usize,
    terminator: u8,
    cache: &mut NativeLazyCache,
    scratch: &mut NativeLazyScratch,
) -> usize {
    scratch.scratch.prepare(program.state_count());
    let mut count = 0usize;
    let mut from = 0usize;
    while haystack.len() - from >= min_len {
        match find_end_cached(
            program,
            haystack,
            from,
            terminator,
            &mut cache.cache,
            &mut scratch.scratch,
        ) {
            LazyOutcome::Found(end) => {
                debug_assert!(end > from);
                count += 1;
                from = end;
            }
            LazyOutcome::NoMatch | LazyOutcome::Quit => break,
        }
    }
    count
}

/// Count non-overlapping non-empty matches of a generated native forward
/// program while reusing one transition cache and scratch buffer across the
/// entire haystack.
#[doc(hidden)]
#[must_use]
pub fn native_count_nonempty(
    program: &impl NativeLazyProgram,
    haystack: &[u8],
    min_len: usize,
    terminator: u8,
) -> usize {
    let mut cache = NativeLazyCache::new(program);
    let mut scratch = NativeLazyScratch {
        scratch: Scratch::new(program),
    };
    native_count_nonempty_cached(
        program,
        haystack,
        min_len,
        terminator,
        &mut cache,
        &mut scratch,
    )
}

#[expect(
    clippy::too_many_lines,
    reason = "hot cached lazy-DFA loop keeps fast-path transitions inline"
)]
fn find_end_cached(
    dir: &impl NativeLazyProgram,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    cache: &mut Cache,
    scratch: &mut Scratch,
) -> LazyOutcome {
    if at > haystack.len() {
        return LazyOutcome::NoMatch;
    }
    let classes = dir.classes();
    let class_count = cache.class_count;
    let mut state = cache.start_state(dir.start(), prev_ctx_at(haystack, at, terminator));
    let mut last = LazyOutcome::NoMatch;
    let mut pos = at;
    loop {
        if let Target::Cached(mut id) = state {
            loop {
                let trans = cache.trans.as_slice();
                let mut offset = id * class_count;
                while pos < haystack.len() {
                    let byte = haystack[pos];
                    let class = usize::from(classes[usize::from(byte)]);
                    let entry = trans[offset + class];
                    if entry < TRANS_DEAD {
                        if entry as usize == offset {
                            pos = skip_same_byte_forward(haystack, pos + 1, byte);
                        } else {
                            offset = entry as usize;
                            pos += 1;
                        }
                        continue;
                    }
                    if entry == TRANS_UNCOMPUTED {
                        break;
                    }
                    if entry & TRANS_MATCH_BIT != 0 {
                        let next_offset = (entry & !TRANS_MATCH_BIT) as usize;
                        if next_offset == TRANS_DEAD as usize {
                            return LazyOutcome::Found(pos);
                        }
                        if next_offset == offset {
                            pos = skip_same_byte_forward(haystack, pos + 1, byte);
                            last = LazyOutcome::Found(pos - 1);
                        } else {
                            last = LazyOutcome::Found(pos);
                            offset = next_offset;
                            pos += 1;
                        }
                        continue;
                    }
                    return last;
                }
                id = offset / class_count;
                if pos >= haystack.len() {
                    if eoi_matched(dir, cache, &Target::Cached(id), true, scratch) {
                        last = LazyOutcome::Found(pos);
                    }
                    return last;
                }
                let byte = haystack[pos];
                let class = usize::from(classes[usize::from(byte)]);
                let (next, matched) = transition(
                    dir,
                    cache,
                    &Target::Cached(id),
                    class,
                    byte,
                    terminator,
                    true,
                    scratch,
                );
                if matched {
                    last = LazyOutcome::Found(pos);
                }
                match next {
                    Target::Cached(next_id) => {
                        id = next_id;
                        pos += 1;
                    }
                    Target::Dead => return last,
                    Target::Uncached { .. } => {
                        state = next;
                        pos += 1;
                        break;
                    }
                }
            }
            continue;
        }
        if pos >= haystack.len() {
            if eoi_matched(dir, cache, &state, true, scratch) {
                last = LazyOutcome::Found(pos);
            }
            break;
        }
        let byte = haystack[pos];
        let class = usize::from(classes[usize::from(byte)]);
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

#[expect(
    clippy::too_many_lines,
    reason = "hot cached reverse lazy-DFA loop keeps fast-path transitions inline"
)]
fn find_start_cached<const STOP_ON_MATCH: bool>(
    dir: &impl NativeLazyProgram,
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
    let classes = dir.classes();
    let class_count = cache.class_count;
    let mut state = cache.start_state(dir.start(), initial_prev_ctx);
    let mut last = LazyOutcome::NoMatch;
    let mut i = end;
    loop {
        if let Target::Cached(mut id) = state {
            loop {
                let trans = cache.trans.as_slice();
                let mut offset = id * class_count;
                while i > 0 {
                    let byte = haystack[i - 1];
                    let class = usize::from(classes[usize::from(byte)]);
                    let entry = trans[offset + class];
                    if entry < TRANS_DEAD {
                        if i == floor {
                            return last;
                        }
                        if entry as usize == offset {
                            i = skip_same_byte_backward(haystack, i - 1, floor, byte);
                        } else {
                            offset = entry as usize;
                            i -= 1;
                        }
                        continue;
                    }
                    if entry == TRANS_UNCOMPUTED {
                        break;
                    }
                    if entry & TRANS_MATCH_BIT != 0 {
                        if STOP_ON_MATCH {
                            return LazyOutcome::Found(i);
                        }
                        last = LazyOutcome::Found(i);
                        if i == floor {
                            return last;
                        }
                        let next_offset = (entry & !TRANS_MATCH_BIT) as usize;
                        if next_offset == TRANS_DEAD as usize {
                            return last;
                        }
                        if next_offset == offset {
                            i = skip_same_byte_backward(haystack, i - 1, floor, byte);
                            last = LazyOutcome::Found(i + 1);
                        } else {
                            offset = next_offset;
                            i -= 1;
                        }
                        continue;
                    }
                    return last;
                }
                id = offset / class_count;
                if i == 0 {
                    if eoi_matched(dir, cache, &Target::Cached(id), false, scratch) {
                        last = LazyOutcome::Found(0);
                    }
                    return last;
                }
                let byte = haystack[i - 1];
                let class = usize::from(classes[usize::from(byte)]);
                let (next, matched) = transition(
                    dir,
                    cache,
                    &Target::Cached(id),
                    class,
                    byte,
                    terminator,
                    false,
                    scratch,
                );
                if matched {
                    if STOP_ON_MATCH {
                        return LazyOutcome::Found(i);
                    }
                    last = LazyOutcome::Found(i);
                }
                if i == floor {
                    return last;
                }
                match next {
                    Target::Cached(next_id) => {
                        id = next_id;
                        i -= 1;
                    }
                    Target::Dead => return last,
                    Target::Uncached { .. } => {
                        state = next;
                        i -= 1;
                        break;
                    }
                }
            }
            continue;
        }
        if i == 0 {
            if eoi_matched(dir, cache, &state, false, scratch) {
                last = LazyOutcome::Found(0);
            }
            return last;
        }
        let byte = haystack[i - 1];
        let class = usize::from(classes[usize::from(byte)]);
        let (next, matched) =
            transition(dir, cache, &state, class, byte, terminator, false, scratch);
        if matched {
            if STOP_ON_MATCH {
                return LazyOutcome::Found(i);
            }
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

#[cfg(test)]
mod tests {
    use core::iter;

    use super::{
        Cache, LazyOutcome, MAX_LAZY_CACHE_STATES, NativeLazyCache, NativeLazyClosure,
        NativeLazyProgram, NativeLazyScratch, PREV_START, PREV_WORD, Scratch, TRANS_UNCOMPUTED,
        Target, closure, eoi_matched, native_count_nonempty_cached, native_find_any_start,
        native_find_any_start_cached, native_find_span, native_find_start, step, transition,
    };

    const CLASSES: [u8; 256] = {
        let mut classes = [0; 256];
        let mut byte = 0;
        while byte < classes.len() {
            classes[byte] = byte as u8;
            byte += 1;
        }
        classes
    };

    struct APlus {
        unanchored: bool,
    }

    impl NativeLazyProgram for APlus {
        fn state_count(&self) -> usize {
            if self.unanchored { 5 } else { 3 }
        }
        fn start(&self) -> u32 {
            if self.unanchored { 3 } else { 0 }
        }
        fn classes(&self) -> &[u8; 256] {
            &CLASSES
        }
        fn class_count(&self) -> usize {
            256
        }
        fn expand(&self, state: u32, closure: &mut NativeLazyClosure<'_>) -> bool {
            match state {
                0 | 4 => closure.closed.push(state),
                1 => closure.stack.extend([2, 0]),
                2 => return true,
                3 => closure.stack.extend([4, 0]),
                _ => unreachable!(),
            }
            false
        }
        fn advance(&self, state: u32, byte: u8) -> Option<u32> {
            match state {
                0 if byte == b'a' => Some(1),
                4 => Some(3),
                _ => None,
            }
        }
    }

    struct WideSplit {
        width: u32,
    }

    impl NativeLazyProgram for WideSplit {
        fn state_count(&self) -> usize {
            self.width as usize + 2
        }
        fn start(&self) -> u32 {
            0
        }
        fn classes(&self) -> &[u8; 256] {
            &CLASSES
        }
        fn class_count(&self) -> usize {
            256
        }
        fn expand(&self, state: u32, closure: &mut NativeLazyClosure<'_>) -> bool {
            if state == 0 {
                closure.stack.extend([1, 0]);
                closure
                    .stack
                    .extend((self.width / 2 + 1..=self.width).rev());
                closure.stack.push(self.width + 1);
                closure.stack.extend((1..=self.width / 2).rev());
            } else if state == self.width + 1 {
                return true;
            } else {
                closure.closed.push(state);
            }
            false
        }
        fn advance(&self, _state: u32, _byte: u8) -> Option<u32> {
            Some(0)
        }
    }

    struct CacheCeiling;

    impl NativeLazyProgram for CacheCeiling {
        fn state_count(&self) -> usize {
            MAX_LAZY_CACHE_STATES + 1
        }
        fn start(&self) -> u32 {
            0
        }
        fn classes(&self) -> &[u8; 256] {
            &CLASSES
        }
        fn class_count(&self) -> usize {
            256
        }
        fn expand(&self, state: u32, closure: &mut NativeLazyClosure<'_>) -> bool {
            if state as usize == MAX_LAZY_CACHE_STATES {
                return true;
            }
            closure.closed.push(state);
            false
        }
        fn advance(&self, _state: u32, byte: u8) -> Option<u32> {
            (byte == b'a').then_some(MAX_LAZY_CACHE_STATES as u32)
        }
    }

    struct PrefixLoop {
        prefix: u32,
    }

    impl NativeLazyProgram for PrefixLoop {
        fn state_count(&self) -> usize {
            self.prefix as usize + 3
        }
        fn start(&self) -> u32 {
            0
        }
        fn classes(&self) -> &[u8; 256] {
            &CLASSES
        }
        fn class_count(&self) -> usize {
            256
        }
        fn expand(&self, state: u32, closure: &mut NativeLazyClosure<'_>) -> bool {
            if state == self.prefix {
                closure.stack.extend([self.prefix + 2, self.prefix + 1]);
            } else if state == self.prefix + 2 {
                return true;
            } else {
                closure.closed.push(state);
            }
            false
        }
        fn advance(&self, state: u32, byte: u8) -> Option<u32> {
            if state < self.prefix && byte == b'a' {
                Some(state + 1)
            } else if state == self.prefix + 1 && byte == b'b' {
                Some(self.prefix)
            } else {
                None
            }
        }
    }

    struct Empty;

    impl NativeLazyProgram for Empty {
        fn state_count(&self) -> usize {
            1
        }
        fn start(&self) -> u32 {
            0
        }
        fn classes(&self) -> &[u8; 256] {
            &CLASSES
        }
        fn class_count(&self) -> usize {
            256
        }
        fn expand(&self, _state: u32, _closure: &mut NativeLazyClosure<'_>) -> bool {
            true
        }
        fn advance(&self, _state: u32, _byte: u8) -> Option<u32> {
            None
        }
    }

    #[test]
    fn borrowed_intern_hits_preserve_order_context_and_full_budget() {
        let dir = APlus { unanchored: false };
        let mut cache = Cache::new(&dir);
        let mut raw = vec![7, 3, 7];
        for context in 0..4u8 {
            assert!(matches!(
                cache.intern(raw.as_slice(), context),
                Target::Cached(id) if id == usize::from(context)
            ));
            assert!(matches!(
                cache.intern([7, 3, 7], context),
                Target::Cached(id) if id == usize::from(context)
            ));
            assert_eq!(cache.states[usize::from(context)].raw, raw);
            assert_eq!(cache.states[usize::from(context)].prev_ctx, context);
            assert_eq!(
                cache.ids[usize::from(context)].get(raw.as_slice()),
                Some(&usize::from(context))
            );
        }
        raw[0] = 99;
        assert_eq!(cache.states[0].raw, [7, 3, 7]);
        assert!(matches!(cache.intern([3, 7, 7], 0), Target::Cached(4)));
        while cache.states.len() < MAX_LAZY_CACHE_STATES {
            let id = u32::try_from(cache.states.len()).expect("cache state count fits in u32");
            assert!(matches!(cache.intern([id], 0), Target::Cached(_)));
        }
        for context in 0..4u8 {
            assert!(matches!(
                cache.intern([7, 3, 7], context),
                Target::Cached(id) if id == usize::from(context)
            ));
            assert!(matches!(cache.intern([], context), Target::Dead));
            assert!(matches!(
                cache.intern([999, 3], context),
                Target::Uncached { raw, prev_ctx } if raw == [999, 3] && prev_ctx == context
            ));
        }
        assert_eq!(cache.states.len(), MAX_LAZY_CACHE_STATES);
        assert_eq!(
            cache
                .ids
                .iter()
                .map(alloc::collections::BTreeMap::len)
                .sum::<usize>(),
            MAX_LAZY_CACHE_STATES
        );
    }

    #[test]
    fn one_or_more_matches_the_longest_run_from_the_leftmost_start() {
        let forward = APlus { unanchored: true };
        let reverse = APlus { unanchored: false };
        assert_eq!(
            native_find_span(&forward, &reverse, b"xxaaay", 0, b'\n', false),
            Some((2, 5))
        );
        assert_eq!(
            native_find_span(&forward, &reverse, b"xxx", 0, b'\n', false),
            None
        );
    }

    #[test]
    fn wide_split_closure_preserves_order_truncation_and_cycles() {
        for width in [1, 512, 4096] {
            let dir = WideSplit { width };
            let mut scratch = Scratch::new(&dir);
            scratch.stack = Vec::new();
            for truncate in [false, true] {
                assert!(closure(
                    &dir,
                    &[0],
                    PREV_START,
                    super::NativeLazyInput {
                        edge: false,
                        word: false,
                        terminator: false,
                    },
                    truncate,
                    &mut scratch,
                ));
                let expected: Vec<u32> = (1..=if truncate { width / 2 } else { width }).collect();
                assert_eq!(scratch.closed, expected);
                assert!(scratch.stack.is_empty());
            }
        }
    }

    #[test]
    fn transition_discovers_only_the_requested_class_and_preserves_eoi() {
        let dir = APlus { unanchored: false };
        let mut cache = Cache::new(&dir);
        let mut scratch = Scratch::new(&dir);
        let initial = cache.intern(vec![dir.start()], PREV_START);
        let epoch = scratch.epoch;
        let (next, matched) = transition(
            &dir,
            &mut cache,
            &initial,
            usize::from(b'a'),
            b'a',
            b'\n',
            false,
            &mut scratch,
        );
        assert!(!matched);
        assert_eq!(scratch.epoch, epoch + 2);
        assert!(matches!(next, Target::Cached(_)));
        assert_eq!(cache.states.len(), 2);
        let row0 = &cache.trans[..cache.class_count];
        assert_eq!(
            row0.iter()
                .filter(|&&entry| entry != TRANS_UNCOMPUTED)
                .count(),
            1
        );
        assert_ne!(row0[usize::from(b'a')], TRANS_UNCOMPUTED);
        assert!(cache.states.iter().all(|state| state.eoi_matched.is_none()));
        let epoch = scratch.epoch;
        let (cached_next, matched) = transition(
            &dir,
            &mut cache,
            &initial,
            usize::from(b'a'),
            b'a',
            b'\n',
            false,
            &mut scratch,
        );
        assert!(!matched);
        assert!(matches!((&next, cached_next),
            (Target::Cached(expected), Target::Cached(actual)) if *expected == actual));
        assert_eq!(scratch.epoch, epoch);
        assert!(eoi_matched(&dir, &mut cache, &next, false, &mut scratch));
        let row1 = &cache.trans[cache.class_count..2 * cache.class_count];
        assert!(row1.iter().all(|&entry| entry == TRANS_UNCOMPUTED));
        assert_eq!(cache.states[1].eoi_matched, Some(true));
        let epoch = scratch.epoch;
        assert!(eoi_matched(&dir, &mut cache, &next, false, &mut scratch));
        assert_eq!(scratch.epoch, epoch);
        assert!(!eoi_matched(
            &dir,
            &mut cache,
            &initial,
            false,
            &mut scratch
        ));
        assert_eq!(cache.states[0].eoi_matched, Some(false));
        let epoch = scratch.epoch;
        assert!(!eoi_matched(
            &dir,
            &mut cache,
            &initial,
            false,
            &mut scratch
        ));
        assert_eq!(scratch.epoch, epoch);
        let (dead, matched) = transition(
            &dir,
            &mut cache,
            &initial,
            usize::from(b'b'),
            b'b',
            b'\n',
            false,
            &mut scratch,
        );
        assert!(dead.is_dead());
        assert!(!matched);
        assert_eq!(cache.states.len(), 2);
        let (_, matched) = transition(
            &dir,
            &mut cache,
            &next,
            usize::from(b'a'),
            b'a',
            b'\n',
            false,
            &mut scratch,
        );
        assert!(matched);
        let epoch = scratch.epoch;
        assert!(eoi_matched(&dir, &mut cache, &next, false, &mut scratch));
        assert_eq!(scratch.epoch, epoch);
        assert_eq!(cache.states.len(), 2);
    }

    #[test]
    fn on_demand_transitions_admit_successors_at_the_ceiling() {
        let dir = CacheCeiling;
        let mut cache = Cache::new(&dir);
        for state in 0..MAX_LAZY_CACHE_STATES {
            assert!(matches!(
                cache.intern(
                    vec![u32::try_from(state).expect("cache state index fits in u32")],
                    PREV_WORD
                ),
                Target::Cached(_)
            ));
        }
        let initial = cache.intern(vec![0], PREV_START);
        assert!(matches!(initial, Target::Uncached { .. }));
        let mut scratch = Scratch::new(&dir);
        let (next, matched) = transition(
            &dir,
            &mut cache,
            &initial,
            usize::from(b'a'),
            b'a',
            b'\n',
            false,
            &mut scratch,
        );
        assert!(!matched);
        assert!(matches!(next, Target::Cached(0)));
        assert!(eoi_matched(&dir, &mut cache, &next, false, &mut scratch));
        assert_eq!(cache.states.len(), 1);
        assert!(
            cache.trans[..cache.class_count]
                .iter()
                .all(|&entry| entry == TRANS_UNCOMPUTED)
        );
        assert_eq!(cache.states[0].eoi_matched, Some(true));
    }

    #[test]
    fn saturated_prefix_still_caches_the_hot_loop() {
        for prefix in [
            MAX_LAZY_CACHE_STATES - 2,
            MAX_LAZY_CACHE_STATES - 1,
            MAX_LAZY_CACHE_STATES,
            MAX_LAZY_CACHE_STATES + 44,
            MAX_LAZY_CACHE_STATES * 2,
        ] {
            let dir = PrefixLoop {
                prefix: u32::try_from(prefix).expect("test prefix length fits in u32"),
            };
            let mut cache = Cache::new(&dir);
            let mut scratch = Scratch::new(&dir);
            let mut state = cache.intern([0], PREV_START);
            for byte in iter::repeat_n(b'a', prefix).chain([b'b'; 2]) {
                (state, _) = transition(
                    &dir,
                    &mut cache,
                    &state,
                    usize::from(byte),
                    byte,
                    b'\n',
                    true,
                    &mut scratch,
                );
                assert!(cache.states.len() <= MAX_LAZY_CACHE_STATES);
            }
            let epoch = scratch.epoch;
            for _ in 0..4096 {
                let (next, matched) = transition(
                    &dir,
                    &mut cache,
                    &state,
                    usize::from(b'b'),
                    b'b',
                    b'\n',
                    true,
                    &mut scratch,
                );
                assert!(matched);
                state = next;
            }
            assert_eq!(scratch.epoch, epoch, "prefix length {prefix}");
            assert!(eoi_matched(&dir, &mut cache, &state, true, &mut scratch));
        }
    }

    #[test]
    fn persistent_cache_reuses_transitions_across_calls() {
        let forward = APlus { unanchored: true };
        let mut cache = NativeLazyCache::new(&forward);
        let mut scratch = NativeLazyScratch::new();
        assert_eq!(
            native_count_nonempty_cached(&forward, b"xxaaayaa", 1, b'\n', &mut cache, &mut scratch),
            2
        );
        let warmed_epoch = scratch.scratch.epoch;
        assert_eq!(
            native_count_nonempty_cached(&forward, b"xxaaayaa", 1, b'\n', &mut cache, &mut scratch),
            2
        );
        assert_eq!(scratch.scratch.epoch, warmed_epoch);

        let reverse = APlus { unanchored: false };
        let mut rev_cache = NativeLazyCache::new(&reverse);
        assert_eq!(
            native_find_any_start_cached(
                &reverse,
                b"xxaaay",
                5,
                0,
                b'\n',
                &mut rev_cache,
                &mut scratch
            ),
            LazyOutcome::Found(4)
        );
        let rev_epoch = scratch.scratch.epoch;
        assert_eq!(
            native_find_any_start_cached(
                &reverse,
                b"xxaaay",
                5,
                0,
                b'\n',
                &mut rev_cache,
                &mut scratch
            ),
            LazyOutcome::Found(4)
        );
        assert_eq!(scratch.scratch.epoch, rev_epoch);
    }

    #[test]
    fn scratch_epoch_wrap_clears_old_visits() {
        let dir = APlus { unanchored: false };
        let start = dir.start();
        let mut scratch = Scratch::new(&dir);
        scratch.visited.fill(1);
        scratch.epoch = u32::MAX;
        assert!(!closure(
            &dir,
            &[start],
            PREV_START,
            super::NativeLazyInput {
                edge: false,
                word: true,
                terminator: false,
            },
            true,
            &mut scratch,
        ));
        assert_eq!(scratch.closed, [start]);
        step(&dir, b'a', &mut scratch);
        assert_eq!(scratch.next, [1]);
    }

    #[test]
    fn reverse_existence_stops_before_leftmost_start_without_changing_span_search() {
        let dir = APlus { unanchored: false };
        assert_eq!(
            native_find_start(&dir, b"xxaaa", 5, 0, b'\n'),
            LazyOutcome::Found(2)
        );
        assert_eq!(
            native_find_any_start(&dir, b"xxaaa", 5, 0, b'\n'),
            LazyOutcome::Found(4)
        );
        assert_eq!(
            native_find_start(&dir, b"xxaaa", 5, 3, b'\n'),
            LazyOutcome::Found(3)
        );
        assert_eq!(
            native_find_any_start(&dir, b"xxaaa", 5, 3, b'\n'),
            LazyOutcome::Found(4)
        );
        assert_eq!(
            native_find_any_start(&dir, b"xxaaa", 5, 5, b'\n'),
            LazyOutcome::NoMatch
        );
        assert_eq!(
            native_find_any_start(&dir, b"xxxxx", 5, 0, b'\n'),
            LazyOutcome::NoMatch
        );
        assert_eq!(
            native_find_any_start(&dir, b"", 0, 0, b'\n'),
            LazyOutcome::NoMatch
        );
        assert_eq!(
            native_find_any_start(&Empty, b"", 0, 0, b'\n'),
            LazyOutcome::Found(0)
        );
        assert_eq!(
            native_find_any_start(&Empty, b"x", 1, 1, b'\n'),
            LazyOutcome::Found(1)
        );
    }
}
