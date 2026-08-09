# regexity_core

Shared matcher kernels and Unicode rules for Regexity's runtime and compiler.
This crate supports `no_std` with `alloc`.
Use `regexity` instead of depending on this implementation crate directly.

Generated matchers execute native pattern-specific Rust branches.
The shared runtime provides data lookup tables, Unicode rules, and a bounded
cache for native lazy-DFA transitions.

Licensed under the [MIT license](../../LICENSE).
