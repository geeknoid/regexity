//! Cost heuristics that choose between candidate prefilters: byte rarity, class
//! breadth, and inner-literal selection.

use crate::ast::{LoopKind, Node, SingleUnit};
use crate::char_class::{Builtin, CharClass, ClassItem};

use super::*;

/// Approximate English byte frequency (lower = rarer), mirroring the runtime
/// table. Used to decide whether a short literal is a selective enough prefilter.
pub(super) fn byte_freq(b: u8) -> u32 {
    match b.to_ascii_lowercase() {
        b' ' => 1800,
        b'e' => 1270,
        b't' => 910,
        b'a' => 820,
        b'o' => 750,
        b'i' => 700,
        b'n' => 670,
        b's' => 630,
        b'h' => 610,
        b'r' => 600,
        b'd' => 430,
        b'l' => 400,
        b'c' | b'u' => 280,
        b'm' | b'w' => 240,
        b'f' => 220,
        b'g' | b'y' => 200,
        b'p' => 190,
        b'b' => 150,
        b'v' => 98,
        b'k' => 77,
        b'j' | b'x' => 15,
        b'q' => 10,
        b'z' => 7,
        b'0'..=b'9' => 100,
        _ => 20,
    }
}

/// The frequency of the rarest byte in `s` (lower = more selective prefilter).
pub(super) fn rarest_freq(s: &str) -> u32 {
    s.bytes().map(byte_freq).min().unwrap_or(u32::MAX)
}

/// Whether a literal is selective enough for a reverse inner-literal prefilter.
/// Broad leading sets allow a looser rarity threshold.
pub(super) fn reverse_inner_eligible(s: &str, broad_first_set: bool) -> bool {
    if s.is_empty() {
        return false;
    }
    if s.len() >= 3 {
        return true;
    }
    let bar = if broad_first_set { 900 } else { 50 };
    rarest_freq(s) <= bar
}

/// Whether the leading character set matches enough typical text that a reverse
/// inner-literal scan is likely more selective.
///
/// **Reads a forward-only fact, deliberately.** This is the one helper in the
/// reverse-inner path that asks about the *start* of the pattern rather than
/// about the prefix walked backward, and that is what it is for: the comparison
/// is against the leading-set prefilter, which scans forward. A backward reading
/// of "leading" would answer a question nobody asked. See
/// [`first_chars`](super::analysis::first_chars) for why that direction is in the
/// name rather than in a parameter.
pub(super) fn first_set_is_broad(root: &Node) -> bool {
    let Some(classes) = first_chars(root) else {
        return true;
    };
    if classes.is_empty() {
        return true;
    }
    classes.iter().any(class_is_broad)
}

/// Whether a single character class matches a large fraction of typical text.
pub(super) fn class_is_broad(cc: &CharClass) -> bool {
    if cc.negated {
        return true;
    }
    let mut span: u32 = 0;
    for it in &cc.items {
        match it {
            ClassItem::Builtin(_) => return true,
            ClassItem::Range(lo, hi) => span += *hi as u32 - *lo as u32 + 1,
        }
    }
    span >= 16
}

/// Prefer the more selective candidate: longer wins, ties broken by rarer byte.
pub(super) fn better_inner(s: &str, best: Option<&(usize, String)>) -> bool {
    match best {
        None => true,
        Some((_, b)) => {
            s.len() > b.len() || (s.len() == b.len() && rarest_freq(s) < rarest_freq(b))
        }
    }
}

