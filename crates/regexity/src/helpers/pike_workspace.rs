//! Shared heap workspace and tagged-walk frame types for native Pike matchers.
//!
//! Large native Pike span walks allocate their visited-epoch and frontier buffers
//! on the heap and reuse them across non-overlapping searches in `count`. Tagged
//! native Pike walks also share a fixed frame enum for closure traversal and
//! capture-slot rollback. Keeping these pattern-independent types here avoids
//! regenerating identical struct/enum definitions and constructors in every
//! emitted matcher module.

use alloc::vec;
use alloc::vec::Vec;
#[cfg(feature = "std")]
use core::cell::RefCell;

#[cfg(feature = "std")]
std::thread_local! {
    static REUSED_SPAN_WORKSPACE: RefCell<Option<NativeSpanWorkspace>> = const { RefCell::new(None) };
    static REUSED_SPAN_WORKSPACE_WIDE: RefCell<Option<NativeSpanWorkspaceWide>> = const { RefCell::new(None) };
}

/// Reusable heap workspace for native Pike span walks with up to 2,048 states.
#[derive(Debug)]
pub struct NativeSpanWorkspace {
    /// Per-state visited epoch stamps.
    pub visited: Vec<u8>,
    /// Current epoch stamp.
    pub epoch: u8,
    /// Active frontier `(state, match_start)` pairs for the current byte.
    pub seeds: Vec<(u32, usize)>,
    /// Active frontier `(state, match_start)` pairs for the next byte.
    pub next_seeds: Vec<(u32, usize)>,
    /// Explicit epsilon-closure stack.
    pub stack: Vec<(u32, usize)>,
}

impl NativeSpanWorkspace {
    /// Allocates a zeroed visited buffer for `states` states and reserves the
    /// frontier and closure stacks.
    #[must_use]
    #[inline]
    pub fn new(states: usize, seeds_capacity: usize, stack_capacity: usize) -> Self {
        Self {
            visited: vec![0u8; states],
            epoch: 0,
            seeds: Vec::with_capacity(seeds_capacity),
            next_seeds: Vec::with_capacity(seeds_capacity),
            stack: Vec::with_capacity(stack_capacity),
        }
    }

    #[cfg(feature = "std")]
    #[inline]
    fn prepare(&mut self, states: usize, seeds_capacity: usize, stack_capacity: usize) {
        if self.visited.len() < states {
            self.visited.resize(states, 0);
        }
        self.seeds.clear();
        if self.seeds.capacity() < seeds_capacity {
            self.seeds.reserve(seeds_capacity - self.seeds.len());
        }
        self.next_seeds.clear();
        if self.next_seeds.capacity() < seeds_capacity {
            self.next_seeds
                .reserve(seeds_capacity - self.next_seeds.len());
        }
        self.stack.clear();
        if self.stack.capacity() < stack_capacity {
            self.stack.reserve(stack_capacity - self.stack.len());
        }
    }

    /// Runs `f` with a thread-local reused workspace under `std`, avoiding
    /// per-search heap allocation, or a fresh workspace on re-entry / `no_std`.
    #[inline]
    pub fn with_reused<R>(
        states: usize,
        seeds_capacity: usize,
        stack_capacity: usize,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        #[cfg(feature = "std")]
        {
            let mut f = Some(f);
            if let Ok(result) = REUSED_SPAN_WORKSPACE.try_with(|slot| {
                let f = f.take().expect("called once");
                let Ok(mut guard) = slot.try_borrow_mut() else {
                    let mut fresh = Self::new(states, seeds_capacity, stack_capacity);
                    return f(&mut fresh);
                };
                let workspace = match guard.as_mut() {
                    Some(existing) => {
                        existing.prepare(states, seeds_capacity, stack_capacity);
                        existing
                    }
                    None => guard.insert(Self::new(states, seeds_capacity, stack_capacity)),
                };
                f(workspace)
            }) {
                return result;
            }
            let mut fresh = Self::new(states, seeds_capacity, stack_capacity);
            f.take().expect("not called in try_with")(&mut fresh)
        }
        #[cfg(not(feature = "std"))]
        {
            let mut fresh = Self::new(states, seeds_capacity, stack_capacity);
            f(&mut fresh)
        }
    }
}

