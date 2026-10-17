//! Flattening a Thompson NFA into the static program the generated Pike-VM
//! floor (P8) walks.
//!
//! # Why a second lowering of the same NFA
//!
//! [`super::determinize`] turns the NFA into a *deterministic* table: it walks
//! every byte class from every reachable state set at build time, and the whole
//! tier exists on the premise that the (possibly exponential) blow-up costs
//! nothing because it happens at compile time. That premise fails for a pattern
//! whose reachable state sets are themselves wide -- the automaton is small, but
//! its subset construction is not, and [`super::MAX_TABLE_BYTES`] declines
//! exactly those patterns.
//!
//! A Pike VM never determinizes. It walks the *same* NFA directly, one byte at a
//! time, carrying an explicit active-thread list instead of a precomputed state
//! set. That makes every step `O(states)` instead of `O(1)`, but it makes
//! *construction* `O(states)` too: nothing here can blow up. It is the floor
//! underneath the DFA tier, not a replacement for it -- a pattern the table
//! could not afford still gets a linear-time answer, just a constant factor
//! slower one.
//!
//! # Capture-erased and tagged forms
//!
//! [`compile`] builds the capture-erased form: a thread carries only the byte
//! position its search began at, which is all `is_match`, `find` and `count`
//! need. [`compile_tagged`] builds the same program with the `Save`
//! pseudo-instructions [`super::nfa::build`] already emits under its
//! `captures` flag, so a thread additionally carries one slot per capture
//! group and the search can publish groups directly. That second form is what
//! makes the floor *total* for `captures`, `replace` and `split` (P8): the
//! one-pass tier ([`super::onepass`]) covers only unambiguous programs, so an
//! ambiguous regular expression has no other bounded capture-publishing
//! backend.
//!
//! Nothing here merges capture histories across threads. The runtime keeps at
//! most one history per program state per position -- the highest-priority
//! path that reached it, which is the only one leftmost-first semantics can
//! ever report -- so memory stays `O(states × slots)` rather than growing a
//! vector per live path. See `regexity::helpers::nfa::find_span_captures`.
//!
//! Right-to-left *search* (`RegexBuilder::right_to_left`) is not implemented:
//! nothing here rejects it for a language reason (the algorithm is symmetric),
//! it simply has not been wired to the mirrored tree. A backward walk over the
//! mirrored program for a wholly end-constrained pattern (P10) *is* built here,
//! by [`super::reverse`], which flattens through this module's [`flatten`].

use super::nfa::{self, Look, Nfa, State, Unsupported};
use crate::ast::Node;

/// The most NFA states [`compile`] will flatten into a program.
///
/// This is the construction ceiling of the shared Thompson builder itself.
/// Keeping a second, lower Pike-only cap left otherwise supported regular
/// expressions without the bounded floor P8 promises. The runtime still has an
/// explicit bound: capture-erased memory is `O(MAX_PIKE_STATES)`, and tagged
/// memory is `O(MAX_PIKE_STATES × capture slots)`.
pub(crate) const MAX_PIKE_STATES: usize = nfa::MAX_NFA_STATES;

/// One flattened instruction, addressed by [`StateId`].
///
/// Every variant mirrors a [`State`] exactly; the only change is that a
/// `Split`'s targets live in [`PikeProgram::splits`] by offset and length
/// instead of in a per-state `Vec`, so the whole program is four flat arrays
/// rather than a tree of allocations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PikeInst {
    /// Consume any byte in `lo..=hi`, then continue at `next`.
    Byte {
        /// Lowest byte accepted.
        lo: u8,
        /// Highest byte accepted.
        hi: u8,
        /// Where to continue.
        next: u32,
    },
    /// Continue at each of `len` targets starting at `off` in
    /// [`PikeProgram::splits`], in priority order, without consuming a byte.
    Split {
        /// Offset into [`PikeProgram::splits`].
        off: u32,
        /// How many targets follow.
        len: u32,
        /// Exit used when an unbounded loop body returns here without
        /// consuming input.
        zero_progress_exit: Option<u32>,
    },
    /// Continue at `next` if `look` holds at this position.
    Look {
        /// The condition to test.
        look: Look,
        /// Where to continue when it holds.
        next: u32,
    },
    /// Record this position into capture slot `slot`, then continue at `next`
    /// without consuming a byte.
    ///
    /// Present only in a program built by [`compile_tagged`]; the
    /// capture-erased form [`compile`] builds has none, because
    /// [`super::nfa::build`] emits `Save` states only under its `captures`
    /// flag.
    Save {
        /// The capture slot to record into.
        slot: u32,
        /// Where to continue.
        next: u32,
    },
    /// The pattern has matched.
    Match,
}