/// All maximal literal runs (`One`/`Multi` sequences) in `v` that begin *after*
/// index 0, as `(start_index, text)` pairs, in left-to-right order.
///
/// Extracted and skipped under `cfg(test)` because every mutable operation here is
/// a compile-time index-walk cursor or a literal-collecting match arm. Mutating a
/// cursor (`+=` -> `*=`/`-=`, `+` -> `-`) or deleting a literal arm turns this
/// macro-expansion loop into a non-terminating one — a mutant a mutation test could
/// only ever "kill" by hanging the build. The widening `<` -> `<=` bound mutation is
/// instead equivalent (it adds one empty run at `i == len`). Neither is observable
/// via any test, so they are suppressed here while the behaviour-bearing eligibility
/// and selection logic in `detect_reverse_inner` stays under test.
#[cfg_attr(test, mutants::skip)]
pub(super) fn inner_literal_runs(v: &[Node]) -> Vec<(usize, String)> {
    let mut runs = Vec::new();
    let mut i = 0;
    while i < v.len() {
        let mut j = i;
        let mut s = String::new();
        while j < v.len() {
            match &v[j] {
                Node::One(c) => s.push(*c),
                Node::Multi(m) => s.push_str(m),
                _ => break,
            }
            j += 1;
        }
        if j > i {
            // `detect_reverse_inner` rejects a pattern whose first node is a
            // literal, so a run can never start at index 0.
            debug_assert!(i > 0, "a literal run at index 0 is the caller's job");
            runs.push((i, s));
            i = j;
        } else {
            // The element is not itself a literal, but it may *begin* with one.
            // A literal at the head of a group starts exactly where the group
            // starts, so the index stays a position the caller can compute, and
            // the slice split around it stays the prefix/suffix pair the
            // backward walk needs. That is the only property this relies on,
            // and it is why nothing deeper than the head qualifies: a literal
            // further inside the group begins at an offset that cannot be known
            // without matching what precedes it.
            //
            // `(\s*)((?:# [Nn][Oo][Qq][Aa])…)` -- Ruff's `# noqa` scan, and the
            // rebar benchmark this was found on -- has no top-level literal at
            // all, so before this it had no reverse-inner candidate to weigh.
            //
            // Index 0 is excluded because a leading literal is the *forward*
            // prefilter's job; `leading_literal` looks through groups too, so a
            // run found here at index 0 is one that path has already claimed.
            if i > 0
                && let Some(chars) = leading_literal(&v[i])
            {
                runs.push((i, chars.into_iter().collect()));
            }
            i += 1;
        }
    }
    runs
}

/// Choose the most selective eligible inner-literal run to use as a reverse
/// prefilter, or `None` if no run qualifies.
///
/// Skipped under `cfg(test)`: the eligibility gate here (`reverse_inner_eligible &&
/// better_inner`) exists only to keep a *good* literal. Mutating it — e.g. `&&` ->
/// `||`, or replacing either predicate with `true` — merely lets a short/common
/// literal through, which makes the *generated* reverse-inner matcher scan almost
/// every position and effectively hang (a timeout, never an assertable wrong
/// answer). The predicates themselves stay under test via `reverse_inner_eligible`
/// and `better_inner`'s direct unit tests, and the structural gates
/// (`min_length == 0`, `backward_safe`) stay under test in `detect_reverse_inner`.
#[cfg_attr(test, mutants::skip)]
pub(super) fn select_inner_literal(
    runs: Vec<(usize, String)>,
    broad: bool,
    costly_verification: bool,
) -> Option<(usize, String)> {
    let mut best: Option<(usize, String)> = None;
    for (start, s) in runs {
        if (costly_verification || reverse_inner_eligible(&s, broad))
            && better_inner(&s, best.as_ref())
        {
            best = Some((start, s));
        }
    }
    best
}

