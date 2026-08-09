//! Thread-local persistent transition caches for generated lazy DFAs.
//!
//! Each generated lazy DFA direction has its own zero-sized `Program` type, so
//! keying a small thread-local move-to-front cache by `(TypeId, truncate,
//! terminator)` reuses both determinized DFA states and the shared scratch
//! workspace across calls without locking or per-call heap allocation.

#[cfg(feature = "std")]
use core::any::TypeId;
#[cfg(feature = "std")]
use core::cell::RefCell;

use regexity_core::lazydfa::{self, LazyOutcome, NativeLazyProgram};
#[cfg(feature = "std")]
use regexity_core::lazydfa::{NativeLazyCache, NativeLazyScratch};

#[cfg(feature = "std")]
const MAX_CACHED_PROGRAMS: usize = 8;

#[cfg(feature = "std")]
#[derive(Clone, Copy, PartialEq, Eq)]
struct CacheKey {
    program: TypeId,
    truncate_on_match: bool,
    terminator: u8,
}

#[cfg(feature = "std")]
struct LazyCachePool {
    entries: alloc::vec::Vec<(CacheKey, NativeLazyCache)>,
    scratch: NativeLazyScratch,
}

#[cfg(feature = "std")]
impl LazyCachePool {
    const fn new() -> Self {
        Self {
            entries: alloc::vec::Vec::new(),
            scratch: NativeLazyScratch::new(),
        }
    }

    #[inline]
    fn get_or_insert<P: NativeLazyProgram + 'static>(
        &mut self,
        program: &P,
        truncate_on_match: bool,
        terminator: u8,
    ) -> (&mut NativeLazyCache, &mut NativeLazyScratch) {
        let key = CacheKey {
            program: TypeId::of::<P>(),
            truncate_on_match,
            terminator,
        };
        if let Some(first) = self.entries.first()
            && first.0 == key
        {
            return (&mut self.entries[0].1, &mut self.scratch);
        }
        if let Some(pos) = self.entries.iter().position(|(k, _)| *k == key) {
            self.entries[..=pos].rotate_right(1);
            return (&mut self.entries[0].1, &mut self.scratch);
        }
        if self.entries.len() == MAX_CACHED_PROGRAMS {
            self.entries.pop();
        }
        self.entries.insert(0, (key, NativeLazyCache::new(program)));
        (&mut self.entries[0].1, &mut self.scratch)
    }
}

#[cfg(feature = "std")]
std::thread_local! {
    static LAZY_CACHE_POOL: RefCell<LazyCachePool> = const { RefCell::new(LazyCachePool::new()) };
}

#[cfg(feature = "std")]
#[inline]
fn with_cached<P: NativeLazyProgram + 'static, R>(
    program: &P,
    truncate_on_match: bool,
    terminator: u8,
    cached: impl FnOnce(&mut NativeLazyCache, &mut NativeLazyScratch) -> R,
    fallback: impl FnOnce() -> R,
) -> R {
    let mut cached = Some(cached);
    let mut fallback = Some(fallback);
    if let Ok(result) = LAZY_CACHE_POOL.try_with(|slot| {
        let Ok(mut pool) = slot.try_borrow_mut() else {
            return fallback.take().expect("fallback called once")();
        };
        let (cache, scratch) = pool.get_or_insert(program, truncate_on_match, terminator);
        cached.take().expect("cached called once")(cache, scratch)
    }) {
        result
    } else {
        fallback.take().expect("fallback called once")()
    }
}

/// Search a generated native forward lazy DFA, reusing a thread-local cache
/// under `std`.
#[doc(hidden)]
#[must_use]
#[inline]
pub fn native_lazy_find_end<P: NativeLazyProgram + 'static>(
    program: &P,
    haystack: &[u8],
    at: usize,
    terminator: u8,
) -> LazyOutcome {
    #[cfg(feature = "std")]
    {
        with_cached(
            program,
            true,
            terminator,
            |cache, scratch| {
                lazydfa::native_find_end_cached(program, haystack, at, terminator, cache, scratch)
            },
            || lazydfa::native_find_end(program, haystack, at, terminator),
        )
    }
    #[cfg(not(feature = "std"))]
    {
        lazydfa::native_find_end(program, haystack, at, terminator)
    }
}

