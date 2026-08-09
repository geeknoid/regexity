// A minimal C ABI over Google RE2's C++ API, for the `re2` benchmark arm.
//
// No maintained, lightweight Rust binding to RE2 exists on crates.io (see
// `PROVENANCE.md`); this hand-rolled shim mirrors what BurntSushi's `rebar` --
// the tool this corpus's cases were adapted from -- does for its own RE2 arm:
// a direct FFI call into the system RE2 C++ library.
//
// The shim exists for exactly one reason a safe wrapper crate could not
// provide: `RE2::Match` reports each capture group's participation by
// pointer identity (`absl::string_view::data() == nullptr` for a group that
// did not participate, a valid non-null pointer -- possibly to a zero-length
// span -- for one that matched empty). `re2_match_at` surfaces that same
// distinction to Rust via a `-1` sentinel offset, which is exactly what
// `regexity_bench_corpus`'s capture-counting models need to match Regexity's
// and the `regex` crate's "populated vs. merely empty" semantics.
#ifndef REGEXITY_BENCH_CORPUS_RE2_SHIM_H
#define REGEXITY_BENCH_CORPUS_RE2_SHIM_H

#include <cstddef>

extern "C" {

// Compiles `pattern` (UTF-8 or Latin-1 bytes, `pattern_len` long) into an
// opaque RE2 handle. Never fails outright: check `re2_ok` before using the
// handle for anything but `re2_error`/`re2_free`.
void* re2_compile(const char* pattern, size_t pattern_len, int case_insensitive, int latin1);

// Nonzero if `handle`'s pattern compiled successfully.
int re2_ok(void* handle);

// Copies up to `buf_len` bytes of the compile error into `buf` and returns
// the error's true length (which may exceed `buf_len`).
size_t re2_error(void* handle, char* buf, size_t buf_len);

// The number of capturing groups in the compiled pattern (excluding the
// implicit whole-match group 0).
int re2_num_groups(void* handle);

// Releases a handle returned by `re2_compile`.
void re2_free(void* handle);

// Searches `text` (`text_len` bytes) for the leftmost match starting at or
// after `start_pos`. Returns 0 if there is no such match. On a match, fills
// `out_starts[i]`/`out_ends[i]` for `i` in `0..n` (`n` must be
// `re2_num_groups(handle) + 1`; index 0 is the whole match) with byte offsets
// relative to `text`, or `-1`/`-1` for a group that did not participate.
int re2_match_at(
    void* handle,
    const char* text,
    size_t text_len,
    size_t start_pos,
    long long* out_starts,
    long long* out_ends,
    size_t n
);

}  // extern "C"

#endif  // REGEXITY_BENCH_CORPUS_RE2_SHIM_H