/// A flattened Thompson program ready for static emission.
///
/// Capture-erased when [`Self::group_count`] is zero, tagged otherwise; the
/// instruction encoding is the same either way, since a capture-erased
/// program simply contains no [`PikeInst::Save`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PikeProgram {
    /// One instruction per NFA state, indexed by [`StateId`].
    pub(crate) insts: Vec<PikeInst>,
    /// Loop exits encoded on capture saves whose nullable re-entry must replay
    /// the final empty iteration's capture history.
    replay_exits: Vec<Option<u32>>,
    /// The flattened target lists every [`PikeInst::Split`] slices into.
    pub(crate) splits: Vec<u32>,
    /// Where a match attempt begins. The program is anchored: an unanchored
    /// search is the runtime driver's job (see `crate::emit::nfa`), not
    /// something baked into the automaton the way [`super::nfa::build`]'s
    /// `unanchored` flag does for the DFA tier. That is what lets the driver
    /// track each thread's own start position, which a self-restarting
    /// automaton has no slot for.
    pub(crate) start: u32,
    /// Whether the program contains a Unicode-aware word assertion.
    ///
    /// The Pike runtime evaluates these assertions from decoded neighboring
    /// characters. Other byte-automaton consumers still use this flag to
    /// decline or fall back when they cannot do so.
    pub(crate) quit_non_ascii: bool,
    /// The highest capture-group number the program writes slots for, or `0`
    /// when it is capture-erased.
    ///
    /// Slots `2 * number` / `2 * number + 1` hold that group's start/end,
    /// exactly as [`super::onepass::OnePassProgram::group_count`] describes --
    /// with the one difference that slots `0`/`1` *are* used here, for the
    /// whole match, because a Pike thread already has to carry its own start
    /// position and the runtime writes it into slot `0` rather than into a
    /// second parallel field.
    pub(crate) group_count: u32,
    /// Whether a look condition needs the concrete haystack position.
    pub(crate) positional_look: bool,
}

/// Compile `root` to a capture-erased Pike-VM program, or explain why not.
///
/// See [`compile_tagged`] for the capture-publishing form.
///
/// `root` must be the tree **as parsed**, before the atomicity pass -- the same
/// requirement [`super::compile`] has, and for the same reason: only a loop the
/// pattern's author wrote atomic may be treated as one.
///
/// Declines every construct [`super::nfa::build`] declines, plus a pattern
/// whose flattened program would exceed [`MAX_PIKE_STATES`]. A pattern whose
/// word-boundary conditions need full Unicode word membership still compiles
/// here and is evaluated by the Pike runtime from decoded neighboring
/// characters.
pub(crate) fn compile(
    root: &Node,
    terminator: u8,
    bytes: bool,
) -> Result<PikeProgram, Unsupported> {
    compile_within(root, terminator, bytes, false, false)
}

/// Compile `root` to a *tagged* Pike-VM program -- one that publishes capture
/// groups -- or explain why not (P8).
///
/// Identical to [`compile`] in every eligibility respect: the same
/// [`super::nfa::build`] declines apply and the same [`MAX_PIKE_STATES`]
/// ceiling bounds the result, so a pattern this refuses is refused for a
/// reason that has nothing to do with captures. What differs is that
/// [`super::nfa::build`] is asked for its `captures` mode, which surrounds
/// every [`Node::Capture`] with the `Save` pair the runtime reads.
///
/// This is what makes the Pike floor total across the public API rather than
/// only across its capture-erased half: `captures`, `replace` and `split` on
/// an *ambiguous* regular expression have no one-pass machine available
/// ([`super::onepass`] declines exactly ambiguity), so without this they had
/// no bounded capture-publishing backend at all.
pub(crate) fn compile_tagged(
    root: &Node,
    terminator: u8,
    bytes: bool,
) -> Result<PikeProgram, Unsupported> {
    compile_within(root, terminator, bytes, true, true)
}

/// Compile tagged captures with the selected dialect's empty-loop priority.
pub(crate) fn compile_tagged_in(
    root: &Node,
    terminator: u8,
    bytes: bool,
    dialect: crate::dialect::Dialect,
) -> Result<PikeProgram, Unsupported> {
    if dialect == crate::dialect::Dialect::Rust {
        compile_tagged(root, terminator, bytes)
    } else {
        compile_within(root, terminator, bytes, true, false)
    }
}