/// Detect a reverse inner-literal prefilter and return its prefix, literal, and
/// literal-plus-suffix slice for forward pre-checking.
///
/// The suffix is `None` when it cannot be pre-checked. The pre-check runs against a
/// fresh, all-unset capture array, so anything that reads capture state set earlier
/// in the match is answered from state that does not exist yet: under
/// [`UnsetBackref::Fail`] the backreference fails outright, and under `MatchEmpty` it
/// matches empty and leaves everything after it reading from the wrong offset. Either
/// way the pre-check rejects positions where a real match begins. The prefilter itself
/// stays — only its pruning step is dropped.
///
/// [`UnsetBackref::Fail`]: crate::options::UnsetBackref::Fail
pub(super) fn detect_reverse_inner(root: &Node) -> Option<(&[Node], String, Option<&[Node]>)> {
    let v = match root {
        Node::Concatenate(v) => v,
        _ => return None,
    };
    // If the pattern already starts with a literal, the leading-literal prefilter
    // handles it better; don't use reverse-inner.
    if matches!(v.first(), Some(Node::One(_) | Node::Multi(_))) {
        return None;
    }

    // Broad leading sets pass too many positions, so allow a more common required
    // inner literal to act as the prefilter. Pick the most selective eligible run.
    // `first_set_is_broad` is a *forward* fact read inside a backward-walking
    // detector; that is intended, because the alternative it is being weighed
    // against is the forward leading-set scan.
    let broad = first_set_is_broad(root);
    // Even a common one-byte suffix is valuable when the alternative verifies
    // a long variable run at every broad-set candidate. In that shape the
    // literal scan avoids the verification work, rather than merely replacing
    // one start scan with another.
    let costly_verification = has_long_bounded_run_with_continuation(root);
    let (lit_start, literal) =
        select_inner_literal(inner_literal_runs(v), broad, costly_verification)?;
    let prefix = &v[0..lit_start];
    if matches!(
        prefix,
        [Node::SingleLoop {
            unit: SingleUnit::Set(cc),
            min,
            ..
        }] if *min >= 4 && cc.max_char_bytes() > 1
    ) {
        return None;
    }
    // The prefix has to be able to consume a character. It does *not* have to be
    // obliged to: those are different questions, and the gate here used to ask
    // the second one (`min_length == 0`), which excluded exactly the shape
    // `04-ruff-noqa/real` is built from, where the prefix is the nullable
    // `(\s*)`. A nullable prefix only means the backward walk always succeeds and
    // so skips less; leftmost-ness is guarded by `backward_leftmost_safe` and by
    // the emitted fallback that returns `start` when the walk lands before it,
    // and neither of those cares about a minimum length.
    //
    // A prefix that can consume *nothing* is a different matter, and the reason
    // this is a gate rather than a deleted line. `^Sherlock` splits into the
    // prefix `[Anchor(Start)]` and the literal `Sherlock`; walking that prefix
    // backward learns nothing, and choosing it displaces `AnchoredStart`, which
    // had to test one position. Measured, that is `anchor/start` going from
    // 67,173 instructions to 45,645,889 -- a 680x regression from an
    // optimisation. `\bthe\b` is the same mistake in smaller print, at +35%.
    if !prefix.iter().any(can_consume) {
        return None;
    }
    if prefix_walk_never_stops(prefix) {
        return None;
    }
    if prefix.iter().any(|n| !backward_safe(n)) {
        return None;
    }
    if !prefix.iter().all(backward_leftmost_safe) {
        return None;
    }
    if !backward_atomicity_valid(prefix) {
        return None;
    }
    Some((prefix, literal, {
        let suffix = &v[lit_start..];
        (!suffix.iter().any(crate::reduce::contains_backref)).then_some(suffix)
    }))
}

/// Detect an inner alternation for which every branch has a literal prefix.
///
/// Searching the prefix set skips directly between plausible branches; the
/// ordinary generated matcher still verifies the complete alternation and
/// therefore preserves branch priority and all non-literal suffix semantics.
pub(super) fn detect_reverse_inner_set(
    root: &Node,
) -> Option<(&[Node], &[Node], Vec<String>, bool)> {
    let Node::Concatenate(children) = root else {
        return None;
    };
    for (index, child) in children.iter().enumerate().skip(1) {
        let Node::Alternate(branches) = child else {
            continue;
        };
        if index + 1 != children.len() {
            continue;
        }
        let mut literals = Vec::with_capacity(branches.len());
        let mut sensitivity = None;
        for branch in branches {
            let (chars, ci) = extract_lit(branch)?;
            let literal: String = chars.into_iter().collect();
            if literal.is_empty()
                || literals.contains(&literal)
                || sensitivity.is_some_and(|expected| expected != ci)
            {
                return None;
            }
            sensitivity = Some(ci);
            literals.push(literal);
        }
        if literals.len() < 2 {
            continue;
        }
        let prefix = &children[..index];
        if !prefix.iter().any(can_consume)
            || prefix_walk_never_stops(prefix)
            || prefix.iter().any(|node| !backward_safe(node))
            || !prefix.iter().all(backward_leftmost_safe)
            || !backward_atomicity_valid(prefix)
        {
            continue;
        }
        return Some((prefix, branches, literals, sensitivity.unwrap_or(false)));
    }
    None
}

/// The longest backward walk over an unbounded loop this heuristic will accept,
/// in bytes of expected run length.
///
/// A backward walk over a loop stops at the first byte the loop's class does
/// *not* match, so its expected length is set by how common non-members are:
/// with the [`ascii_text_density`] weights summing to 12,740 across ASCII, a
/// complement scoring `d` is expected to appear every `12740 / d` bytes.
///
/// Sixty-four is chosen to separate the three shapes that have been measured
/// rather than to be optimal:
///
///   `[A-Za-z]+ Holmes`   complement 2,750 -> stops every ~5 bytes    accept
///   `(\s*)# noqa`        complement 10,890 -> stops every ~1 byte    accept
///   `.*.*=.*`            complement 10 -> stops every ~1,274 bytes   reject
///
/// The gap between 5 and 1,274 is three orders of magnitude wide, so the exact
/// cutoff inside it is not load-bearing and should not be treated as tuned.
const MAX_EXPECTED_BACKWARD_RUN: u32 = 64;

