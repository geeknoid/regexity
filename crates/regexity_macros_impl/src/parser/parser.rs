//! The parser's mutable cursor state and the entry points that drive it.
//!
//! The grammar itself lives in the sibling modules: [`super::grammar`] for
//! structure, [`super::class`] for character classes, [`super::escape`] for
//! backslash escapes.

use crate::fast_hash::FastHashMap;

use super::prescan::DuplicateName;
use super::{PResult, ParsedRegex};
use crate::builder::regex_options::RegexOptions;
#[cfg(test)]
use crate::dialect::Dialect;
use crate::dialect::DialectProfile;

/// How deeply a pattern may nest before parsing gives up.
///
/// The parser is recursive descent and the tree it builds is walked recursively
/// again by `reduce` and by `emit`, so nesting depth is bounded by the *native*
/// stack, which nothing here controls. Unbounded, a pattern of a few thousand
/// nested groups does not produce a compile error: it overflows the stack of
/// whatever process is expanding the macro. Inside `rustc` that is a SIGSEGV
/// reported as "rustc unexpectedly overflowed its stack! this is a bug", which
/// blames the compiler for a pattern we could have rejected.
///
/// The value is chosen from where the real limit actually is rather than from
/// taste: the deepest of the three passes overflows an 8 MiB stack at a little
/// under 1500 levels, so this leaves roughly an order of magnitude of headroom
/// for smaller stacks and for whichever pass grows its frames next. Patterns
/// that nest even 100 deep are already pathological -- the whole hand-written
/// corpus peaks in the single digits.
pub(crate) const MAX_NESTING_DEPTH: u32 = 128;

pub(super) struct Parser {
    pub(super) chars: Vec<char>,
    pub(super) pos: usize,
    pub(super) next_capture: u32,
    /// Capture groups whose closing `)` has not been seen yet, innermost last.
    ///
    /// A backreference that appears lexically inside the group it names can
    /// never see a completed capture, and engines disagree sharply about what
    /// that means, so the dialect decides. See [`DialectProfile::open_group_backref`].
    pub(super) open_captures: Vec<u32>,
    pub(super) capture_names: FastHashMap<String, u32>,
    /// Names declared so far by the *parser's* walk, with the number each took.
    ///
    /// Separate from `capture_names`, which the pre-scan fills in before parsing
    /// starts and which therefore already knows about names not yet reached.
    /// Shared numbering has to be decided from what has been declared *so far*,
    /// or a first declaration would reuse a number it has not taken yet.
    pub(super) declared_names: FastHashMap<String, u32>,
    /// Currently active options, including scoped inline options.
    pub(super) options: RegexOptions,
    /// The selected dialect's resolved answers. Unlike `options` this is global:
    /// inline `(?i)` syntax can change flags mid-pattern, but not the language
    /// the pattern is written in.
    pub(super) profile: DialectProfile,
    /// Total number of capturing groups, computed during the capture pre-scan.
    pub(super) capture_count_final: u32,
    /// The byte that terminates a line for `^`/`$`/`.` (default `\n`).
    pub(super) line_terminator: u8,
    /// Current nesting depth, maintained by [`Parser::parse_alternation`].
    pub(super) depth: u32,
    /// How many lookarounds -- and conditional conditions, which are evaluated
    /// as one -- the cursor is inside.
    ///
    /// `\K` is refused in there. An assertion's body is matched against
    /// `accept` rather than against the rest of the pattern, so a reported start
    /// written inside one would survive an assertion whose enclosing branch went
    /// on to fail. PCRE2 refuses it too, and has since 10.38.
    pub(super) assertion_depth: u32,
    /// How many *lookbehinds* the cursor is inside.
    ///
    /// Tracked separately from [`Self::assertion_depth`] because a lookbehind
    /// body is compiled right to left, and a subroutine call is compiled once
    /// and shared between its call sites, so a group called from both directions
    /// would get whichever body the first call site asked for.
    pub(super) behind_depth: u32,
    /// A capture name the pre-scan saw declared twice, if any.
    pub(super) duplicate_name: Option<DuplicateName>,
}

/// Parse `pattern` with the given top-level `options` (line terminator `\n`).
#[cfg(test)]
pub(crate) fn parse(pattern: &str, options: RegexOptions) -> PResult<ParsedRegex> {
    // Tests that predate dialects assume the full construct set is available.
    parse_with(pattern, options, b'\n', Dialect::Pcre.profile())
}

/// Parse `pattern` with the given top-level `options` and line-terminator byte.
pub(crate) fn parse_with(
    pattern: &str,
    options: RegexOptions,
    line_terminator: u8,
    profile: DialectProfile,
) -> PResult<ParsedRegex> {
    let mut parser = Parser {
        chars: pattern.chars().collect(),
        pos: 0,
        next_capture: 0,
        open_captures: Vec::new(),
        capture_names: FastHashMap::default(),
        declared_names: FastHashMap::default(),
        options,
        profile,
        capture_count_final: 0,
        line_terminator,
        depth: 0,
        assertion_depth: 0,
        behind_depth: 0,
        duplicate_name: None,
    };
    // Pre-scan to assign capture numbers left-to-right by opening paren.
    parser.prescan_captures();
    // Names are recorded by a map insert, so without this the last writer wins
    // and the earlier group silently loses its name while keeping its number.
    // Every engine this crate models rejects the pattern instead: PCRE without
    // `(?J)` reports "two named subpatterns have the same name", Python
    // "redefinition of group name", and JavaScript "Duplicate capture group
    // name". .NET is the exception: it gives both groups the *same
    // number*, which the `DotNet` dialect implements, so the pre-scan reports no
    // duplicate there and this rejection never fires.
    if let Some(duplicate) = parser.duplicate_name.take() {
        parser.pos = duplicate.at;
        return Err(parser.err(format!(
            "capture group name `{}` is declared more than once; it is already group {}",
            duplicate.name, duplicate.first,
        )));
    }
    parser.capture_count_final = parser.next_capture;
    parser.next_capture = 0;
    let root = parser.parse_alternation()?;
    if parser.pos != parser.chars.len() {
        return Err(parser.err("unexpected ')'"));
    }
    // The pre-scan's total is not merely a reported statistic: it bounds
    // backreferences, disambiguates octal escapes from backrefs, and resolves
    // names to numbers, so a disagreement between the two walkers changes
    // *parsing decisions*. Reconciling them here catches every way the
    // simplified pre-scan grammar can drift from the real one — including ways
    // not yet thought of — instead of requiring each to be found by its symptom.
    assert_eq!(
        parser.next_capture, parser.capture_count_final,
        "internal error: the capture pre-scan and the parser disagree on how many \
         capturing groups {pattern:?} has. This is a bug in regexity, not in the \
         pattern; please report it."
    );
    let capture_count = if profile.elides_zero_repetitions() {
        let mut surviving = Vec::new();
        root.capture_numbers(&mut surviving);
        surviving.sort_unstable();
        // Preserve original IDs (including holes), but omit names of dropped groups.
        parser
            .capture_names
            .retain(|_, number| surviving.binary_search(number).is_ok());
        surviving.last().copied().unwrap_or(0)
    } else {
        parser.capture_total()
    };
    Ok(ParsedRegex {
        root,
        capture_count,
        capture_names: parser.capture_names,
    })
}
