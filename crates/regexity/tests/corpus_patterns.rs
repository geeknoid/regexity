//! Corpus patterns contracts.

#![allow(missing_docs, reason = "integration test wiring")]

#[path = "corpus_patterns/frozen_capture_and_count_patterns.rs"]
mod frozen_capture_and_count_patterns;

#[path = "corpus_patterns/greedy_and_lazy_patterns.rs"]
mod greedy_and_lazy_patterns;

#[path = "corpus_patterns/structural_count_proofs.rs"]
mod structural_count_proofs;

#[path = "corpus_patterns/unicode_and_delimiters.rs"]
mod unicode_and_delimiters;
