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

/// Repeated searches with input-bound eligibility and direction-bound workspaces.
///
/// Both determinization caches stay bounded and are allocated only when their
/// direction is searched. The full input is retained for assertion context.
pub struct LazySession<'tables, 'haystack> {
    tables: LazyTables<'tables>,
    haystack: &'haystack [u8],
    ascii: Option<bool>,
    forward: Option<(Cache, Scratch)>,
    reverse: Option<(Cache, Scratch)>,
}

impl core::fmt::Debug for LazySession<'_, '_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("LazySession")
            .field("tables", &self.tables)
            .field("haystack", &self.haystack)
            .finish_non_exhaustive()
    }
}

impl<'tables, 'haystack> LazySession<'tables, 'haystack> {
    /// Bind the program and original input without scanning or allocating.
    #[must_use]
    pub fn new(tables: LazyTables<'tables>, haystack: &'haystack [u8]) -> Self {
        Self {
            tables,
            haystack,
            ascii: None,
            forward: None,
            reverse: None,
        }
    }

    fn eligible(&mut self) -> bool {
        !self.tables.quit_non_ascii
            || *self.ascii.get_or_insert_with(|| self.haystack.is_ascii())
    }

    /// Find a forward end, retaining its bounded cache for the next search.
    #[must_use]
    pub fn find_end(&mut self, at: usize) -> LazyOutcome {
        if !self.eligible() {
            return LazyOutcome::Quit;
        }
        if at > self.haystack.len() {
            return LazyOutcome::NoMatch;
        }
        let dir = &self.tables.forward;
        let (cache, scratch) = self
            .forward
            .get_or_insert_with(|| (Cache::new(), Scratch::new(dir)));
        find_end_cached(dir, self.haystack, at, self.tables.terminator, cache, scratch)
    }

    /// Find the earliest reverse start, retaining the reverse cache.
    #[must_use]
    pub fn find_start(&mut self, end: usize, floor: usize) -> LazyOutcome {
        self.reverse_start::<false>(end, floor)
    }

    /// Find any reverse start without changing the reverse cache's match policy.
    #[must_use]
    pub fn find_any_start(&mut self, end: usize, floor: usize) -> LazyOutcome {
        self.reverse_start::<true>(end, floor)
    }

    fn reverse_start<const EARLY: bool>(&mut self, end: usize, floor: usize) -> LazyOutcome {
        if !self.eligible() {
            return LazyOutcome::Quit;
        }
        let dir = &self.tables.reverse;
        let (cache, scratch) = self
            .reverse
            .get_or_insert_with(|| (Cache::new(), Scratch::new(dir)));
        find_start_cached::<EARLY>(
            dir, self.haystack, end, floor, self.tables.terminator, cache, scratch,
        )
    }