/// Reverse-search a generated native lazy DFA for the earliest start, reusing
/// a thread-local cache under `std`.
#[doc(hidden)]
#[must_use]
#[inline]
pub fn native_lazy_find_start<P: NativeLazyProgram + 'static>(
    program: &P,
    haystack: &[u8],
    end: usize,
    floor: usize,
    terminator: u8,
) -> LazyOutcome {
    #[cfg(feature = "std")]
    {
        with_cached(
            program,
            false,
            terminator,
            |cache, scratch| {
                lazydfa::native_find_start_cached(
                    program, haystack, end, floor, terminator, cache, scratch,
                )
            },
            || lazydfa::native_find_start(program, haystack, end, floor, terminator),
        )
    }
    #[cfg(not(feature = "std"))]
    {
        lazydfa::native_find_start(program, haystack, end, floor, terminator)
    }
}

/// Reverse-search a generated native lazy DFA for any start, reusing a
/// thread-local cache under `std`.
#[doc(hidden)]
#[must_use]
#[inline]
pub fn native_lazy_find_any_start<P: NativeLazyProgram + 'static>(
    program: &P,
    haystack: &[u8],
    end: usize,
    floor: usize,
    terminator: u8,
) -> LazyOutcome {
    #[cfg(feature = "std")]
    {
        with_cached(
            program,
            false,
            terminator,
            |cache, scratch| {
                lazydfa::native_find_any_start_cached(
                    program, haystack, end, floor, terminator, cache, scratch,
                )
            },
            || lazydfa::native_find_any_start(program, haystack, end, floor, terminator),
        )
    }
    #[cfg(not(feature = "std"))]
    {
        lazydfa::native_find_any_start(program, haystack, end, floor, terminator)
    }
}

/// Find a span through generated native forward and reverse lazy DFAs, reusing
/// thread-local caches under `std`.
#[doc(hidden)]
#[must_use]
#[inline]
pub fn native_lazy_find_span<F: NativeLazyProgram + 'static, R: NativeLazyProgram + 'static>(
    forward: &F,
    reverse: &R,
    haystack: &[u8],
    at: usize,
    terminator: u8,
    quit_non_ascii: bool,
) -> Option<(usize, usize)> {
    if at > haystack.len() || (quit_non_ascii && !haystack.is_ascii()) {
        return None;
    }
    let LazyOutcome::Found(end) = native_lazy_find_end(forward, haystack, at, terminator) else {
        return None;
    };
    match native_lazy_find_start(reverse, haystack, end, at, terminator) {
        LazyOutcome::Found(start) => Some((start, end)),
        LazyOutcome::NoMatch | LazyOutcome::Quit => None,
    }
}

/// Count non-overlapping non-empty matches of a generated native forward lazy
/// DFA, reusing a thread-local cache under `std`.
#[doc(hidden)]
#[must_use]
#[inline]
pub fn native_lazy_count_nonempty<P: NativeLazyProgram + 'static>(
    program: &P,
    haystack: &[u8],
    min_len: usize,
    terminator: u8,
) -> usize {
    #[cfg(feature = "std")]
    {
        with_cached(
            program,
            true,
            terminator,
            |cache, scratch| {
                lazydfa::native_count_nonempty_cached(
                    program, haystack, min_len, terminator, cache, scratch,
                )
            },
            || lazydfa::native_count_nonempty(program, haystack, min_len, terminator),
        )
    }
    #[cfg(not(feature = "std"))]
    {
        lazydfa::native_count_nonempty(program, haystack, min_len, terminator)
    }
}
