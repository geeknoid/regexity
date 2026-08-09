//! Structural queries over the reduced AST: leading characters and literals,
//! nullability, anchoring, and how a search should choose its start positions.

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use std::collections::HashSet;
use std::ptr;

use crate::ast::{AnchorKind, INFINITE, LoopKind, Node, SingleUnit};
use crate::char_class::{CharClass, ClassItem, case_variants};
use crate::dir::Dir;
use crate::follow::Follow;
use crate::reduce::{FirstSet, adjacent_required_set, classes_disjoint};

use super::scan::class_run_ranges;

/// ASCII bytes that every successful match must contain at or after its start.
///
/// Concatenation accumulates requirements, while alternation keeps only their
/// intersection. Optional loops and assertions contribute nothing: a lookbehind
/// may require text before the search start, and a negative assertion requires
/// absence rather than presence.
pub(super) fn required_ascii_bytes(node: &Node) -> HashSet<u8> {
    match node {
        Node::One(character) => character
            .is_ascii()
            .then_some(*character as u8)
            .into_iter()
            .collect(),
        Node::Multi(literal) => literal.bytes().filter(u8::is_ascii).collect(),
        Node::SingleLoop {
            unit: SingleUnit::One(character),
            min,
            ..
        } if *min > 0 && character.is_ascii() => HashSet::from([*character as u8]),
        Node::Concatenate(children) => children.iter().flat_map(required_ascii_bytes).collect(),
        Node::Alternate(branches) => {
            let mut branches = branches.iter();
            let Some(first) = branches.next() else {
                return HashSet::new();
            };
            let mut required = required_ascii_bytes(first);
            for branch in branches {
                let branch_required = required_ascii_bytes(branch);
                required.retain(|byte| branch_required.contains(byte));
            }
            required
        }
        Node::Loop { child, min, .. } if *min > 0 => required_ascii_bytes(child),
        Node::Capture { child, .. } | Node::Atomic(child) => required_ascii_bytes(child),
        Node::BackreferenceConditional { yes, no, .. }
        | Node::ExpressionConditional { yes, no, .. } => {
            let mut required = required_ascii_bytes(yes);
            let no = required_ascii_bytes(no);
            required.retain(|byte| no.contains(byte));
            required
        }
        _ => HashSet::new(),
    }
}