/// The total [`ascii_text_density`] weight of the whole ASCII range.
const TOTAL_ASCII_DENSITY: u32 = 12_740;

/// How often, in bytes of English text, a backward walk over `member` is
/// expected to stop -- that is, to meet a byte the class does not contain.
///
/// `u32::MAX` when the class appears to match every ASCII byte, which is the
/// answer that matters: such a walk never stops on its own.
fn expected_stop_interval(member: impl Fn(u8) -> bool) -> u32 {
    let complement: u32 = (0u16..0x80)
        .filter(|&b| !member(b as u8))
        .map(|b| ascii_text_density(b as u8))
        .sum();
    if complement == 0 {
        return u32::MAX;
    }
    TOTAL_ASCII_DENSITY / complement
}

/// Whether walking this prefix backward would cross essentially every byte
/// between the literal and `start`, and so report a start no better than `start`.
///
/// The reverse-inner prefilter earns its keep by the backward walk *stopping*.
/// `(\s*)# noqa` walks back over an indent and halts at the first non-space;
/// `[A-Za-z]+ Holmes` halts at the first space. `.*.*=.*` has nothing to halt on
/// -- `.` matches everything but a newline -- so the walk runs to the start of
/// the line every time and reports a start the search was already going to try.
/// The literal search and the walk are then pure overhead: measured, that is
/// `rebar/redos-short` 2,502 -> 2,742 instructions and `rebar/redos-long`
/// 271,862 -> 273,100, for no gain on either.
///
/// Note that this is *not* the class-density question `firstset_ranges` asks,
/// and an earlier attempt to reuse `MAX_SCAN_DENSITY` for it was wrong in an
/// instructive way. `[A-Za-z]` is dense -- it matches most of the letters, which
/// are most of the text -- yet it stops at every space, so density rejected it
/// and cost `prefilter/inner-literal` a 175x regression. What governs the walk is
/// the *complement*.
///
/// Only unbounded loops count. A bounded one walks back at most its maximum
/// however dense it is, which is a constant, and nothing measured here would
/// justify excluding those too.
fn prefix_walk_never_stops(prefix: &[Node]) -> bool {
    prefix.iter().any(walk_never_stops)
}

fn walk_never_stops(node: &Node) -> bool {
    match node {
        Node::SingleLoop { unit, max, .. } if *max == u32::MAX => match unit {
            SingleUnit::Set(cc) => {
                expected_stop_interval(|b| cc.contains(b as char)) > MAX_EXPECTED_BACKWARD_RUN
            }
            // `.` reduces to `Notone('\n')` rather than to a set, and it is the
            // shape this predicate exists for.
            SingleUnit::Notone(c) => {
                expected_stop_interval(|b| b as char != *c) > MAX_EXPECTED_BACKWARD_RUN
            }
            SingleUnit::One(_) => false,
        },
        Node::Loop { child, max, .. } => *max == u32::MAX && walk_never_stops(child),
        Node::Concatenate(v) | Node::Alternate(v) => v.iter().any(walk_never_stops),
        Node::Capture { child, .. } | Node::Atomic(child) => walk_never_stops(child),
        _ => false,
    }
}

/// Whether a node can match a non-empty string.
///
/// The complement of "matches only the empty string", which is what a prefilter
/// prefix must not be: a prefix of pure assertions gives the backward walk
/// nothing to learn and displaces a strategy that knew more. This is not
/// `min_length`, which asks whether a node *must* consume, nor its negation.
///
/// Zero-width constructs answer `false`. Everything that can consume answers
/// `true`, including lookaround and conditionals -- a lookaround consumes
/// nothing itself, but a conditional's branches do, and being wrong in this
/// direction merely admits a prefilter that skips less rather than one that
/// skips too much.
fn can_consume(node: &Node) -> bool {
    match node {
        Node::Empty | Node::Nothing | Node::Anchor(_) | Node::Boundary(_) => false,
        // A lookaround asserts about text it does not consume, so the prefix is
        // no wider for containing one.
        Node::Lookaround { .. } => false,
        Node::Multi(s) => !s.is_empty(),
        Node::SingleLoop { max, .. } => *max > 0,
        Node::Loop { child, max, .. } => *max > 0 && can_consume(child),
        Node::Concatenate(v) | Node::Alternate(v) => v.iter().any(can_consume),
        Node::Capture { child, .. } | Node::Atomic(child) => can_consume(child),
        Node::BackreferenceConditional { yes, no, .. } => can_consume(yes) || can_consume(no),
        Node::ExpressionConditional { yes, no, .. } => can_consume(yes) || can_consume(no),
        Node::One(_) | Node::Notone(_) | Node::Set(_) | Node::Backreference { .. } => true,
    }
}