fn compile_within(
    root: &Node,
    terminator: u8,
    bytes: bool,
    captures: bool,
    preserve_consuming_captures: bool,
) -> Result<PikeProgram, Unsupported> {
    let group_count = if captures {
        let mut numbers = Vec::new();
        root.capture_numbers(&mut numbers);
        numbers.into_iter().max().unwrap_or(0)
    } else {
        0
    };
    let built = if preserve_consuming_captures {
        nfa::build_rust_tagged(root, terminator, bytes)?
    } else {
        nfa::build(root, terminator, false, false, bytes, captures)?
    };
    if built.states.len() > MAX_PIKE_STATES {
        return Err(Unsupported::TooLarge);
    }
    Ok(flatten(built, group_count))
}

/// Turn a built [`Nfa`] into the flattened instruction form every consumer of
/// this module's programs walks.
///
/// `pub(super)` rather than private: [`super::lazy`] builds its own forward
/// and reverse [`Nfa`]s (unanchored and mirrored respectively, exactly as
/// [`super::determinize`] does for the eager tier) and [`super::reverse`]
/// builds a mirrored one; all of them need the identical flattening this
/// module already has, rather than a second copy that could drift from it.
///
/// `group_count` describes the *caller's* build: it must be zero unless `nfa`
/// was built with [`super::nfa::build`]'s `captures` flag, since a program
/// claiming groups it has no `Save` states for would size a runtime slot
/// array nothing ever writes.
pub(super) fn flatten(nfa: Nfa, group_count: u32) -> PikeProgram {
    let positional_look = nfa.positional_look;
    let mut insts = Vec::with_capacity(nfa.states.len());
    let mut splits = Vec::new();
    for (index, state) in nfa.states.into_iter().enumerate() {
        insts.push(match state {
            State::Byte { lo, hi, next } => PikeInst::Byte { lo, hi, next },
            State::Split(targets) => {
                let off = u32::try_from(splits.len()).expect("bounded by MAX_PIKE_STATES");
                let len = u32::try_from(targets.len()).expect("bounded by MAX_PIKE_STATES");
                splits.extend(targets);
                PikeInst::Split {
                    off,
                    len,
                    zero_progress_exit: nfa.zero_progress_exits[index],
                }
            }
            State::Look { look, next } => PikeInst::Look { look, next },
            State::Save(slot, next) => PikeInst::Save { slot, next },
            State::Match => PikeInst::Match,
        });
    }
    PikeProgram {
        insts,
        replay_exits: nfa.zero_progress_replays,
        splits,
        start: nfa.start,
        quit_non_ascii: nfa.unicode_word,
        group_count,
        positional_look,
    }
}

impl PikeProgram {
    pub(crate) fn compact_reachable(&self) -> Option<Self> {
        let mut reachable = vec![false; self.insts.len()];
        let mut pending = vec![self.start];
        while let Some(state) = pending.pop() {
            let index = state as usize;
            if reachable[index] {
                continue;
            }
            reachable[index] = true;
            if let Some(exit) = self.replay_exits[index] {
                pending.push(exit);
            }
            match self.insts[index] {
                PikeInst::Byte { next, .. }
                | PikeInst::Look { next, .. }
                | PikeInst::Save { next, .. } => pending.push(next),
                PikeInst::Split {
                    off,
                    len,
                    zero_progress_exit,
                } => {
                    pending.extend_from_slice(&self.splits[off as usize..(off + len) as usize]);
                    pending.extend(zero_progress_exit);
                }
                PikeInst::Match => {}
            }
        }
        if reachable.iter().all(|&live| live) {
            return None;
        }
        let mut mapping = vec![u32::MAX; self.insts.len()];
        let mut count = 0u32;
        for (index, &live) in reachable.iter().enumerate() {
            if live {
                mapping[index] = count;
                count += 1;
            }
        }
        let mut compact = self.clone();
        compact.insts.clear();
        compact.splits.clear();
        compact.replay_exits.clear();
        compact.start = mapping[self.start as usize];
        for (index, &live) in reachable.iter().enumerate() {
            if !live {
                continue;
            }
            let remap = |state: u32| mapping[state as usize];
            let inst = match self.insts[index] {
                PikeInst::Byte { lo, hi, next } => PikeInst::Byte {
                    lo,
                    hi,
                    next: remap(next),
                },
                PikeInst::Look { look, next } => PikeInst::Look {
                    look,
                    next: remap(next),
                },
                PikeInst::Save { slot, next } => PikeInst::Save {
                    slot,
                    next: remap(next),
                },
                PikeInst::Split {
                    off,
                    len,
                    zero_progress_exit,
                } => {
                    let new_off =
                        u32::try_from(compact.splits.len()).expect("Pike split offset fits u32");
                    compact.splits.extend(
                        self.splits[off as usize..(off + len) as usize]
                            .iter()
                            .map(|&target| remap(target)),
                    );
                    PikeInst::Split {
                        off: new_off,
                        len,
                        zero_progress_exit: zero_progress_exit.map(remap),
                    }
                }
                PikeInst::Match => PikeInst::Match,
            };
            compact.insts.push(inst);
            compact
                .replay_exits
                .push(self.replay_exits[index].map(remap));
        }
        Some(compact)
    }

