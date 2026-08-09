//! Internal runtime helpers invoked by generated matchers.
//!
//! Everything in this module is plumbing the generated code calls directly. It
//! is not part of the public API and may change without notice; it is hidden
//! from the documentation via `#[doc(hidden)]` on the module declaration.

// SIMD primitives are the only code in the crate that uses `unsafe`; it is
// confined to this module (gated with `#[allow(unsafe_code)]`) while the rest of
// the crate stays `#![deny(unsafe_code)]`. Within the module it is down to three
// leaf loads, each taking a `&[u8; N]` so the "N in-bounds bytes" precondition is
// discharged by the type; see the module docs for why nothing else needs it.
#[expect(
    unsafe_code,
    reason = "the simd module is the sole place permitted unsafe; gated and property-tested"
)]
mod simd;

mod anchor;
mod backref;
mod case_fold;
mod dfa;
mod frames;
mod general_category;
mod literal;
mod memo;
mod pattern_bits;
mod search;
mod shift_and;
mod trail;
mod unicode;

pub use anchor::{
    is_bol, is_bol_any, is_bol_any_paired, is_bol_crlf, is_end_z, is_end_z_any, is_eol, is_eol_any,
    is_eol_any_paired, is_eol_crlf,
};
pub use backref::{
    backref_backward, backref_backward_ci, backref_backward_ci_ascii, backref_forward,
    backref_forward_ci, backref_forward_ci_ascii,
};
pub use dfa::{
    DFA_DEAD, DFA_MATCH_FLAG, DfaOutcome, DfaSpanOutcome, DfaTables, decode_classes, decode_flags,
    decode_u16s, find_end, find_span, find_start, try_find_span,
};
pub use frames::Frames;
pub use literal::{
    CiLiteralSet, LiteralSet, Prefilter, SetPrefilter, Substring, contains_byte, scan_back_to,
    scan_to,
};
pub use memo::Memo;
pub use pattern_bits::{INLINE_PATTERNS, PatternBits};
pub use search::{
    Caps, build_captures, check_start, count_matches, count_matches_rtl, count_spans,
    fill_locations, run_backward_from, run_forward, run_forward_confirmed, sum_capture_span_bytes,
    sum_span_bytes, too_short,
};
pub(crate) use search::{captures_all, find_all, is_empty_match};
pub use shift_and::{
    shift_and_any, shift_and_any_utf8, shift_and_count, shift_and_count_lines, shift_and_find,
    shift_and_find_line, shift_and_matches, shift_and_matches_utf8, shift_and_next_line,
};
#[cfg(regexity_backend)]
pub use simd::selected_backend_name;
pub use simd::{CiSubstring, CiTeddy, RangeScanner};
pub use trail::Trail;
pub(crate) use unicode::step_forward;
pub use unicode::{
    ascii_case_folded_any, case_folded_any, classify_unicode_letter, decode_char,
    find_letter_number_pairs, find_word_runs, in_category_mask, in_unicode_category, is_boundary,
    is_boundary_ascii, is_boundary_dotnet, is_boundary_java, is_boundary_python, is_digit,
    is_space, is_space_python, is_word_char, is_word_char_dotnet, is_word_char_python,
    prev_char_boundary, prev_pos,
};