/// Reusable heap workspace for native Pike span walks with more than 2,048 states.
#[derive(Debug)]
pub struct NativeSpanWorkspaceWide {
    /// Per-state visited epoch stamps.
    pub visited: Vec<u16>,
    /// Current epoch stamp.
    pub epoch: u16,
    /// Active frontier `(state, match_start)` pairs for the current byte.
    pub seeds: Vec<(u32, usize)>,
    /// Active frontier `(state, match_start)` pairs for the next byte.
    pub next_seeds: Vec<(u32, usize)>,
    /// Explicit epsilon-closure stack.
    pub stack: Vec<(u32, usize)>,
}

impl NativeSpanWorkspaceWide {
    /// Allocates a zeroed visited buffer for `states` states and reserves the
    /// frontier and closure stacks.
    #[must_use]
    #[inline]
    pub fn new(states: usize, seeds_capacity: usize, stack_capacity: usize) -> Self {
        Self {
            visited: vec![0u16; states],
            epoch: 0,
            seeds: Vec::with_capacity(seeds_capacity),
            next_seeds: Vec::with_capacity(seeds_capacity),
            stack: Vec::with_capacity(stack_capacity),
        }
    }

    #[cfg(feature = "std")]
    #[inline]
    fn prepare(&mut self, states: usize, seeds_capacity: usize, stack_capacity: usize) {
        if self.visited.len() < states {
            self.visited.resize(states, 0);
        }
        self.seeds.clear();
        if self.seeds.capacity() < seeds_capacity {
            self.seeds.reserve(seeds_capacity - self.seeds.len());
        }
        self.next_seeds.clear();
        if self.next_seeds.capacity() < seeds_capacity {
            self.next_seeds
                .reserve(seeds_capacity - self.next_seeds.len());
        }
        self.stack.clear();
        if self.stack.capacity() < stack_capacity {
            self.stack.reserve(stack_capacity - self.stack.len());
        }
    }

    /// Runs `f` with a thread-local reused workspace under `std`, avoiding
    /// per-search heap allocation, or a fresh workspace on re-entry / `no_std`.
    #[inline]
    pub fn with_reused<R>(
        states: usize,
        seeds_capacity: usize,
        stack_capacity: usize,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        #[cfg(feature = "std")]
        {
            let mut f = Some(f);
            if let Ok(result) = REUSED_SPAN_WORKSPACE_WIDE.try_with(|slot| {
                let f = f.take().expect("called once");
                let Ok(mut guard) = slot.try_borrow_mut() else {
                    let mut fresh = Self::new(states, seeds_capacity, stack_capacity);
                    return f(&mut fresh);
                };
                let workspace = match guard.as_mut() {
                    Some(existing) => {
                        existing.prepare(states, seeds_capacity, stack_capacity);
                        existing
                    }
                    None => guard.insert(Self::new(states, seeds_capacity, stack_capacity)),
                };
                f(workspace)
            }) {
                return result;
            }
            let mut fresh = Self::new(states, seeds_capacity, stack_capacity);
            f.take().expect("not called in try_with")(&mut fresh)
        }
        #[cfg(not(feature = "std"))]
        {
            let mut fresh = Self::new(states, seeds_capacity, stack_capacity);
            f(&mut fresh)
        }
    }
}

/// Explicit stack frame for native tagged Pike epsilon-closure traversal.
#[derive(Clone, Copy, Debug)]
pub enum DirectFrame {
    /// Enter `state` for the first time in this epoch.
    Visit(u32),
    /// Re-enter `state` after a nullable loop replay.
    Revisit(u32),
    /// Restore capture slot `0` to its previous offset `1` on backtrack.
    Restore(usize, Option<usize>),
}