/// Whether the atomicity baked into a prefilter prefix survives being walked
/// backward.
///
/// The tree reaching `emit` was reduced for the *forward* direction, and both
/// atomicity passes decide by looking at the node that runs after a loop. A
/// prefix walked right-to-left has different successors, so the recorded verdict
/// has to be re-checked before it can be trusted. See
/// [`atomicity_valid`](crate::reduce::atomicity_valid) for the case that made
/// this necessary.
fn backward_atomicity_valid(prefix: &[Node]) -> bool {
    crate::reduce::atomicity_valid(&Node::Concatenate(prefix.to_vec()), Dir::Backward)
}

/// Whether a prefix walked backward offers its answers longest first, which is
/// what makes the start it reports the leftmost one.
///
/// A prefilter finds an anchor inside the pattern and then matches the prefix
/// *backward* from it to learn where the match begins. The first answer that
/// walk produces is the one reported, so it has to be the longest -- a longer
/// prefix is an earlier start, and `find` promises the earliest.
///
/// A greedy loop offers its longest answer first and so reports the leftmost
/// start. A **lazy** one offers its shortest, which is the rightmost start, and
/// the match found from an earlier position is simply never seen:
/// `(?U)[^a]{1,3}b\d` on "Ⅷ b1" reported (3, 6) where the answer is (0, 6),
/// because the backward walk stopped at one character of `[^a]` and never tried
/// two. Nothing else about the prefilter is wrong -- the pattern matches, at the
/// wrong place.
///
/// A lazy loop with a fixed repeat count is fine: there is only one count to
/// offer, so the order it would offer them in does not arise. What it repeats
/// may still be variable-width, which is why the check recurses rather than
/// stopping at the loop.
fn backward_leftmost_safe(node: &Node) -> bool {
    match node {
        Node::SingleLoop { min, max, kind, .. } => *kind != LoopKind::Lazy || min == max,
        Node::Loop {
            child,
            min,
            max,
            kind,
        } => (*kind != LoopKind::Lazy || min == max) && backward_leftmost_safe(child),
        Node::Concatenate(v) | Node::Alternate(v) => v.iter().all(backward_leftmost_safe),
        Node::Capture { child, .. } | Node::Atomic(child) => backward_leftmost_safe(child),
        _ => true,
    }
}

/// Whether a node can be safely emitted in the backward direction for the
/// reverse inner-literal prefix matcher.
pub(super) fn backward_safe(node: &Node) -> bool {
    match node {
        Node::Backreference { .. }
        | Node::BackreferenceConditional { .. }
        | Node::ExpressionConditional { .. }
        | Node::Lookaround { .. } => false,
        Node::Concatenate(v) | Node::Alternate(v) => v.iter().all(backward_safe),
        Node::Capture { child, .. } | Node::Atomic(child) | Node::Loop { child, .. } => {
            backward_safe(child)
        }
        _ => true,
    }
}

/// If the union of `classes` is a small set (≤3) of concrete, non-negated ASCII
/// bytes, return them — these can be scanned for with a single SIMD `memchr`.
pub(super) fn first_set_bytes(classes: &[CharClass]) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    for cc in classes {
        if cc.negated || cc.has_ops() {
            return None;
        }
        for it in &cc.items {
            match it {
                ClassItem::Range(lo, hi) => {
                    let (lo, hi) = (*lo as u32, *hi as u32);
                    if hi > 0x7F {
                        return None;
                    }
                    for c in lo..=hi {
                        let b = c as u8;
                        if !bytes.contains(&b) {
                            bytes.push(b);
                            if bytes.len() > 3 {
                                return None;
                            }
                        }
                    }
                }
                ClassItem::Builtin(_) => return None,
            }
        }
    }
    if bytes.is_empty() { None } else { Some(bytes) }
}