    /// Find the next span while sharing eligibility and both bounded workspaces.
    #[must_use]
    pub fn try_find_span(&mut self, at: usize) -> LazySpanOutcome {
        let end = match self.find_end(at) {
            LazyOutcome::Found(end) => end,
            LazyOutcome::NoMatch => return LazySpanOutcome::NoMatch,
            LazyOutcome::Quit => return LazySpanOutcome::Quit,
        };
        match self.find_start(end, at) {
            LazyOutcome::Found(start) => LazySpanOutcome::Found(start, end),
            LazyOutcome::NoMatch => LazySpanOutcome::NoMatch,
            LazyOutcome::Quit => LazySpanOutcome::Quit,
        }
    }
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

/// One cache entry: a target state id and match flag per byte class.
struct Row {
    class: Vec<Option<(Target, bool)>>,
}

struct CachedState {
    raw: Vec<u32>,
    prev_ctx: u8,
    row: Option<Row>,
    eoi_matched: Option<bool>,
}

/// The bounded, per-call lazy determinization cache.
struct Cache {
    ids: [BTreeMap<Vec<u32>, usize>; 4],
    states: Vec<CachedState>,
}

impl Cache {
    fn new() -> Self {
        Self {
            ids: core::array::from_fn(|_| BTreeMap::new()),
            states: Vec::new(),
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
            row: None,
            eoi_matched: None,
        });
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
                (self.intern(raw, prev_ctx), true)
            }
            target => (target, false),
        }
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

    fn next_epoch(&mut self) -> u32 {
        self.epoch = self.epoch.wrapping_add(1);
        if self.epoch == 0 {
            self.visited.fill(0);
            self.epoch = 1;
        }
        self.epoch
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
        match dir.tags[idx] {
            TAG_BYTE => scratch.closed.push(id),
            TAG_SPLIT => {
                let off = dir.arg_a[idx] as usize;
                let len = dir.arg_b[idx] as usize;
                scratch
                    .stack
                    .extend(dir.splits[off..off + len].iter().rev().copied());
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
    let epoch = scratch.next_epoch();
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

fn next_prev_ctx(byte: u8, terminator: u8) -> u8 {
    if byte == terminator {
        PREV_TERMINATOR
    } else if is_word_byte(byte) {
        PREV_WORD
    } else {
        PREV_OTHER
    }
}

/// Allocate a row without discovering targets for unvisited byte classes.
fn ensure_row(cache: &mut Cache, id: usize, class_count: usize) {
    if cache.states[id].row.is_some() {
        return;
    }
    cache.states[id].row = Some(Row {
        class: vec![None; class_count],
    });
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
            ensure_row(cache, *id, scratch.reps.len());
            if let Some(transition) = &cache.states[*id]
                .row
                .as_ref()
                .expect("row initialized above")
                .class[class]
            {
                return transition.clone();
            }
            let representative = scratch.reps[class];
            let cached = &cache.states[*id];
            let matched = closure(
                dir,
                &cached.raw,
                cached.prev_ctx,
                is_word_byte(representative),
                representative == terminator,
                false,
                truncate_on_match,
                scratch,
            );
            step(dir, representative, scratch);
            let (next, cleared) =
                cache.admit(&scratch.next, next_prev_ctx(representative, terminator));
            // Clearing invalidates the source ID as well as all its old edges.
            if !cleared {
                cache.states[*id]
                    .row
                    .as_mut()
                    .expect("row initialized above")
                    .class[class] = Some((next.clone(), matched));
            }
            (next, matched)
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
                cache.admit(&scratch.next, next_prev_ctx(byte, terminator)).0,
                matched,
            )
        }
        Target::Dead => (Target::Dead, false),
    }
}

/// Compute the end-of-input outcome only when requested, independently of byte
/// transitions. Retain it for interned states without growing the cache.
fn eoi_matched(
    dir: &LazyDirTables<'_>,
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
        false,
        false,
        true,
        truncate_on_match,
        scratch,
    );
    if let Target::Cached(id) = state {
        cache.states[*id].eoi_matched = Some(matched);
    }
    matched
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
    let mut state = cache.admit([dir.start], prev_ctx_at(haystack, at, terminator)).0;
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
    find_start_cached::<false>(
        dir,
        haystack,
        end,
        floor,
        terminator,
        &mut Cache::new(),
        &mut Scratch::new(dir),
    )
}

/// Find any start of a match ending at `end`, without finding the leftmost one.
///
/// The reverse program and bounds have the same contract as [`find_start`].
/// This stops at the first accepting reverse position, for operations that
/// do not publish a span or captures.
#[doc(hidden)]
#[must_use]
pub fn find_any_start(
    dir: &LazyDirTables<'_>,
    haystack: &[u8],
    end: usize,
    floor: usize,
    terminator: u8,
) -> LazyOutcome {
    find_start_cached::<true>(
        dir,
        haystack,
        end,
        floor,
        terminator,
        &mut Cache::new(),
        &mut Scratch::new(dir),
    )
}

