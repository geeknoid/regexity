//! Unit tests pinning the exact return values of the codegen heuristics.
//!
//! The differential corpus (`regexity_differential_tests`) only checks *match results*, which
//! are invariant to which start-optimization, prefilter or loop-scan a mutation
//! selects -- a wrong optimization degrades to a correct slow path. These tests
//! instead assert the precise output of each pure helper, so a mutation that
//! changes what an optimization *computes*, even when matching is unaffected, is
//! caught. One module per `emit` submodule under test.

mod support;

mod analysis;
mod class_test;
mod emitter;
mod heuristics;
mod ordinary_dfa;
mod regex;
mod scan;
mod set;
mod shift_and;