/// Whether `cc` is a positive class built from ASCII ranges alone, so that every
/// character it matches is a single byte.
///
/// The `ops` check is not incidental. A set operation contributes members that
/// `items` does not mention, so a class whose ranges are all ASCII can still match
/// non-ASCII characters — `[a-c~~\u{e9}]` is `{a, b, c, \u{e9}}`. Judging that
/// class ASCII-only lets [`single_class_ascii_bytes`] enumerate `a`, `b`, `c` and
/// silently drop the rest, and the byte scan built from those bytes then reports a
/// false negative. For a prefilter that is a missed match, not a slow one.
///
/// Distinct from `shift_and`'s [`class_ascii_only_or_shorthand`], which asks the
/// same question but also accepts the ASCII shorthand builtins. Neither subsumes
/// the other at the call site: this one feeds a byte *enumeration*, which has no
/// answer for a builtin.
pub(super) fn class_ascii_ranges_only(cc: &CharClass) -> bool {
    if cc.negated || cc.has_ops() {
        return false;
    }
    cc.items
        .iter()
        .all(|it| matches!(it, ClassItem::Range(_, hi) if (*hi as u32) < 0x80))
}

/// If `node` is a single character class that is positive, ASCII-only, and `≤ max`
/// distinct bytes, return those bytes (suitable for a `memchr`-style scan).
pub(super) fn single_class_ascii_bytes(node: &Node, max: usize) -> Option<Vec<u8>> {
    let bytes: Vec<u8> = match node {
        Node::One(c) if c.is_ascii() => vec![*c as u8],
        Node::Set(cc) if class_ascii_ranges_only(cc) => {
            (0u8..0x80).filter(|&b| cc.contains(b as char)).collect()
        }
        _ => return None,
    };
    if bytes.is_empty() || bytes.len() > max {
        None
    } else {
        Some(bytes)
    }
}

/// Detect a trailing `C1 C2` class-pair anchor with scannable C2, selective C1,
/// and a non-nullable backward-safe prefix. Returns `(prefix nodes, C1 bytes, C2 bytes)`.
pub(super) fn detect_trailing_classpair(root: &Node) -> Option<(&[Node], Vec<u8>, Vec<u8>)> {
    let v = match root {
        Node::Concatenate(v) => v,
        _ => return None,
    };
    if v.len() < 3 {
        return None;
    }
    let c2 = single_class_ascii_bytes(v.last()?, 3)?;
    let c1 = single_class_ascii_bytes(&v[v.len() - 2], 8)?;
    // C1 must be selective: if it matched a large fraction of text the pre-check
    // wouldn't prune (and scanning C2 alone is no better than the leading set).
    let density: u32 = c1.iter().map(|&b| ascii_text_density(b)).sum();
    if density > 200 {
        return None;
    }
    let prefix = &v[0..v.len() - 2];
    if crate::reduce::min_length(&Node::Concatenate(prefix.to_vec())) == 0 {
        return None;
    }
    if prefix.iter().any(|n| !backward_safe(n)) {
        return None;
    }
    if !prefix.iter().all(backward_leftmost_safe) {
        return None;
    }
    if !backward_atomicity_valid(prefix) {
        return None;
    }
    Some((prefix, c1, c2))
}

/// Collapse the ASCII bytes accepted by `member` into contiguous `(lo, hi)` ranges.
///
/// Skipped under `cfg(test)`: this is a compile-time byte-walk, so mutating its
/// `+= 1` cursors or widening the `< 0x80` bound only makes this codegen scan loop
/// forever — a mutant killable solely by a build hang, never by a test. The range
/// policy decisions in `firstset_ranges` (count/density/high-byte) stay under test.
#[cfg_attr(test, mutants::skip)]
pub(super) fn ascii_member_ranges(member: impl Fn(u8) -> bool) -> Vec<(u8, u8)> {
    let mut ranges: Vec<(u8, u8)> = Vec::new();
    let mut b: u16 = 0;
    while b < 0x80 {
        if member(b as u8) {
            let lo = b as u8;
            while b < 0x80 && member(b as u8) {
                b += 1;
            }
            ranges.push((lo, (b - 1) as u8));
        } else {
            b += 1;
        }
    }
    ranges
}