fn find_start_cached<const STOP_ON_MATCH: bool>(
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
    let mut state = cache.admit([dir.start], initial_prev_ctx).0;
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

/// Run both passes and return the span of the leftmost match at or after
/// `at`. The generated code calls this rather than the two passes directly,
/// exactly as `super::dfa::find_span` is the one call site the emitted table
/// walk uses.
#[must_use]
pub fn find_span(tables: &LazyTables<'_>, haystack: &[u8], at: usize) -> Option<(usize, usize)> {
    match try_find_span(tables, haystack, at) {
        LazySpanOutcome::Found(start, end) => Some((start, end)),
        LazySpanOutcome::NoMatch | LazySpanOutcome::Quit => None,
    }
}

/// Run both passes while preserving whether the search declined the haystack.
#[must_use]
pub fn try_find_span(tables: &LazyTables<'_>, haystack: &[u8], at: usize) -> LazySpanOutcome {
    LazySession::new(*tables, haystack).try_find_span(at)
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
        Cache, LOOK_END, LOOK_START, LazyDirTables, LazyOutcome, LazyTables, MAX_LAZY_CACHE_STATES,
        PREV_START, PREV_WORD, Scratch, TAG_BYTE, TAG_MATCH, TAG_SPLIT, Target, closure,
        decode_u32s, eoi_matched, find_any_start, find_span, find_start, step, transition,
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
    fn borrowed_intern_hits_preserve_order_context_and_full_budget() {
        let mut cache = Cache::new();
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
            let id = u32::try_from(cache.states.len()).unwrap();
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
    fn wide_split_closure_preserves_order_truncation_and_cycles() {
        let classes = classes_identity();
        for width in [1, 512, 4096] {
            let mut tags = vec![TAG_BYTE; width + 2];
            tags[0] = TAG_SPLIT;
            tags[width + 1] = TAG_MATCH;
            let mut splits: Vec<u32> = (1..=width / 2)
                .map(|id| u32::try_from(id).unwrap())
                .collect();
            splits.push(u32::try_from(width + 1).unwrap());
            splits.extend((width / 2 + 1..=width).map(|id| u32::try_from(id).unwrap()));
            splits.extend([0, 1]);
            let arg_a = vec![0; tags.len()];
            let mut arg_b = vec![0; tags.len()];
            arg_b[0] = u32::try_from(splits.len()).unwrap();
            let arg_c = vec![0; tags.len()];
            let dir = LazyDirTables {
                tags: &tags,
                arg_a: &arg_a,
                arg_b: &arg_b,
                arg_c: &arg_c,
                splits: &splits,
                start: 0,
                classes: &classes,
                class_count: 256,
            };
            let mut scratch = Scratch::new(&dir);
            scratch.stack = Vec::new();
            for truncate in [false, true] {
                assert!(closure(
                    &dir,
                    &[0],
                    PREV_START,
                    false,
                    false,
                    false,
                    truncate,
                    &mut scratch,
                ));
                let expected: Vec<u32> = (1..=if truncate { width / 2 } else { width })
                    .map(|id| u32::try_from(id).unwrap())
                    .collect();
                assert_eq!(scratch.closed, expected);
                assert!(scratch.stack.is_empty());
            }
        }
    }

    #[test]
    fn transition_discovers_only_the_requested_class_and_preserves_eoi() {
        let (tags, arg_a, arg_b, arg_c, splits, start) = a_plus_anchored();
        let classes = classes_identity();
        let dir = LazyDirTables {
            tags: &tags,
            arg_a: &arg_a,
            arg_b: &arg_b,
            arg_c: &arg_c,
            splits: &splits,
            start,
            classes: &classes,
            class_count: 256,
        };
        let mut cache = Cache::new();
        let mut scratch = Scratch::new(&dir);
        let initial = cache.intern(vec![start], PREV_START);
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
        let row = cache.states[0].row.as_ref().unwrap();
        assert_eq!(row.class.iter().filter(|entry| entry.is_some()).count(), 1);
        assert!(row.class[usize::from(b'a')].is_some());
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
        assert!(cache.states[1].row.is_none());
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
        let mut tags = vec![TAG_BYTE; MAX_LAZY_CACHE_STATES];
        tags.push(TAG_MATCH);
        let arg_a = vec![u32::from(b'a'); tags.len()];
        let arg_b = arg_a.clone();
        let arg_c = vec![u32::try_from(MAX_LAZY_CACHE_STATES).unwrap(); tags.len()];
        let classes = classes_identity();
        let dir = LazyDirTables {
            tags: &tags,
            arg_a: &arg_a,
            arg_b: &arg_b,
            arg_c: &arg_c,
            splits: &[],
            start: 0,
            classes: &classes,
            class_count: 256,
        };
        let mut cache = Cache::new();
        for state in 0..MAX_LAZY_CACHE_STATES {
            assert!(matches!(
                cache.intern(vec![u32::try_from(state).unwrap()], PREV_WORD),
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
        assert!(cache.states.iter().all(|state| state.row.is_none()));
        assert_eq!(cache.states[0].eoi_matched, Some(true));
    }

    #[test]
    fn saturated_prefix_still_caches_the_hot_loop() {
        for prefix in [254usize, 255, 256, 300, 768] {
            let mut tags = vec![TAG_BYTE; prefix + 3];
            tags[prefix] = TAG_SPLIT;
            tags[prefix + 2] = TAG_MATCH;
            let mut arg_a = vec![u32::from(b'a'); tags.len()];
            let mut arg_b = arg_a.clone();
            let mut arg_c: Vec<u32> = (1..=tags.len())
                .map(|id| u32::try_from(id).unwrap())
                .collect();
            arg_a[prefix] = 0;
            arg_b[prefix] = 2;
            arg_a[prefix + 1] = u32::from(b'b');
            arg_b[prefix + 1] = u32::from(b'b');
            arg_c[prefix + 1] = u32::try_from(prefix).unwrap();
            let splits = [
                u32::try_from(prefix + 1).unwrap(),
                u32::try_from(prefix + 2).unwrap(),
            ];
            let classes = classes_identity();
            let dir = LazyDirTables {
                tags: &tags,
                arg_a: &arg_a,
                arg_b: &arg_b,
                arg_c: &arg_c,
                splits: &splits,
                start: 0,
                classes: &classes,
                class_count: 256,
            };
            let mut cache = Cache::new();
            let mut scratch = Scratch::new(&dir);
            let mut state = cache.intern([0], PREV_START);
            for byte in core::iter::repeat_n(b'a', prefix).chain([b'b'; 2]) {
                (state, _) = transition(
                    &dir, &mut cache, &state, usize::from(byte), byte, b'\n', true,
                    &mut scratch,
                );
                assert!(cache.states.len() <= MAX_LAZY_CACHE_STATES);
            }
            let epoch = scratch.epoch;
            for _ in 0..4096 {
                let (next, matched) = transition(
                    &dir, &mut cache, &state, usize::from(b'b'), b'b', b'\n', true,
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
    fn scratch_epoch_wrap_clears_old_visits() {
        let (tags, arg_a, arg_b, arg_c, splits, start) = a_plus_anchored();
        let classes = classes_identity();
        let dir = LazyDirTables {
            tags: &tags, arg_a: &arg_a, arg_b: &arg_b, arg_c: &arg_c,
            splits: &splits, start, classes: &classes, class_count: 256,
        };
        let mut scratch = Scratch::new(&dir);
        scratch.visited.fill(1);
        scratch.epoch = u32::MAX;
        assert!(!closure(
            &dir, &[start], PREV_START, true, false, false, true, &mut scratch,
        ));
        assert_eq!(scratch.closed, [start]);
        step(&dir, b'a', &mut scratch);
        assert_eq!(scratch.next, [1]);
    }

    #[test]
    fn look_and_match_tags_are_reachable_constants() {
        // Exercises the constants directly so a future edit that renumbers
        // one without updating `PikeProgram::flat_arrays`'s encoding shows up
        // as a used-but-wrong value rather than dead code.
        assert_eq!(LOOK_START, 0);
        assert_eq!(LOOK_END, 1);
    }

    #[test]
    fn reverse_existence_stops_before_leftmost_start_without_changing_span_search() {
        let (tags, arg_a, arg_b, arg_c, splits, start) = a_plus_anchored();
        let classes = classes_identity();
        let dir = LazyDirTables {
            tags: &tags,
            arg_a: &arg_a,
            arg_b: &arg_b,
            arg_c: &arg_c,
            splits: &splits,
            start,
            classes: &classes,
            class_count: 256,
        };
        assert_eq!(
            find_start(&dir, b"xxaaa", 5, 0, b'\n'),
            LazyOutcome::Found(2)
        );
        assert_eq!(
            find_any_start(&dir, b"xxaaa", 5, 0, b'\n'),
            LazyOutcome::Found(4)
        );
        assert_eq!(
            find_start(&dir, b"xxaaa", 5, 3, b'\n'),
            LazyOutcome::Found(3)
        );
        assert_eq!(
            find_any_start(&dir, b"xxaaa", 5, 3, b'\n'),
            LazyOutcome::Found(4)
        );
        assert_eq!(
            find_any_start(&dir, b"xxaaa", 5, 5, b'\n'),
            LazyOutcome::NoMatch
        );
        assert_eq!(
            find_any_start(&dir, b"xxxxx", 5, 0, b'\n'),
            LazyOutcome::NoMatch
        );
        assert_eq!(find_any_start(&dir, b"", 0, 0, b'\n'), LazyOutcome::NoMatch);
        let nullable = LazyDirTables {
            tags: &[TAG_MATCH],
            arg_a: &[0],
            arg_b: &[0],
            arg_c: &[0],
            splits: &[],
            start: 0,
            classes: &classes,
            class_count: 256,
        };
        assert_eq!(
            find_any_start(&nullable, b"", 0, 0, b'\n'),
            LazyOutcome::Found(0)
        );
        assert_eq!(
            find_any_start(&nullable, b"x", 1, 1, b'\n'),
            LazyOutcome::Found(1)
        );
    }
}