/// Build `match`-pattern arms for a list of inclusive char ranges (single-char
/// ranges become a bare char pattern). The compiler lowers these to an efficient
/// jump-table / binary-search membership test.
pub(super) fn range_match_arms(ranges: &[(char, char)]) -> Vec<TokenStream> {
    ranges
        .iter()
        .map(|(lo, hi)| {
            if lo == hi {
                let lit = Literal::character(*lo);
                quote! { #lit }
            } else {
                let lo = Literal::character(*lo);
                let hi = Literal::character(*hi);
                quote! { #lo..=#hi }
            }
        })
        .collect()
}

/// Statements that save every capture slot reachable inside `child`, and the
/// matching statements that restore them.
///
/// Needed at any construct that runs a subexpression against `accept` rather
/// than against the real continuation. There are **four**, and all four need it:
/// atomic groups, lookarounds, the condition of an expression conditional, and
/// the body of an atomic general loop. Such a construct truncates the
/// continuation chain, so the per-group rollback in `emit_capture` never fires
/// for groups inside it: their continuation is `accept`, which always succeeds.
/// Without an explicit restore at the boundary, a capture made inside would stay
/// visible even after the enclosing branch failed and a later alternative
/// matched.
///
/// Note that auto-atomicity reaches the loop case through
/// `Node::Loop { kind: Atomic }` rather than `Node::Atomic(Node::Loop { .. })`,
/// so the guard is required on both spellings or the same logical construct gets
/// opposite treatment depending on which pass produced it.
pub(super) fn capture_save_restore(child: &Node) -> (Vec<TokenStream>, Vec<TokenStream>) {
    let mut slots = Vec::new();
    child.capture_numbers(&mut slots);
    slots.sort_unstable();
    slots.dedup();

    let stmts = |f: fn(&Literal, &Ident) -> TokenStream| -> Vec<TokenStream> {
        slots
            .iter()
            .map(|n| {
                let lit = Literal::u32_unsuffixed(*n);
                let var = Ident::new(&format!("saved_{n}"), Span::call_site());
                f(&lit, &var)
            })
            .collect()
    };

    (
        stmts(|n, var| quote! { let #var = caps[#n as usize]; }),
        stmts(|n, var| quote! { caps[#n as usize] = #var; }),
    )
}

/// Fast "find next candidate start" strategy for narrowing full-match attempts.
#[cfg_attr(test, derive(Debug, PartialEq))]
pub(super) enum StartOpt {
    /// Pattern is anchored to the start of input; only position 0 is viable.
    AnchoredStart,
    /// Pattern is anchored to the start of a newline-delimited line.
    LineStart,
    /// Every match begins with this literal char sequence (case-sensitive).
    Literal(Vec<char>),
    /// Every match begins with one of these literals (Aho-Corasick prefilter).
    Literals { literals: Vec<String>, ci: bool },
    /// Every match begins with a char in this set (OR of classes).
    FirstSet(Vec<CharClass>),
    /// Every match begins with at least `min` consecutive characters of one
    /// class, whose ASCII members are exactly `ranges` (plus every high byte
    /// when `include_high`). Scan for a run rather than for a member.
    ClassRun {
        ranges: Vec<(u8, u8)>,
        include_high: bool,
        min: u32,
        variable: bool,
    },
    /// The same requirement as [`StartOpt::ClassRun`], for a class a byte scan
    /// cannot measure: its ASCII membership is not exactly known, or it takes
    /// some high characters and not others, so whether a byte continues the run
    /// can only be settled by decoding. Scan for the run in characters.
    CharClassRun { class: CharClass, min: u32 },
    /// No useful narrowing.
    None,
}

/// The shortest leading class run worth scanning for.
///
/// The saving per rejected position is proportional to `min` -- that is the work
/// the match attempt would have done before failing -- while the cost is one
/// bounded window scan per run whatever `min` is. So there is a floor below
/// which the extra scan does not pay, and it is not zero.
///
/// Measured by sweeping this constant, every case run with the scan and without
/// it. `run/min-*` is `[A-Za-z0-9+/]{n}` over the log corpus, whose natural runs
/// of that class are two to eight bytes; the two prose cases are `[a-z]{n}` over
/// English text, where words average five letters and a low threshold therefore
/// has nothing to skip:
///
///   `run/min-2`            2,188,417 -> 3,202,627  (1.46x slower)
///   `run/min-4`            2,355,951 -> 2,252,633  (1.05x faster)
///   `prefilter/none-hit`   2,103,152 -> 1,506,599  (1.40x faster)
///   `run/min-8`            4,554,590 -> 1,627,958  (2.80x faster)
///   `run/word-8`           4,218,943 ->   880,197  (4.79x faster)
///   `run/min-16`           4,575,201 -> 1,491,133  (3.07x faster)
///   `run/min-32`           9,272,941 ->   885,647  (10.5x faster)
///
/// So 4 is the smallest minimum that wins, and it wins on prose as well as on
/// the corpus the optimisation was built for. At 2 the required run is short
/// enough to occur naturally everywhere, so the scan confirms rather than skips,
/// and confirming costs more than the attempt it replaces.
///
/// The win grows steeply with the minimum, which is the point: a long
/// requirement is exactly what makes the unscanned form slow, because every
/// rejected position pays for the whole of it.
///
/// The shape that used to lose is a haystack that is a single unbroken run,
/// where there is nothing to skip and the window scan re-read bytes the loop was
/// about to read anyway. That cost is gone: the confirmed run is now handed to
/// the loop rather than rediscovered by it, which took `loop/bounded-large`
/// (`[a-z]{40}` over all-lowercase text) from 1,888,671 to 360,414. The sweep
/// above therefore understates every row; see `DESIGN.md` for the fusion and the
/// three conditions it holds to.
const MIN_CLASS_RUN: u32 = 4;

/// If every match must open with a run of one character class, return the class
/// and the least number of characters that run must contain.
///
/// Leading zero-width assertions are skipped: they consume nothing, so the run
/// still has to start at the match start. Anything that can consume — including
/// a lookaround, which this deliberately does not look inside — ends the search.
pub(super) fn leading_class_run(node: &Node) -> Option<(&CharClass, u32, u32)> {
    match node {
        Node::SingleLoop {
            unit: SingleUnit::Set(cc),
            min,
            max,
            ..
        } if *min >= MIN_CLASS_RUN => Some((cc, *min, *max)),
        Node::Capture { child, .. } | Node::Atomic(child) => leading_class_run(child),
        Node::Concatenate(v) => v
            .iter()
            .find(|n| !matches!(n, Node::Boundary(_) | Node::Anchor(_)))
            .and_then(leading_class_run),
        _ => None,
    }
}

/// Whether a node can match the empty string.
pub(super) fn node_nullable(node: &Node) -> bool {
    crate::reduce::min_length(node) == 0
}

/// Whether a literal can drive the `&str`-based prefilters in byte mode.
///
/// Those prefilters (Aho-Corasick, Teddy, `CiSubstring`) take `&str` and search
/// its UTF-8 bytes, but a byte-mode literal is Latin-1 — one `char` per byte. The
/// two encodings agree exactly when the literal is ASCII, so a non-ASCII literal
/// forgoes those prefilters rather than searching for the wrong bytes.
///
/// [`literal_needle`] is the way out for the prefilters that take bytes directly:
/// they need no restriction at all, because the literal can simply be encoded as
/// what it means.
pub(super) fn literal_prefilter_ok(bytes: bool, literal: &str) -> bool {
    !bytes || literal.is_ascii()
}

/// Encode a literal into the haystack bytes it stands for.
///
/// In text mode a literal is UTF-8, exactly as it appears in a `&str` haystack.
/// In byte mode each `char` is one byte, so it is *truncated* rather than encoded:
/// `\x89` means the single byte `0x89`, not the two UTF-8 bytes `C2 89`. Byte mode
/// rejects any literal that would not round-trip, so the truncation is lossless.
pub(super) fn literal_needle(bytes: bool, literal: &str) -> Vec<u8> {
    if bytes {
        literal.chars().map(|c| c as u8).collect()
    } else {
        literal.as_bytes().to_vec()
    }
}

/// Compute a leading-start optimization for a forward pattern.
pub(super) fn compute_start_opt(root: &Node, bytes: bool) -> StartOpt {
    if anchored_to_start(root) {
        return StartOpt::AnchoredStart;
    }
    if anchored_to_line(root) {
        return StartOpt::LineStart;
    }
    // A set of leading literals (covers alternations and case-insensitive folded
    // literals) → Aho-Corasick prefilter; a single case-sensitive literal → memmem.
    if let Some((literals, ci)) = leading_literal_set(root)
        && literals.iter().all(|s| !s.is_empty())
    {
        // `Substring` searches raw bytes, so the single case-sensitive literal
        // needs no byte-mode restriction. The multi-literal and case-insensitive
        // prefilters still take `&str`, so those keep it.
        if literals.len() == 1 && !ci {
            return StartOpt::Literal(literals[0].chars().collect());
        }

        if literals.iter().all(|s| literal_prefilter_ok(bytes, s)) {
            return StartOpt::Literals { literals, ci };
        }
    }
    // `leading_literal` never yields an empty literal (its only `Some` shapes are a
    // non-empty `One`/`Multi`/concatenation), so an emptiness guard here would be
    // dead — and any mutation of it therefore equivalent. Omit it entirely.
    if let Some(lit) = leading_literal(root) {
        return StartOpt::Literal(lit);
    }
    if !node_nullable(root)
        && let Some(set) = first_chars(root)
        && !set.is_empty()
    {
        // A leading run beats a leading member whenever the pattern demands
        // one: scanning for the run visits each byte a bounded number of times
        // however dense the class is, where scanning for a member hands the
        // backtracker a candidate at nearly every position of a dense one.
        if let Some((cc, min, max)) = leading_class_run(root)
            && let Some((ranges, include_high)) = class_run_ranges(cc)
        {
            return StartOpt::ClassRun {
                ranges,
                include_high,
                min,
                variable: min != max,
            };
        }
        // The byte scan refused, which for a `\p{...}` class is the common
        // case: it is neither exactly known on ASCII nor uniform on high
        // characters, so no byte test can say whether a byte continues the run.
        //
        // Falling back to `FirstSet` here throws the run requirement away
        // entirely, and the requirement is precisely what makes the pattern
        // slow without it -- every rejected position pays the whole minimum
        // before failing, so the search costs `min` passes over the haystack.
        // Measured on `\p{L}{8,13}` over Russian text, the cost was linear in
        // the minimum (4,845,555 instructions at `{8,13}`, 8,312,427 at
        // `{16,20}`), which is that redundancy and nothing else.
        //
        // So keep the requirement and pay a decode for it. Counting the run in
        // characters costs more per character than the byte scan does per byte,
        // but it visits each character a bounded number of times where the
        // unscanned form visits it `min` times.
        if let Some((cc, min, _)) = leading_class_run(root) {
            return StartOpt::CharClassRun {
                class: cc.clone(),
                min,
            };
        }
        return StartOpt::FirstSet(set);
    }
    StartOpt::None
}

fn anchored_to_line(node: &Node) -> bool {
    match node {
        Node::Anchor(AnchorKind::Bol) => true,
        Node::Concatenate(v) => v.first().is_some_and(anchored_to_line),
        Node::Capture { child, .. } | Node::Atomic(child) => anchored_to_line(child),
        _ => false,
    }
}

/// If `cc` is exactly an ASCII case pair `{x, X}`, return its lowercase letter.
pub(super) fn set_as_case_pair(cc: &CharClass) -> Option<char> {
    if cc.negated || cc.has_ops() || cc.items.len() != 2 {
        return None;
    }
    let mut chars = Vec::with_capacity(2);
    for it in &cc.items {
        match it {
            ClassItem::Range(lo, hi) if lo == hi && lo.is_ascii_alphabetic() => chars.push(*lo),
            _ => return None,
        }
    }
    let (a, b) = (chars[0], chars[1]);
    (a != b && a.eq_ignore_ascii_case(&b)).then(|| a.to_ascii_lowercase())
}

/// If `cc` is exactly one Unicode simple-fold orbit, return a representative.
pub(super) fn set_as_case_fold(cc: &CharClass) -> Option<char> {
    if let Some(c) = set_as_case_pair(cc) {
        return Some(c);
    }
    if cc.negated || cc.has_ops() {
        return None;
    }
    let mut chars = Vec::new();
    for item in &cc.items {
        let ClassItem::Range(lo, hi) = item else {
            return None;
        };
        for cp in (*lo as u32)..=(*hi as u32) {
            chars.push(char::from_u32(cp)?);
            if chars.len() > 4 {
                return None;
            }
        }
    }
    chars.sort_unstable();
    chars.dedup();
    let representative = *chars.first()?;
    let mut variants = case_variants(representative);
    variants.sort_unstable();
    variants.dedup();
    (variants.len() > 1 && chars == variants).then_some(representative)
}

/// Extract leading literal chars, skipping boundaries and treating exact simple
/// case-fold orbits as case-insensitive. Returns the chars plus whether folding
/// was used.
fn extract_lit_deep(node: &Node) -> Option<(Vec<char>, bool)> {
    fn append(node: &Node, out: &mut Vec<char>, ci: &mut bool) -> bool {
        match node {
            Node::One(c) => out.push(*c),
            Node::Multi(s) => out.extend(s.chars()),
            Node::Set(cc) => {
                let Some(c) = set_as_case_fold(cc) else {
                    return false;
                };
                out.push(c);
                *ci = true;
            }
            Node::Boundary(_) | Node::Anchor(_) if out.is_empty() => {}
            Node::Capture { child, .. } | Node::Atomic(child) => {
                return append(child, out, ci);
            }
            Node::Concatenate(children) => {
                for child in children {
                    if !append(child, out, ci) {
                        return false;
                    }
                }
            }
            _ => return false,
        }
        true
    }

    let mut out = Vec::new();
    let mut ci = false;
    append(node, &mut out, &mut ci);
    (!out.is_empty()).then_some((out, ci))
}

pub(super) fn extract_lit(node: &Node) -> Option<(Vec<char>, bool)> {
    match node {
        Node::One(c) => Some((vec![*c], false)),
        Node::Multi(s) => Some((s.chars().collect(), false)),
        Node::Set(cc) => set_as_case_fold(cc).map(|c| (vec![c], true)),
        Node::Capture { child, .. } | Node::Atomic(child) => extract_lit(child),
        Node::Concatenate(children) => {
            let mut out = Vec::new();
            let mut ci = false;
            for child in children {
                match child {
                    Node::Boundary(_) | Node::Anchor(_) if out.is_empty() => continue,
                    Node::One(c) => out.push(*c),
                    Node::Multi(s) => out.extend(s.chars()),
                    Node::Set(cc) => match set_as_case_fold(cc) {
                        Some(c) => {
                            out.push(c);
                            ci = true;
                        }
                        None => break,
                    },
                    _ => break,
                }
            }
            (!out.is_empty()).then_some((out, ci))
        }
        _ => None,
    }
}

pub(super) fn extract_lit_variants(node: &Node) -> Option<Vec<(Vec<char>, bool)>> {
    if let Some(literal) = extract_lit_deep(node) {
        return Some(vec![literal]);
    }
    match node {
        Node::Alternate(branches) => {
            let mut variants = Vec::new();
            for branch in branches {
                variants.extend(extract_lit_variants(branch)?);
            }
            (!variants.is_empty()).then_some(variants)
        }
        Node::Capture { child, .. } | Node::Atomic(child) => extract_lit_variants(child),
        Node::Concatenate(children) => children
            .iter()
            .find(|child| !matches!(child, Node::Boundary(_) | Node::Anchor(_) | Node::Empty))
            .and_then(extract_lit_variants),
        _ => None,
    }
}

/// A set of leading literals such that every match begins with one of them
/// (one per alternation branch), plus whether to match case-insensitively.
pub(super) fn leading_literal_set(root: &Node) -> Option<(Vec<String>, bool)> {
    if let Node::Alternate(branches) = root {
        let mut lits = Vec::with_capacity(branches.len());
        let mut ci = false;
        for b in branches {
            let variants = if branches.len() >= 16 {
                extract_lit_variants(b)?
            } else {
                vec![extract_lit(b)?]
            };
            for (chars, folded) in variants {
                ci |= folded;
                let literal: String = chars.into_iter().collect();
                if !lits.contains(&literal) {
                    lits.push(literal);
                }
            }
        }
        Some((lits, ci))
    } else {
        let (chars, ci) = extract_lit(root)?;
        Some((vec![chars.into_iter().collect()], ci))
    }
}

/// Whether the pattern requires matching at the very start of input.
pub(super) fn anchored_to_start(node: &Node) -> bool {
    match node {
        Node::Anchor(AnchorKind::Beginning | AnchorKind::Start) => true,
        Node::Concatenate(v) => v.first().is_some_and(anchored_to_start),
        Node::Capture { child, .. } | Node::Atomic(child) => anchored_to_start(child),
        _ => false,
    }
}

/// The required leading literal characters, skipping leading zero-width boundaries.
pub(super) fn leading_literal(node: &Node) -> Option<Vec<char>> {
    match node {
        Node::One(c) => Some(vec![*c]),
        Node::Multi(s) => Some(s.chars().collect()),
        Node::Concatenate(v) => {
            let mut out = Vec::new();
            for n in v {
                match n {
                    Node::Boundary(_) if out.is_empty() => continue,
                    Node::One(c) => out.push(*c),
                    Node::Multi(s) => out.extend(s.chars()),
                    _ => break,
                }
            }
            if out.is_empty() { None } else { Some(out) }
        }
        Node::Capture { child, .. } | Node::Atomic(child) => leading_literal(child),
        _ => None,
    }
}

/// A superset of the characters any match could begin with, as an OR of classes.
/// Returns `None` when it cannot be determined.
///
/// **Forward-only.** "First" means first in *forward* execution order, which for
/// a `Concatenate` is the head of the slice. There is no backward counterpart and
/// this must not be read as one: the characters a right-to-left walk would start
/// from are the pattern's *last*, an entirely different set.
///
/// It takes no [`Dir`] because it has no backward behaviour to select, so the
/// direction lives in the name and in
/// [`tests::analysis::first_chars_is_a_forward_only_fact`](super::tests::analysis::first_chars_is_a_forward_only_fact),
/// which fails if a future edit made it read both ends alike. That test is the
/// point: the one caller reachable from a backward walk is
/// [`first_set_is_broad`](super::heuristics::first_set_is_broad), and a helper
/// silently assuming forward under a backward consumer is the shape that already
/// cost this codebase two years of a half-fixed `try_make_atomic`.
pub(super) fn first_chars(node: &Node) -> Option<Vec<CharClass>> {
    match node {
        Node::One(c) => Some(vec![CharClass::single(*c)]),
        Node::Notone(c) => {
            let mut cc = CharClass::single(*c);
            cc.negated = true;
            Some(vec![cc])
        }
        Node::Set(cc) => Some(vec![cc.clone()]),
        Node::Multi(s) => s.chars().next().map(|c| vec![CharClass::single(c)]),
        Node::SingleLoop { unit, .. } => Some(vec![unit_to_class(unit)]),
        Node::Loop { child, .. } => first_chars(child),
        Node::Capture { child, .. } | Node::Atomic(child) => first_chars(child),
        // Zero-width: contributes nothing, but allows looking past it.
        Node::Anchor(_) | Node::Boundary(_) | Node::Empty | Node::Lookaround { .. } => {
            Some(Vec::new())
        }
        Node::Concatenate(v) => {
            let mut acc = Vec::new();
            for n in v {
                let mut fc = first_chars(n)?;
                acc.append(&mut fc);
                if !node_nullable(n) {
                    return Some(acc);
                }
            }
            Some(acc)
        }
        Node::Alternate(v) => {
            let mut acc = Vec::new();
            for b in v {
                let mut fc = first_chars(b)?;
                acc.append(&mut fc);
            }
            Some(acc)
        }
        _ => None,
    }
}

pub(super) fn unit_to_class(unit: &SingleUnit) -> CharClass {
    match unit {
        SingleUnit::One(c) => CharClass::single(*c),
        SingleUnit::Notone(c) => {
            let mut cc = CharClass::single(*c);
            cc.negated = true;
            cc
        }
        SingleUnit::Set(cc) => cc.clone(),
    }
}

/// Whether a loop over `unit` is ambiguous against everything that follows it.
///
/// A greedy loop only ever backtracks into text the following construct could
/// also have matched. If the two cannot match the same character, the loop's
/// first attempt is its only one and there is no choice to memoize — which is
/// what keeps `\S+ ` and `[^"]*"` out of the memo machinery even though they are
/// unbounded and not atomic.
///
/// "Follows" has to mean the whole continuation and not just the rest of the
/// immediately enclosing concatenation. `c+` at the end of an alternation branch
/// has nothing after it *in that branch*, but whatever follows the alternation
/// can still take its text back. Reading only the branch answered "unambiguous"
/// and left `(?:0c|c+?c+)\B(...)` — found by the growth sweep — at `O(n^3)`,
/// 426 ms on 512 bytes of `c` against 0.9 ms once memoized.
///
/// Undecidable cases answer "ambiguous". Being wrong that way costs a memo point
/// and nothing else; being wrong the other way would drop the guard on a pattern
/// that needs it.
fn loop_is_ambiguous(unit: &SingleUnit, follow: Option<&Follow<'_>>) -> bool {
    let cls = unit_to_class(unit);
    // A class built from set operators is not something `contains` can answer.
    if cls.has_ops() {
        return true;
    }
    follow_is_ambiguous(&cls, follow)
}

/// Walks the follow chain outwards until it finds something definite.
fn follow_is_ambiguous(cls: &CharClass, follow: Option<&Follow<'_>>) -> bool {
    // The end of the pattern: nothing anywhere can take the loop's text back.
    let Some(f) = follow else { return false };
    match first_chars(&Node::Concatenate(f.local().to_vec())) {
        // Nothing definite is known about what comes next.
        None => true,
        // Nothing more in *this* concatenation, so the question passes outwards.
        Some(fc) if fc.is_empty() => follow_is_ambiguous(cls, f.outer()),
        Some(fc) => fc.iter().any(|c| {
            c.as_single_char()
                .is_none_or(|ch| cls.contains(ch) || c.negated)
        }),
    }
}

/// The exponent of the polynomial an unmemoized backtracker can be driven to.
///
/// This is the quantity the memoization threshold actually needs, and it is not
/// the one [`collect_memo_points`] produces.
///
/// `MEMO_THRESHOLD` rests on the argument that `k` chained ambiguity points cost
/// at most `2^k` attempts, so a dozen is a few thousand steps and invisible.
/// That argument holds only while each point offers a *constant* number of ways
/// to carry on. An ambiguous loop with no upper bound does not: the split
/// between it and what follows is free at every position it covers, so it offers
/// `O(n)` ways, and `k` of them in sequence cost `O(n^k)` rather than `2^k`.
/// Counting them against a threshold of twelve is therefore measuring the wrong
/// quantity — the same mistake, in the same place, that unbounded *general*
/// loops are already exempted from by [`has_ambiguous_general_loop`].
///
/// The cost is polynomial rather than exponential, which is why this shape
/// survived a search for exponential blowup, and it is fatal all the same:
/// `[abc]+(b*?b+|c*c+_)` from the fuzz pattern recorded against COR1 reaches
/// exponent two and runs in `O(n^4)` once the unanchored walk over start
/// positions is included — 63 seconds on 640 bytes of `b`, against 1.6 ms once
/// memoized.
///
/// The combining rules are the exponent algebra, not a headcount. Points in
/// sequence compose, so a concatenation **sums** its children; branches of an
/// alternation are alternatives rather than stages, so only one of them runs and
/// an alternation takes the **maximum**. Summing an alternation instead is what
/// makes `S[a-z]+e|H[a-z]+e|W[a-z]+e|B[a-z]+e` look like a quartic when each
/// branch is merely linear, and it costs every such pattern the memo machinery
/// for nothing — measured at +7.4% on `alt/distinct-first-byte` and +11.7% on
/// `alt/shared-wide`.
///
/// Exponent one is left alone deliberately. A single unbounded ambiguous loop
/// costs `O(n)` per starting position, which is exactly the `O(n^2)` an
/// unanchored search already costs by walking every start; memoizing it buys
/// nothing and `.*foo` is far too common to burden. Two is where the exponent
/// starts to climb above that floor, so two is the line.
pub(super) fn unbounded_ambiguity_exponent(node: &Node) -> usize {
    exponent(node, None)
}

fn exponent(node: &Node, follow: Option<&Follow<'_>>) -> usize {
    match node {
        Node::Concatenate(v) => v
            .iter()
            .enumerate()
            .map(|(i, child)| {
                let f = match follow {
                    Some(outer) => Follow::nested(&v[i + 1..], outer),
                    None => Follow::new(&v[i + 1..]),
                };
                usize::from(is_unbounded_ambiguous_single_loop(child, Some(&f)))
                    + exponent(child, Some(&f))
            })
            .sum(),
        // Branches share the parent's continuation: only one of them runs, and
        // all of them lead to the same place afterwards.
        Node::Alternate(v) => v.iter().map(|c| exponent(c, follow)).max().unwrap_or(0),
        // A general loop's body is where `memo_point` refuses to place anything,
        // because a point under a loop that can re-enter at the same position is
        // unsound. Points in there are real cost but not cost this bypass can buy
        // off, so counting them only turns the machinery on for a pattern it
        // cannot help -- as `(?:(?=([ab]*[bc]?){12}))*q` does, where all twelve
        // are parked inside a lookahead inside such a loop.
        Node::Loop { .. } => 0,
        Node::Capture { child, .. } | Node::Atomic(child) | Node::Lookaround { child, .. } => {
            exponent(child, follow)
        }
        Node::BackreferenceConditional { yes, no, .. } => {
            exponent(yes, follow).max(exponent(no, follow))
        }
        Node::ExpressionConditional { cond, yes, no } => {
            exponent(cond, follow) + exponent(yes, follow).max(exponent(no, follow))
        }
        _ => 0,
    }
}

/// Whether `node` is an unbounded ambiguous single loop given what follows it.
///
/// Atomic loops cannot give ground once taken, and a loop whose bounds are equal
/// has no choice to make, so neither offers a split to memoize.
fn is_unbounded_ambiguous_single_loop(node: &Node, follow: Option<&Follow<'_>>) -> bool {
    matches!(
        node,
        Node::SingleLoop { unit, min, max, kind, .. }
            if *max == INFINITE
                && min != max
                && !matches!(kind, LoopKind::Atomic)
                && loop_is_ambiguous(unit, follow)
    )
}

/// Whether the tree holds a general loop that can re-enter itself at more than
/// one position.
///
/// This is the ambiguity that repeats with the input rather than with the
/// pattern, so one of them is enough to want memoization; see the threshold
/// discussion where it is consulted.
pub(super) fn has_ambiguous_general_loop(node: &Node) -> bool {
    if let Node::Loop {
        child, max, kind, ..
    } = node
        && *max == INFINITE
        && !matches!(kind, LoopKind::Atomic)
    {
        let (lo, hi) = child.width();
        if lo != hi {
            return true;
        }
    }
    match node {
        Node::Concatenate(v) | Node::Alternate(v) => v.iter().any(has_ambiguous_general_loop),
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => has_ambiguous_general_loop(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            has_ambiguous_general_loop(yes) || has_ambiguous_general_loop(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            has_ambiguous_general_loop(cond)
                || has_ambiguous_general_loop(yes)
                || has_ambiguous_general_loop(no)
        }
        _ => false,
    }
}

/// Whether a finite general loop can partition the same text in combinatorially
/// many ways.
///
/// A start prefilter does not help after it finds a candidate: a body such as
/// `a|aa`, `[a-z]{1,8}`, or `a*` can reach the same outer iteration boundary
/// through many paths. Repeating that body at least four times is already enough
/// for the table engine to beat generated backtracking, and unlike an unbounded
/// loop the input length does not reveal the danger to the memo threshold.
pub(super) fn has_bounded_partition_ambiguity(node: &Node) -> bool {
    if let Node::Loop {
        child, max, kind, ..
    } = node
        && *max != INFINITE
        && *max >= 4
        && !matches!(kind, LoopKind::Atomic)
    {
        let (lo, hi) = child.width();
        if lo != hi && has_choice_point(child, Dir::Forward) {
            return true;
        }
    }
    match node {
        Node::Concatenate(children) | Node::Alternate(children) => {
            children.iter().any(has_bounded_partition_ambiguity)
        }
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => has_bounded_partition_ambiguity(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            has_bounded_partition_ambiguity(yes) || has_bounded_partition_ambiguity(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            has_bounded_partition_ambiguity(cond)
                || has_bounded_partition_ambiguity(yes)
                || has_bounded_partition_ambiguity(no)
        }
        _ => false,
    }
}

/// Whether candidate verification contains a long variable run before more work.
///
/// A standalone class run is already handled by a SIMD scanner. With a suffix,
/// however, every candidate selected from the run's broad first set can replay
/// the full range before discovering that the suffix fails. Twelve variable
/// positions is also where ordinary emission stops unrolling; beyond it the
/// static DFA is cheaper when no stronger reverse prefilter exists.
pub(super) fn has_long_bounded_run_with_continuation(node: &Node) -> bool {
    if let Node::Concatenate(children) = node {
        for child in &children[..children.len().saturating_sub(1)] {
            if let Node::SingleLoop { min, max, .. } = child
                && *max != INFINITE
                && max.saturating_sub(*min) >= 12
            {
                return true;
            }
        }
    }
    match node {
        Node::Concatenate(children) | Node::Alternate(children) => {
            children.iter().any(has_long_bounded_run_with_continuation)
        }
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => has_long_bounded_run_with_continuation(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            has_long_bounded_run_with_continuation(yes)
                || has_long_bounded_run_with_continuation(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            has_long_bounded_run_with_continuation(cond)
                || has_long_bounded_run_with_continuation(yes)
                || has_long_bounded_run_with_continuation(no)
        }
        _ => false,
    }
}

/// Whether an unbounded lazy loop must repeatedly probe a continuation.
///
/// Generated backtracking tests the continuation at every expansion point.
/// When an eager DFA is available it performs the same leftmost-first search in
/// one pass, independent of how dense the continuation's first class is.
pub(super) fn has_unbounded_lazy_loop_with_continuation(node: &Node) -> bool {
    if let Node::Concatenate(children) = node {
        for child in &children[..children.len().saturating_sub(1)] {
            if matches!(
                child,
                Node::SingleLoop {
                    max: INFINITE,
                    kind: LoopKind::Lazy,
                    ..
                } | Node::Loop {
                    max: INFINITE,
                    kind: LoopKind::Lazy,
                    ..
                }
            ) {
                return true;
            }
        }
    }
    match node {
        Node::Concatenate(children) | Node::Alternate(children) => children
            .iter()
            .any(has_unbounded_lazy_loop_with_continuation),
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => has_unbounded_lazy_loop_with_continuation(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            has_unbounded_lazy_loop_with_continuation(yes)
                || has_unbounded_lazy_loop_with_continuation(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            has_unbounded_lazy_loop_with_continuation(cond)
                || has_unbounded_lazy_loop_with_continuation(yes)
                || has_unbounded_lazy_loop_with_continuation(no)
        }
        _ => false,
    }
}

/// Collect the loops whose continuation is worth memoizing.
///
/// Identified by address: emission walks this same tree, so a node marked here
/// is recognised there by pointer. A node that somehow fails to match simply
/// does not get memoized, which costs speed rather than correctness.
pub(super) fn collect_memo_points(node: &Node, out: &mut HashSet<*const Node>) {
    if let Node::Concatenate(v) = node {
        for (i, child) in v.iter().enumerate() {
            if let Node::SingleLoop {
                unit,
                min,
                max,
                kind,
                ..
            } = child
                && min != max
                && !matches!(kind, LoopKind::Atomic)
                // Deliberately local: `outer: None` asks only about the rest of
                // this concatenation, which is what this function has always
                // asked. Widening it to the full continuation would change the
                // count `MEMO_THRESHOLD` is compared against, and this is a
                // question about where a point *goes*, not about how expensive
                // the pattern is -- that is `unbounded_ambiguity_exponent`, and
                // it is the one that needed the wider view.
                && loop_is_ambiguous(unit, Some(&Follow::new(&v[i + 1..])))
            {
                out.insert(ptr::from_ref(child));
            }
        }
    }
    // A general loop whose body can match several widths hands its own re-entry
    // more than one position, so the number of ways to reach a given position is
    // the number of ways to partition the text before it -- exponential, and
    // entirely separate from the chained-single-loop shape above. `(?:\w+\s*)+$`
    // is the everyday spelling of it.
    if let Node::Loop { child, kind, .. } = node
        && !matches!(kind, LoopKind::Atomic)
    {
        let (lo, hi) = child.width();
        if lo != hi {
            out.insert(ptr::from_ref(node));
        }
    }
    match node {
        Node::Concatenate(v) | Node::Alternate(v) => {
            for n in v {
                collect_memo_points(n, out);
            }
        }
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => collect_memo_points(child, out),
        Node::BackreferenceConditional { yes, no, .. } => {
            collect_memo_points(yes, out);
            collect_memo_points(no, out);
        }
        Node::ExpressionConditional { cond, yes, no } => {
            collect_memo_points(cond, out);
            collect_memo_points(yes, out);
            collect_memo_points(no, out);
        }
        _ => {}
    }
}

/// Every group number a backreference anywhere in this subexpression reads.
fn backref_reads(node: &Node, out: &mut HashSet<u32>) {
    match node {
        Node::Backreference { index, .. } => {
            out.insert(*index);
        }
        Node::BackreferenceConditional { index, yes, no } => {
            out.insert(*index);
            backref_reads(yes, out);
            backref_reads(no, out);
        }
        Node::Concatenate(v) | Node::Alternate(v) => {
            for n in v {
                backref_reads(n, out);
            }
        }
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => backref_reads(child, out),
        Node::ExpressionConditional { cond, yes, no } => {
            backref_reads(cond, out);
            backref_reads(yes, out);
            backref_reads(no, out);
        }
        _ => {}
    }
}

/// The capture slots that are **live** on entry to this subexpression: those a
/// backreference downstream can read before anything overwrites them.
///
/// A classic backward liveness dataflow, and the direction is free — emission is
/// CPS, so a continuation is always compiled before the thing that jumps to it.
/// `live_out` is the set live at this subexpression's continuation, and the
/// result is the set live at its entry. Over-approximating is safe: a slot
/// wrongly called live only costs a memo point.
///
/// A `Capture` is the one construct that *kills*: its close writes the slot, and
/// it sits downstream of everything in the child, so a reader past the group
/// cannot see whatever the slot held before. That single rule is what makes
/// `(?:([ab]+)\1)+c` memoizable — the body writes group 1 before reading it, so
/// nothing is live at the loop's re-entry even though a backreference is in
/// plain sight.
///
/// A lookaround does not kill, because dialects disagree on whether its inner
/// captures survive it, and a loop is unrolled once rather than solved for a
/// fixpoint: the body's transfer is applied to `live_out` widened by everything
/// the body reads, which is an upper bound for the true fixpoint and so lands
/// above it.
fn backref_live_in(node: &Node, live_out: &HashSet<u32>) -> HashSet<u32> {
    match node {
        Node::Backreference { index, .. } => {
            let mut live = live_out.clone();
            live.insert(*index);
            live
        }
        Node::BackreferenceConditional { index, yes, no } => {
            let mut live = backref_live_in(yes, live_out);
            live.extend(backref_live_in(no, live_out));
            live.insert(*index);
            live
        }
        Node::Concatenate(v) => {
            let mut live = live_out.clone();
            for n in v.iter().rev() {
                live = backref_live_in(n, &live);
            }
            live
        }
        Node::Alternate(v) if !v.is_empty() => {
            let mut live = HashSet::new();
            for n in v {
                live.extend(backref_live_in(n, live_out));
            }
            live
        }
        // Only the outside of the group sees the close's write as a kill; see
        // `collect_memo_unsound` for why the inside does not.
        Node::Capture { number, child, .. } => {
            let mut after = live_out.clone();
            after.remove(number);
            backref_live_in(child, &after)
        }
        Node::Loop { child, .. } => {
            let mut upper = live_out.clone();
            backref_reads(child, &mut upper);
            let mut live = backref_live_in(child, &upper);
            live.extend(live_out.iter().copied());
            live
        }
        Node::Atomic(child) => backref_live_in(child, live_out),
        Node::Lookaround { child, .. } => {
            let mut live = live_out.clone();
            backref_reads(child, &mut live);
            live
        }
        Node::ExpressionConditional { cond, yes, no } => {
            let mut live = backref_live_in(yes, live_out);
            live.extend(backref_live_in(no, live_out));
            backref_reads(cond, &mut live);
            live
        }
        _ => live_out.clone(),
    }
}

/// Collect the nodes whose memo point would be **unsound**, by address.
///
/// A memo point records that a matcher function failed at a position and trusts
/// that answer forever. That is a lie the moment the function's result depends
/// on more than the position — and the capture slots are the only such state, so
/// the question is exactly whether a live slot reaches the point. Most patterns
/// have no backreference at all and every node comes back sound, which is why
/// the caller only runs this when [`Node::memo_safe`] has already said otherwise.
///
/// Two kinds of node need different questions asked:
///
/// * A general loop's point stands at the loop's own re-entry, upstream of the
///   body, so it must account for what the body reads: that is `live_in`.
/// * Everything else wraps its own continuation, so `live_out` is the answer.
///
/// Recursion into a `Capture`'s child deliberately does **not** apply the kill
/// that [`backref_live_in`] applies. The close writes `(start, pos)`, and
/// `start` comes from the open, which is *upstream* of every vertex inside the
/// child: two visits to such a vertex at the same position can have begun the
/// group in different places and so write different text. The kill is only real
/// for a vertex that has the open ahead of it too.
pub(super) fn collect_memo_unsound(
    node: &Node,
    live_out: &HashSet<u32>,
    out: &mut HashSet<*const Node>,
) {
    let unsound = match node {
        Node::Loop { .. } => !backref_live_in(node, live_out).is_empty(),
        _ => !live_out.is_empty(),
    };
    if unsound {
        out.insert(ptr::from_ref(node));
    }
    match node {
        Node::Concatenate(v) => {
            let mut live = live_out.clone();
            for n in v.iter().rev() {
                collect_memo_unsound(n, &live, out);
                live = backref_live_in(n, &live);
            }
        }
        Node::Alternate(v) => {
            for n in v {
                collect_memo_unsound(n, live_out, out);
            }
        }
        Node::Capture { child, .. } | Node::Atomic(child) => {
            collect_memo_unsound(child, live_out, out);
        }
        Node::Loop { child, .. } | Node::Lookaround { child, .. } => {
            collect_memo_unsound(child, &backref_live_in(node, live_out), out);
        }
        Node::BackreferenceConditional { yes, no, .. } => {
            collect_memo_unsound(yes, live_out, out);
            collect_memo_unsound(no, live_out, out);
        }
        Node::ExpressionConditional { cond, yes, no } => {
            collect_memo_unsound(yes, live_out, out);
            collect_memo_unsound(no, live_out, out);
            collect_memo_unsound(cond, &backref_live_in(node, live_out), out);
        }
        _ => {}
    }
}

/// Whether a subtree can answer differently when it is re-entered after a
/// success.
///
/// This is the question that decides whether a loop over it can be driven by
/// iteration. The generated matcher uses the native stack as its backtrack
/// stack: a body function calls the loop's continuation, so the frame has to
/// survive in case that continuation fails and the body has another answer to
/// offer. A body with no second answer has nothing to keep the frame for, and
/// the loop can be a `while` instead of a recursion.
///
/// An alternation is the usual reason a body has a second answer, but it only
/// really has one if two branches can match at the same position. When the
/// branches' edge characters are pairwise disjoint the haystack itself picks
/// the branch, so re-entry has nothing left to try. `dir` is which edge
/// that is — the first character going forward, the last going backward —
/// because it is the character the matcher reads first, and it is the only one
/// disjointness gets to rule on.
///
/// Conservative in the safe direction: anything not understood is assumed to
/// have a choice point, which costs the iterative form and never correctness.
pub(super) fn has_choice_point(node: &Node, dir: Dir) -> bool {
    match node {
        // A fixed sequence of characters matches one way or not at all, and a
        // zero-width test answers yes or no.
        Node::Empty
        | Node::Nothing
        | Node::One(_)
        | Node::Notone(_)
        | Node::Set(_)
        | Node::Multi(_)
        | Node::Anchor(_)
        | Node::Boundary(_) => false,
        // Both produce at most one answer by construction -- that is what they
        // are for -- whatever is inside them.
        Node::Atomic(_) => false,
        // Conservative rather than reasoned: a lookaround is zero-width and
        // gives one answer, but in some dialects its captures outlive it, and a
        // loop driver that re-runs a body would have to reproduce them.
        Node::Lookaround { .. } => true,
        // Reading a group is deterministic, but the value read is state this
        // analysis does not track.
        Node::Backreference { .. } => true,
        Node::Concatenate(v) | Node::Alternate(v) => {
            // An alternation offers its later branches on re-entry unless the
            // branches are mutually exclusive, in which case at most one of
            // them was ever available at this position.
            (matches!(node, Node::Alternate(v2) if v2.len() > 1)
                && !branches_mutually_exclusive(v, dir))
                || v.iter().any(|n| has_choice_point(n, dir))
        }
        Node::Capture { child, .. } => has_choice_point(child, dir),
        Node::SingleLoop { min, max, kind, .. } | Node::Loop { min, max, kind, .. }
            if *kind == LoopKind::Atomic =>
        {
            let _ = (min, max);
            false
        }
        // An exact count has one way to run only if its body does; any other
        // bound can give back an iteration.
        Node::SingleLoop { min, max, .. } => min != max,
        Node::Loop {
            child, min, max, ..
        } => min != max || has_choice_point(child, dir),
        Node::BackreferenceConditional { yes, no, .. } => {
            has_choice_point(yes, dir) || has_choice_point(no, dir)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            has_choice_point(cond, dir) || has_choice_point(yes, dir) || has_choice_point(no, dir)
        }
    }
}

/// Whether no two branches of an alternation can match at the same position,
/// which is what makes trying a later branch on re-entry pointless.
///
/// Decided on the branches' edge characters alone: every branch must consume at
/// least one character, must present a known set at the edge the matcher reads
/// first, and those sets must be pairwise disjoint. A nullable branch matches
/// everywhere and so is never exclusive of anything, and an `Unknown` edge — an
/// anchor, a boundary, a backreference — is not a set this can compare.
///
/// The edge has to be the direction-appropriate one. Two branches of different
/// lengths, `ab` and `b`, have disjoint *first* sets, and going forward that
/// settles it. Going backward both are tried against the same end position and
/// both can succeed, giving the two answers this function exists to rule out;
/// their last sets are equal, so asking about the correct edge rejects them.
fn branches_mutually_exclusive(branches: &[Node], dir: Dir) -> bool {
    let mut sets = Vec::with_capacity(branches.len());
    for branch in branches {
        match adjacent_required_set(branch, dir) {
            FirstSet::Required(Some(set)) => sets.push(set),
            _ => return false,
        }
    }
    sets.iter()
        .enumerate()
        .all(|(i, a)| sets[i + 1..].iter().all(|b| classes_disjoint(a, b)))
}

/// The number of haystack *bytes* a subtree always consumes, if it is the same
/// every time.
///
/// A loop whose body has a fixed byte width does not have to remember where its
/// iterations started: the k-th one began `k * width` back, so unwinding a
/// greedy loop is arithmetic rather than a stack. `bytes_mode` is whether the
/// matcher reads raw bytes, in which case every unit is one byte; otherwise a
/// character's width is its UTF-8 length and a class only has one if all of its
/// members share it.
///
/// `None` means "not known to be fixed", which is always a safe answer.
pub(super) fn fixed_byte_width(node: &Node, bytes_mode: bool) -> Option<u32> {
    match node {
        Node::Empty | Node::Anchor(_) | Node::Boundary(_) => Some(0),
        Node::One(c) | Node::Notone(c) => {
            // `Notone` consumes one unit of whatever it *did* match, which in
            // character mode can be any width at all.
            if bytes_mode {
                Some(1)
            } else if matches!(node, Node::One(_)) {
                u32::try_from(c.len_utf8()).ok()
            } else {
                None
            }
        }
        // In byte mode a literal is one byte per character (`literal_needle`
        // maps each `char` to a `u8`), so its width is the character count, not
        // the UTF-8 encoding's length.
        Node::Multi(s) => u32::try_from(if bytes_mode {
            s.chars().count()
        } else {
            s.len()
        })
        .ok(),
        Node::Set(cc) => {
            if bytes_mode {
                Some(1)
            } else {
                class_fixed_utf8_width(cc)
            }
        }
        Node::Concatenate(v) => v
            .iter()
            .try_fold(0u32, |acc, n| Some(acc + fixed_byte_width(n, bytes_mode)?)),
        Node::Alternate(v) => {
            let mut it = v.iter().map(|n| fixed_byte_width(n, bytes_mode));
            let first = it.next()??;
            for w in it {
                if w? != first {
                    return None;
                }
            }
            Some(first)
        }
        Node::Capture { child, .. } | Node::Atomic(child) => fixed_byte_width(child, bytes_mode),
        Node::Lookaround { .. } => Some(0),
        Node::SingleLoop { unit, min, max, .. } if min == max => {
            let per = match unit {
                SingleUnit::One(c) if !bytes_mode => u32::try_from(c.len_utf8()).ok()?,
                SingleUnit::One(_) => 1,
                SingleUnit::Set(cc) if !bytes_mode => class_fixed_utf8_width(cc)?,
                _ => {
                    if bytes_mode {
                        1
                    } else {
                        return None;
                    }
                }
            };
            per.checked_mul(*min)
        }
        Node::Loop {
            child, min, max, ..
        } if min == max => fixed_byte_width(child, bytes_mode)?.checked_mul(*min),
        _ => None,
    }
}

/// The UTF-8 length shared by every character a class accepts, if there is one.
fn class_fixed_utf8_width(cc: &CharClass) -> Option<u32> {
    // A negated class accepts almost everything, so it has no shared width.
    if cc.negated || !cc.ops.is_empty() {
        return None;
    }
    let mut width: Option<u32> = None;
    for item in &cc.items {
        let (lo, hi) = match item {
            ClassItem::Range(lo, hi) => (*lo, *hi),
            _ => return None,
        };
        let w = u32::try_from(lo.len_utf8()).ok()?;
        if u32::try_from(hi.len_utf8()).ok()? != w {
            return None;
        }
        match width {
            None => width = Some(w),
            Some(prev) if prev == w => {}
            Some(_) => return None,
        }
    }
    width
}