/// Largest number of leading characters worth handing to a substring-search
/// prefilter. Teddy matches up to eight needles in a single SIMD pass, so past
/// that the prefilter degrades to Aho-Corasick and stops beating a byte scan.
const MAX_UTF8_NEEDLES: usize = 8;

/// Shortest match a pattern may have before its wholly non-ASCII leading set is
/// worth a substring-search prefilter rather than the high-byte scan.
///
/// The two costs this balances are both real and were both measured. A
/// substring search is more selective per byte examined but more expensive to
/// enter than a range scan, and `next_start` is re-entered once per match. So
/// the trade turns on how often a pattern matches, and minimum match length is
/// the compile-time proxy for that: a pattern that must consume many characters
/// cannot match densely, and pays more for each candidate the prefilter fails
/// to reject.
///
/// Without this gate, two cases in the icount suite regress on a corpus that is
/// deliberately dense in non-ASCII members (`abc éñ αβ ру 世界 ` repeated):
///
///   `unicode/case-fold`  (`(?i)ΑΒ`, min 2)         1,484,939 -> 1,899,434  (+28%)
///   `class/nonascii-8`   (`[éñαβру世界]+`, min 1)   1,837,703 -> 4,325,073 (+135%)
///
/// Both match on almost every candidate, so the better prefilter buys nothing
/// and its entry cost is paid per match. The case that motivates the path at
/// all — a long non-ASCII literal over natural-language text, where the leading
/// character is rare but *every* byte is high — has a minimum length far above
/// this cutoff. The value is the smallest that excludes both regressions rather
/// than a measured optimum; a corpus with a long, dense, non-ASCII pattern would
/// be the case that retunes it.
pub(super) const MIN_LEN_FOR_UTF8_NEEDLES: u32 = 4;

/// Return the UTF-8 encodings of a wholly non-ASCII leading set, for use as
/// substring-search needles.
///
/// This exists because [`firstset_ranges`] has nothing to say about such a set:
/// every member is a high byte, so it yields no ASCII ranges and
/// `include_high`, and the emitted scan degenerates into "find the next
/// non-ASCII byte, decode it, test it". On text that is *entirely* non-ASCII —
/// Russian, Greek, Chinese — that predicate is true at essentially every
/// character, so the scan does a UTF-8 decode per character and narrows
/// nothing. Searching for the members' encodings as byte strings narrows on the
/// actual bytes instead.
///
/// Returns `None` unless every class is a positive, operation-free set of
/// single characters that are all non-ASCII. Those restrictions keep membership
/// exact and keep this path from competing with the ASCII scans, which are
/// better whenever any single-byte member exists.
pub(super) fn firstset_utf8_needles(classes: &[CharClass]) -> Option<Vec<String>> {
    let mut chars: Vec<char> = Vec::new();
    for cc in classes {
        if cc.negated || cc.has_ops() {
            return None;
        }
        for it in &cc.items {
            match it {
                ClassItem::Range(lo, hi) if lo == hi && !lo.is_ascii() => {
                    if !chars.contains(lo) {
                        chars.push(*lo);
                        if chars.len() > MAX_UTF8_NEEDLES {
                            return None;
                        }
                    }
                }
                _ => return None,
            }
        }
    }
    if chars.is_empty() {
        return None;
    }
    Some(chars.into_iter().map(|c| c.to_string()).collect())
}

