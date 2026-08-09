//! Emission of a single matcher type: the context it needs and the assembly of
//! the whole type, including the pure-literal-set fast path.

mod literal_set_count_body;
use literal_set_count_body::{LiteralSetCountBody, LiteralSetCountContext};
mod regex_count_body;
use regex_count_body::{RegexCountBody, RegexCountContext};
mod primary_portfolio;
use primary_portfolio::{PrimaryPortfolio, PrimarySelectionOutcome};
mod primary_body;
use primary_body::PrimaryBody;

mod class_run;
#[macro_use]
pub(in crate::emit) mod required_guards;
mod count_detect_boundary;
mod count_detect_delimited;
mod count_detect_fields;
mod count_detect_numeric;
mod count_lower_alternation;
mod count_lower_anchored;
mod count_lower_fields;
mod count_lower_guarded;
mod count_lower_numeric;
mod dispatch;
mod nfa_shortcuts;
mod selected;
mod specialized;
mod trait_impl;

use self::class_run::*;
use self::count_detect_boundary::*;
use self::count_detect_delimited::*;
use self::count_detect_fields::*;
use self::count_detect_numeric::*;
use self::count_lower_alternation::*;
use self::count_lower_anchored::*;
use self::count_lower_fields::*;
use self::count_lower_guarded::*;
use self::count_lower_numeric::*;
use self::dispatch::*;
use self::nfa_shortcuts::*;
use self::required_guards::*;
use self::selected::*;
use self::specialized::*;
use self::trait_impl::*;

use core::cmp::Reverse;
use core::iter;
use core::mem;
use std::ptr;
use std::slice;
use std::str;

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};

use crate::fast_hash::{FastHashMap, FastHashSet};
use std::rc::Rc;

use proc_macro2::{Delimiter, Group, Ident, Literal, Span, TokenStream, TokenTree};
use quote::{format_ident, quote};

use crate::ast::{AnchorKind, BoundaryKind, INFINITE, LoopKind, Node, SingleUnit};
use crate::backend_programs::BackendPrograms;
use crate::char_class::{Builtin, CharClass, ClassItem, case_variants};
use crate::dfa::{
    CompiledDfa, LazyProgram, OnePassProgram, PikeProgram, ReverseDriver, ReversePlan,
};
use crate::dialect::Dialect;
use crate::reduce::{FirstSet, adjacent_required_set};

use super::count::portfolio::renamed_count_entry;
use super::count::segmented_scalar::peel as peel_capture;
use super::dfa::{
    DfaCount, count_search_root, emit_search_limit, emit_short_required_context, emit_span_search,
    emit_start_search, emit_table, finite_start_bytes,
};
pub(crate) use super::emit_context::EmitContext;
use super::emit_context::NO_TABLE_COMPILED;
use super::nfa::NfaCount;
use super::plan::{
    RequiredLiteralSet, ascii_classes_density, chosen_complexity, core_work,
    literal_set_work_equation, rarest_byte_rank,
};
use super::*;

pub(super) use self::class_run::ExclusiveEndPrefix;
pub(super) use self::count_detect_boundary::{
    boundary_class_suffix_count, boundary_digit_marker_suffix_count, boundary_fixed_class_count,
    boundary_numeric_fields_count, boundary_word_suffix_count, bounded_numeric_suffix_count,
    compact_literal_alternation_count, reverse_identifier_param_count,
};
pub(super) use self::count_detect_delimited::{
    delimited_field_count, nested_delimited_count, quoted_delimited_count,
};
pub(super) use self::count_detect_fields::{fixed_route_count, repeated_delimited_core_count};
pub(super) use self::count_detect_numeric::emit_anchored_ascii_validator_if_applicable;
pub(super) use self::count_detect_numeric::{
    BoundaryNumericFieldsCount, BoundedNumericSuffixCount, DelimitedFieldCountPlan,
    NestedDelimitedCountPlan, QuotedDelimitedCountPlan,
};
pub(super) use self::count_lower_alternation::lead_pair_verdicts;
#[cfg(test)]
pub(super) use self::count_lower_alternation::third_byte_verdicts;
pub(super) use self::count_lower_anchored::{
    BoundaryClassSuffixCount, BoundaryDigitMarkerSuffixCount, BoundaryFixedClassCount,
    BoundaryWordSuffixCount, CompactLiteralAlternationCount, FixedRouteCount,
    RepeatedDelimitedCoreCount, ReverseIdentifierParamCount,
};
pub(super) use self::count_lower_guarded::{
    end_terminal_class_guard, long_end_terminal_class_guard,
};
#[cfg(test)]
pub(super) use self::dispatch::nfa_plan_candidate;
pub(crate) use self::dispatch::{
    emit_regex, emit_regex_facts, emit_regex_reporting, emit_regex_reporting_with,
};
pub(super) use self::nfa_shortcuts::{
    anchored_prefix_count_probe, class_run_alternative, nfa_class_run_entry_points,
    nfa_class_run_span_shortcut, nfa_deterministic_repetition_span,
    nfa_nullable_prefix_count_shortcut, nullable_nonempty_trigger_bytes, whole_ascii_class_match,
};
pub(super) use self::required_guards::{
    ascii_folded_record_prefix_separator, best_mandatory_literal_alternation, class_lead_ranges,
    class_membership_exact, contextual_folded_literal_edges, contextual_literal_edges,
    emit_long_alternative_prefix_count_guard, emit_required_class_suffix_guard,
    emit_required_literal_guard_unbounded,
};
pub(crate) use self::specialized::dfa_beats_the_alternative;
#[cfg(test)]
pub(super) use self::specialized::emit_literal_set;
pub(super) use self::specialized::{
    dfa_end_guard_with, end_class_guard, end_literal_guard, erase_captures,
};
pub(super) use self::trait_impl::{
    RegexImplShape, as_pure_literal_set, best_mandatory_folded_literal_set, capture_names_array,
    char_slice, compact_folded_literals, count_neutral_literal_set, emit_name_index,
    emit_push_type, emit_regex_impl, folded_literals_have_a_scanner,
    optional_literal_count_prefixes, pure_literal,
};