    /// Flatten this program into the parallel `(tags, arg_a, arg_b, arg_c)`
    /// arrays the runtime's `PikeTables` borrows, encoded with the exact tag
    /// and look-condition values `crate::nfa_search` assigns them.
    ///
    /// Kept as one method rather than duplicated at each of its two call sites
    /// (the emitter, which packs the result into byte-string literals, and this
    /// module's own oracle tests) so the encoding cannot drift between what is
    /// generated and what is tested.
    ///
    /// A `Look::StartLine`/`Look::EndLine`'s own terminator byte is not
    /// encoded per instruction: every such instruction in one program was built
    /// from the same [`compile`] call and so shares one terminator, which
    /// [`crate::emit::nfa`] supplies once to the runtime rather than per state.
    pub(crate) fn flat_arrays(&self) -> (Vec<u8>, Vec<u32>, Vec<u32>, Vec<u32>) {
        use crate::nfa_search::{
            LOOK_END, LOOK_END_LINE, LOOK_END_LINE_ANY, LOOK_END_LINE_CRLF, LOOK_END_Z,
            LOOK_END_Z_ANY, LOOK_NOT_DOTNET_WORD_BOUNDARY, LOOK_NOT_JAVA_WORD_BOUNDARY,
            LOOK_NOT_PYTHON_ASCII_WORD_BOUNDARY, LOOK_NOT_PYTHON_WORD_BOUNDARY,
            LOOK_NOT_UNICODE_WORD_BOUNDARY, LOOK_NOT_WORD_BOUNDARY, LOOK_START, LOOK_START_LINE,
            LOOK_START_LINE_ANY, LOOK_START_LINE_CRLF, LOOK_UNICODE_WORD_BOUNDARY,
            LOOK_UNICODE_WORD_END, LOOK_UNICODE_WORD_START, LOOK_WORD_BOUNDARY,
            LOOK_WORD_BOUNDARY_DOTNET, LOOK_WORD_BOUNDARY_JAVA, LOOK_WORD_BOUNDARY_PYTHON,
            LOOK_WORD_END, LOOK_WORD_START, PIKE_BYTE, PIKE_LOOK, PIKE_MATCH, PIKE_SAVE,
            PIKE_SPLIT,
        };
        let n = self.insts.len();
        let mut tags = Vec::with_capacity(n);
        let mut arg_a = Vec::with_capacity(n);
        let mut arg_b = Vec::with_capacity(n);
        let mut arg_c = Vec::with_capacity(n);
        for (index, inst) in self.insts.iter().enumerate() {
            let (tag, a, b, mut c) = match *inst {
                PikeInst::Byte { lo, hi, next } => (PIKE_BYTE, u32::from(lo), u32::from(hi), next),
                PikeInst::Split {
                    off,
                    len,
                    zero_progress_exit,
                } => (
                    PIKE_SPLIT,
                    off,
                    len,
                    zero_progress_exit.map_or(0, |exit| exit + 1),
                ),
                PikeInst::Look { look, next } => {
                    let (code, payload) = match look {
                        Look::Start => (LOOK_START, 0),
                        Look::End => (LOOK_END, 0),
                        Look::StartLine(_) => (LOOK_START_LINE, 0),
                        Look::EndLine(_) => (LOOK_END_LINE, 0),
                        Look::WordBoundary => (LOOK_WORD_BOUNDARY, 0),
                        Look::UnicodeWordBoundary => (LOOK_UNICODE_WORD_BOUNDARY, 0),
                        Look::PythonWordBoundary => (LOOK_WORD_BOUNDARY_PYTHON, 0),
                        Look::DotNetWordBoundary => (LOOK_WORD_BOUNDARY_DOTNET, 0),
                        Look::JavaWordBoundary => (LOOK_WORD_BOUNDARY_JAVA, 0),
                        Look::NotWordBoundary => (LOOK_NOT_WORD_BOUNDARY, 0),
                        Look::NotUnicodeWordBoundary => (LOOK_NOT_UNICODE_WORD_BOUNDARY, 0),
                        Look::NotPythonWordBoundary => (LOOK_NOT_PYTHON_WORD_BOUNDARY, 0),
                        Look::NotPythonAsciiWordBoundary => {
                            (LOOK_NOT_PYTHON_ASCII_WORD_BOUNDARY, 0)
                        }
                        Look::NotDotNetWordBoundary => (LOOK_NOT_DOTNET_WORD_BOUNDARY, 0),
                        Look::NotJavaWordBoundary => (LOOK_NOT_JAVA_WORD_BOUNDARY, 0),
                        Look::WordStart => (LOOK_WORD_START, 0),
                        Look::UnicodeWordStart => (LOOK_UNICODE_WORD_START, 0),
                        Look::WordEnd => (LOOK_WORD_END, 0),
                        Look::UnicodeWordEnd => (LOOK_UNICODE_WORD_END, 0),
                        Look::StartLineCrlf => (LOOK_START_LINE_CRLF, 0),
                        Look::EndLineCrlf => (LOOK_END_LINE_CRLF, 0),
                        Look::StartLineAny {
                            mask,
                            pair_crlf,
                            at_end,
                        } => (
                            LOOK_START_LINE_ANY,
                            u32::from(mask)
                                | (u32::from(pair_crlf) << 8)
                                | (u32::from(at_end) << 9),
                        ),
                        Look::EndLineAny { mask, pair_crlf } => (
                            LOOK_END_LINE_ANY,
                            u32::from(mask) | (u32::from(pair_crlf) << 8),
                        ),
                        Look::EndZ => (LOOK_END_Z, 0),
                        Look::EndZAny(mask) => (LOOK_END_Z_ANY, u32::from(mask)),
                    };
                    (PIKE_LOOK, u32::from(code) | (payload << 8), next, 0)
                }
                PikeInst::Save { slot, next } => (PIKE_SAVE, slot, next, 0),
                PikeInst::Match => (PIKE_MATCH, 0, 0, 0),
            };
            if let Some(exit) = self.replay_exits[index] {
                c = (1 << 31) | (exit + 1);
            }
            tags.push(tag);
            arg_a.push(a);
            arg_b.push(b);
            arg_c.push(c);
        }
        (tags, arg_a, arg_b, arg_c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regex_options::RegexOptions;

    fn compiled(pattern: &str) -> PikeProgram {
        let parsed = crate::parser::parse(pattern, RegexOptions::NONE)
            .unwrap_or_else(|e| panic!("`{pattern}` did not parse: {e:?}"))
            .root;
        compile(&parsed, b'\n', false).expect("test pattern is regular and small")
    }

    #[test]
    fn literal_compiles_to_a_chain_of_byte_instructions() {
        let program = compiled("abc");
        let byte_count = program
            .insts
            .iter()
            .filter(|inst| matches!(inst, PikeInst::Byte { .. }))
            .count();
        assert_eq!(byte_count, 3);
    }

    #[test]
    fn alternation_compiles_to_a_split_over_every_branch() {
        let program = compiled("a|b|c");
        let has_wide_split = program
            .insts
            .iter()
            .any(|inst| matches!(inst, PikeInst::Split { len, .. } if *len == 3));
        assert!(has_wide_split, "{program:?}");
    }

    #[test]
    fn backreferences_decline_exactly_as_the_dfa_tier_does() {
        let parsed = crate::parser::parse(r"(a)\1", RegexOptions::NONE)
            .expect("test pattern parses")
            .root;
        assert_eq!(
            compile(&parsed, b'\n', false),
            Err(Unsupported::Backreference)
        );
    }

    #[test]
    fn ascii_word_boundaries_do_not_ask_the_caller_to_decline() {
        let program = compiled(r"(?-u)\bfoo\b");
        assert!(!program.quit_non_ascii);
    }

    /// Run the flattened program the same way the generated matcher will:
    /// through `crate::nfa_search`, the same file the runtime crate exports as
    /// `pike_find_span`.
    fn find_at(program: &PikeProgram, haystack: &[u8], at: usize) -> Option<(usize, usize)> {
        let (tags, arg_a, arg_b, arg_c) = program.flat_arrays();
        let tables = crate::nfa_search::PikeTables {
            tags: &tags,
            arg_a: &arg_a,
            arg_b: &arg_b,
            arg_c: &arg_c,
            splits: &program.splits,
            start: program.start,
            terminator: b'\n',
            // Every pattern here is compiled in `str` mode, so the search
            // seeds only at character boundaries -- exactly as the matcher
            // generated for one will.
            utf8: true,
        };
        crate::nfa_search::find_span(&tables, haystack, at)
    }

    /// Every non-overlapping match, under the usual empty-match advance.
    ///
    /// Mirrors `super::tests::CompiledDfa::find_all` exactly (down to the
    /// character-boundary advance rule), so a difference between the two
    /// tiers on the same corpus is a defect in one of them, not a difference
    /// in how the test drives them.
    fn find_all(program: &PikeProgram, haystack: &[u8]) -> Vec<(usize, usize)> {
        fn next_boundary(haystack: &[u8], i: usize) -> usize {
            let mut j = i + 1;
            while j < haystack.len() && haystack[j] & 0xC0 == 0x80 {
                j += 1;
            }
            j
        }
        let mut out = Vec::new();
        let mut at = 0;
        let mut last_match: Option<usize> = None;
        while at <= haystack.len() {
            let Some((s, e)) = find_at(program, haystack, at) else {
                break;
            };
            if e == s {
                at = next_boundary(haystack, e);
                if last_match == Some(e) {
                    continue;
                }
            } else {
                at = e;
            }
            last_match = Some(e);
            out.push((s, e));
            assert!(out.len() <= 10_000, "runaway iteration");
        }
        out
    }

    /// Assert that the flattened, capture-erased program agrees with the
    /// `regex` crate on every haystack.
    #[track_caller]
    fn agrees(pattern: &str, haystacks: &[&str]) {
        let program = compiled(pattern);
        let oracle = regex::Regex::new(pattern)
            .unwrap_or_else(|e| panic!("`{pattern}` was refused by the oracle: {e}"));
        for h in haystacks {
            let want: Vec<(usize, usize)> =
                oracle.find_iter(h).map(|m| (m.start(), m.end())).collect();
            let got = find_all(&program, h.as_bytes());
            assert_eq!(
                got, want,
                "`{pattern}` on {h:?}: pike found {got:?}, oracle found {want:?}"
            );
        }
    }

    /// A spread of haystacks that exercise the edges every pattern has:
    /// nothing, one character, a match at each end, and repeated matches.
    const GENERAL: &[&str] = &[
        "",
        "a",
        "b",
        "ab",
        "ba",
        "aab",
        "abab",
        "xxabxx",
        "abc abc abc",
        "aaaaaaaaab",
        "the quick brown fox",
        "2024-01-31 and 1999-12-25",
    ];

    #[test]
    fn literals_agree_with_the_oracle() {
        agrees("a", GENERAL);
        agrees("abc", GENERAL);
        agrees("the", GENERAL);
    }

    #[test]
    fn classes_and_alternation_agree_with_the_oracle() {
        agrees("[a-c]", GENERAL);
        agrees("[^a-c]", GENERAL);
        agrees(r"(?-u:\d)", GENERAL);
        agrees("a|b|c", GENERAL);
        agrees("cat|dog|bird", GENERAL);
    }

    #[test]
    fn greedy_and_lazy_quantifiers_agree_with_the_oracle() {
        agrees("a+", GENERAL);
        agrees("a*", GENERAL);
        agrees("a*?", GENERAL);
        agrees("a+?", GENERAL);
        agrees("a{2,4}", GENERAL);
        agrees(r"(?-u:\w+)", GENERAL);
        agrees("a.*b", GENERAL);
        agrees("a.*?b", GENERAL);
    }

    #[test]
    fn anchors_agree_with_the_oracle() {
        agrees("^abc", GENERAL);
        agrees(r"abc\z", GENERAL);
        agrees("(?m)^abc$", GENERAL);
        agrees(r"\Aabc\z", GENERAL);
    }

    #[test]
    fn ascii_word_boundaries_agree_with_the_oracle() {
        let haystacks = &["", "word", " word ", "sword", "words", "two words"];
        agrees(r"(?-u)\bword", haystacks);
        agrees(r"(?-u)word\b", haystacks);
        agrees(r"(?-u)\bword\b", haystacks);
    }

    #[test]
    fn unicode_word_boundaries_agree_with_the_oracle() {
        let haystacks = &["", "é", " é ", "éclair", "xé", "éx", "e\u{301}", "\u{200c}"];
        agrees(r"\bé", haystacks);
        agrees(r"é\b", haystacks);
        agrees(r"\Bé", haystacks);
    }

    #[test]
    fn empty_matching_patterns_advance_by_one_character() {
        agrees("a*", &["", "aaa", "baaa", "aaab"]);
        agrees(r"(?-u:\d*)", &["", "123", "a123b", "a1b2c3"]);
    }

    // The tagged form: the same program with `Save` instructions, run through
    // `crate::nfa_search::find_span_captures`, compared against the oracle on
    // every group rather than only on the whole match.

    fn compiled_tagged(pattern: &str) -> PikeProgram {
        let parsed = crate::parser::parse(pattern, RegexOptions::NONE)
            .unwrap_or_else(|e| panic!("`{pattern}` did not parse: {e:?}"))
            .root;
        compile_tagged(&parsed, b'\n', false).expect("test pattern is regular and small")
    }

    /// Every group's span for the leftmost-first match at or after `at`, in
    /// the `Option<(start, end)>` shape a generated matcher's `Caps` uses.
    fn captures_at(
        program: &PikeProgram,
        haystack: &[u8],
        at: usize,
    ) -> Option<Vec<Option<(usize, usize)>>> {
        let (tags, arg_a, arg_b, arg_c) = program.flat_arrays();
        let tables = crate::nfa_search::PikeTables {
            tags: &tags,
            arg_a: &arg_a,
            arg_b: &arg_b,
            arg_c: &arg_c,
            splits: &program.splits,
            start: program.start,
            terminator: b'\n',
            utf8: true,
        };
        let width = 2 * (program.group_count as usize + 1);
        let mut slots = vec![None; width];
        let (start, end) =
            crate::nfa_search::find_span_captures(&tables, haystack, at, &mut slots)?;
        let mut out = vec![Some((start, end))];
        for group in 1..=program.group_count as usize {
            out.push(match (slots[2 * group], slots[2 * group + 1]) {
                (Some(s), Some(e)) => Some((s, e)),
                _ => None,
            });
        }
        Some(out)
    }

    /// Assert that the tagged program agrees with the `regex` crate on every
    /// group of the first match, on every haystack.
    #[track_caller]
    fn groups_agree(pattern: &str, haystacks: &[&str]) {
        let program = compiled_tagged(pattern);
        let oracle = regex::Regex::new(pattern)
            .unwrap_or_else(|e| panic!("`{pattern}` was refused by the oracle: {e}"));
        for h in haystacks {
            let want: Option<Vec<Option<(usize, usize)>>> = oracle.captures(h).map(|caps| {
                (0..caps.len())
                    .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                    .collect()
            });
            let got = captures_at(&program, h.as_bytes(), 0);
            assert_eq!(
                got, want,
                "`{pattern}` on {h:?}: tagged pike found {got:?}, oracle found {want:?}"
            );
        }
    }

    #[test]
    fn a_capture_free_pattern_compiles_to_a_program_with_no_save_instructions() {
        let program = compiled_tagged("abc");
        assert_eq!(program.group_count, 0);
        assert!(
            !program
                .insts
                .iter()
                .any(|inst| matches!(inst, PikeInst::Save { .. }))
        );
    }

    #[test]
    fn each_group_compiles_to_a_save_pair() {
        let program = compiled_tagged("(a)(b)");
        assert_eq!(program.group_count, 2);
        let saves = program
            .insts
            .iter()
            .filter(|inst| matches!(inst, PikeInst::Save { .. }))
            .count();
        assert_eq!(saves, 4);
    }

    #[test]
    fn adjacent_groups_agree_with_the_oracle() {
        groups_agree("(a+)(b+)c", GENERAL);
        groups_agree("((a+)(b+))c", GENERAL);
        groups_agree(
            r"(?-u:([0-9]{3})-([0-9]{4}))",
            &["", "123-4567", "x123-4567y"],
        );
    }

    /// The case one-pass declines by construction, which is exactly why the
    /// tagged walk has to exist: two alternatives accept the same byte, so
    /// which one produced the match is a priority question rather than a
    /// deterministic one.
    #[test]
    fn ambiguous_alternation_groups_agree_with_the_oracle() {
        groups_agree("(a|ab)(c|bc)", &["", "ac", "abc", "xabcy", "abcabc"]);
        groups_agree("(a*)(a*)", &["", "a", "aaa", "baaa"]);
        groups_agree("(?:(a)|(b))+", &["", "a", "b", "ab", "ba", "abab"]);
    }

    #[test]
    fn optional_and_repeated_groups_report_the_participating_spans() {
        groups_agree("(a)?b", &["", "b", "ab", "xb", "xab"]);
        groups_agree("(a)*b", &["", "b", "ab", "aab", "aaab"]);
        groups_agree("(?:x(a)|y(b))z", &["", "xaz", "ybz", "qxazq"]);
    }

    #[test]
    fn an_empty_final_iteration_updates_its_capture() {
        let parsed = crate::parser::parse("(a|b|)+", RegexOptions::NONE)
            .expect("nullable capture fixture parses")
            .root;
        let program = compile_tagged_in(
            &parsed,
            b'\n',
            false,
            crate::dialect::Dialect::Pcre,
        )
        .expect("PCRE nullable capture fixture compiles");
        for text in ["", "a", "ab", "abba"] {
            let end = text.len();
            assert_eq!(
                captures_at(&program, text.as_bytes(), 0),
                Some(vec![Some((0, end)), Some((end, end))]),
                "{text:?}"
            );
        }
    }

    #[test]
    fn rust_nullable_loops_retain_the_last_consuming_capture() {
        for pattern in ["(a|b|)+", "(a|b|)*", "(a?)+", "(a?)*"] {
            groups_agree(pattern, &["", "a", "ab", "abba", "x", "xa", "éab"]);
        }
    }

    #[test]
    fn greedy_and_lazy_groups_disagree_exactly_as_the_oracle_does() {
        groups_agree("(a+)(a*)", &["aaa", "a", ""]);
        groups_agree("(a+?)(a*)", &["aaa", "a", ""]);
        groups_agree("(.*)(b)", &["abab", "b", "bb"]);
        groups_agree("(.*?)(b)", &["abab", "b", "bb"]);
    }

    #[test]
    fn anchored_and_bounded_tagged_patterns_agree_with_the_oracle() {
        groups_agree(r"\A(a)(b)\z", &["", "ab", "aab", "abc"]);
        groups_agree(r"(?-u)\b(\w+)\b", &["", "one two", " word "]);
    }

    #[test]
    fn a_tagged_program_declines_a_backreference_exactly_as_the_erased_one_does() {
        let parsed = crate::parser::parse(r"(a)\1", RegexOptions::NONE)
            .expect("test pattern parses")
            .root;
        assert_eq!(
            compile_tagged(&parsed, b'\n', false),
            Err(Unsupported::Backreference)
        );
    }

    #[test]
    fn reachable_compaction_preserves_loop_and_capture_replay_exits() {
        let original = PikeProgram {
            insts: vec![
                PikeInst::Match,
                PikeInst::Save { slot: 2, next: 2 },
                PikeInst::Split {
                    off: 0,
                    len: 1,
                    zero_progress_exit: Some(4),
                },
                PikeInst::Byte {
                    lo: b'a',
                    hi: b'a',
                    next: 5,
                },
                PikeInst::Match,
                PikeInst::Match,
            ],
            replay_exits: vec![None, Some(5), None, None, None, None],
            splits: vec![3],
            start: 1,
            quit_non_ascii: false,
            group_count: 1,
            positional_look: false,
        };
        let unchanged = original.clone();
        let compact = original.compact_reachable().unwrap();
        assert_eq!(original, unchanged);
        assert_eq!(compact.insts.len(), 5);
        assert_eq!(compact.start, 0);
        assert_eq!(compact.replay_exits, [Some(4), None, None, None, None]);
        assert_eq!(compact.splits, [2]);
        assert_eq!(compact.insts[0], PikeInst::Save { slot: 2, next: 1 });
        assert_eq!(
            compact.insts[1],
            PikeInst::Split {
                off: 0,
                len: 1,
                zero_progress_exit: Some(3)
            }
        );
        assert!(compact.compact_reachable().is_none());
    }
}