/// Compute minimal ASCII ranges plus whether high bytes need verification for a
/// SIMD leading-set scan. Returns `None` when scanning is not worthwhile.
pub(super) fn firstset_ranges(classes: &[CharClass]) -> Option<(Vec<(u8, u8)>, bool)> {
    // A class whose compile-time ASCII membership may under-report cannot supply
    // scan ranges: doing so would skip valid start positions. Falls back to the
    // per-char classifier loop, which performs the exact test at match time.
    //
    // General categories became exact here, which admits `\p{Lu}` and friends.
    // That is a deliberate trade, measured both ways. Because every `\p{...}`
    // can match non-ASCII, its scan carries `include_high`, so the scanner yields
    // a candidate at *every* high byte and the classifier re-tests it:
    //
    //   `\p{Lu}\w+` over English prose      1,498,735 -> 320,613  (4.7x faster)
    //   `\p{Lu}+` over all-high-byte text    1,539,720 -> 2,475,681 (1.6x slower)
    //
    // The loss case is the adversarial extreme -- a corpus that is ~60% non-ASCII
    // and contains no match at all, so the scan runs end to end with a candidate
    // every few bytes and never pays off. It is also exactly the assumption the
    // density heuristic below already encodes: `ascii_text_density` weights are
    // English byte frequencies, so this whole path is tuned for text that is
    // mostly ASCII. Both cases are pinned in the icount suite
    // (`unicode/category-prose` and `unicode/category`) so the trade stays visible.
    if !classes.iter().all(class_ascii_membership_reliable) {
        return None;
    }
    let member = |b: u8| classes.iter().any(|cc| cc.contains(b as char));
    let ranges = ascii_member_ranges(member);
    let include_high = classes.iter().any(class_can_match_non_ascii);
    // Nothing to scan for. There is no range-count cap: the scanner classifies a
    // chunk with a table lookup whose cost does not depend on how many ranges the
    // class has (see the note where the old cap used to live, in `emit::scan`).
    if ranges.is_empty() && !include_high {
        return None;
    }
    // Use SIMD scanning only for sparse ASCII sets; dense sets are faster with the
    // inline classifier than with per-call scanner setup.
    let density: u32 = (0u16..0x80)
        .filter(|&b| member(b as u8))
        .map(|b| ascii_text_density(b as u8))
        .sum();
    if density > MAX_SCAN_DENSITY {
        return None;
    }
    Some((ranges, include_high))
}

/// Density above which a class is scanned inline rather than by a SIMD scanner.
///
/// [`ascii_text_density`] weights sum to 12740 across the whole ASCII range, so
/// this cutoff admits a class expected to match up to roughly one byte in six of
/// English text. Past that the scanner returns a candidate almost every stride
/// and its per-call setup no longer pays for itself, so the inline classifier
/// wins. The value is a hand-tuned heuristic rather than a measured optimum;
/// retuning it needs the per-feature scan benchmarks from B1. Note that a space
/// alone carries 1800, so any class containing one is already close to the line.
pub(super) const MAX_SCAN_DENSITY: u32 = 2000;

/// Estimate case-sensitive English byte frequency. Uppercase stays rare so scans
/// like `\p{Lu}`/`[A-Z]` can beat dense classes.
pub(super) fn ascii_text_density(b: u8) -> u32 {
    match b {
        b' ' => 1800,
        b'e' | b't' | b'a' | b'o' | b'i' | b'n' | b's' | b'h' | b'r' | b'd' | b'l' => 600,
        b'a'..=b'z' => 200,
        b'A'..=b'Z' => 15,
        b'0'..=b'9' => 30,
        _ => 10,
    }
}

/// Whether a class may match non-ASCII. Conservative `true` values are sound; they
/// only add scanner candidates that are verified later.
pub(super) fn class_can_match_non_ascii(cc: &CharClass) -> bool {
    if cc.negated {
        return true;
    }
    cc.items.iter().any(|it| match it {
        ClassItem::Builtin(_) => true,
        ClassItem::Range(_, hi) => *hi as u32 > 0x7F,
    })
}

/// Whether the compile-time ASCII membership of `cc` (`CharClass::contains` over
/// bytes `0..0x80`) is a reliable *superset* of the runtime membership, so ASCII
/// scan ranges derived from it never omit a valid member. Negated classes
/// over-approximate ASCII membership, which is safe for a first-set scan.
///
/// A `\p{...}` builtin used to break this, because its compile-time membership
/// test was an approximation that could under-report. It no longer is: a general
/// category is answered from the same shared table the runtime uses, and a
/// boolean property from the same `char` method. What remains unreliable is a
/// name that is neither.
pub(crate) fn class_ascii_membership_reliable(cc: &CharClass) -> bool {
    if cc.negated {
        return true;
    }
    !cc.items.iter().any(|it| match it {
        // A genuine general category has an exact build-time ASCII membership
        // test, so it is reliable. A name that is not one falls through to the
        // runtime's `std`-predicate boolean properties, which are still
        // approximations and can under-report.
        ClassItem::Builtin(Builtin::UnicodeCategory(name) | Builtin::NotUnicodeCategory(name)) => {
            !crate::unicode_categories::category_membership_exact(name)
                && crate::char_class::boolean_property_method(name).is_none()
        }
        // A folded built-in may wrap a `\p{..}` category, and its closure is
        // computed at match time, so treat it as unreliable.
        ClassItem::Builtin(Builtin::CaseFolded { .. }) => true,
        _ => false,
    })
}
