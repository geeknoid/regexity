// The feature-level benchmark suite: one case per construct, one variable per case.
//
// Included (via `include!`) by the instruction-count harness (`benches/icount.rs`)
// and the count-verification test (`tests/feature_counts.rs`). It is not a
// benchmark target itself.
//
// This suite exists to *drive* optimisation work, which makes it a different
// thing from the customer-facing comparison in `benches/customer.rs`. A case here
// isolates a single scanner, prefilter or construct so that an instruction-count
// delta can be attributed to the change that caused it. Cases therefore come in
// families that vary exactly one thing: the same pattern matching and not
// matching, the same scanner on a long and a short haystack, the same construct
// on either side of a codegen threshold.
//
// Adding a case is cheap; making a case measure two things at once destroys the
// suite's only real property. Prefer two cases.

include!("corpus.rs");

// An isolated build (`--cfg icount_isolate`) keeps one case and drops the rest,
// so most of what the full suite needs goes unused. Silencing that is confined to
// the isolated configuration: an unused import in a normal build is still a
// warning, and still means someone deleted the last case that used it.
#[cfg_attr(
    icount_isolate,
    allow(unused_imports, reason = "an isolated build keeps one case and drops the rest")
)]
use regexity::{Push, Pushable, Regex, RegexSet, regex, regex_set};

struct Chunked<'a> {
    bytes: &'a [u8],
    at: usize,
    chunk: usize,
}

impl std::io::Read for Chunked<'_> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        let n = out
            .len()
            .min(self.chunk)
            .min(self.bytes.len().saturating_sub(self.at));
        out[..n].copy_from_slice(&self.bytes[self.at..self.at + n]);
        self.at += n;
        Ok(n)
    }
}

/// One feature benchmark case.
pub struct Feature {
    /// Stable id, `axis/detail`. Performance items cite these, so renaming one
    /// invalidates a written acceptance criterion and a baseline line.
    pub name: &'static str,
    /// The axis this case belongs to, used to group reports.
    pub axis: &'static str,
    /// The source pattern, for reports.
    pub pattern: &'static str,
    /// Which haystack it runs against.
    pub corpus: Corpus,
    /// The result the workload is expected to produce.
    pub expected: usize,
    /// Whether the `regex` crate accepts this pattern with the same semantics,
    /// and so can act as an independent check on `expected`.
    pub portable: Portable,
    /// The measured workload.
    ///
    /// Takes the [`Corpus`] rather than its text so that a byte-mode case can
    /// use one that is not valid UTF-8 -- see [`Corpus::Binary`].
    pub run: fn(Corpus) -> usize,
    /// How many times the instruction-count harness repeats the workload.
    ///
    /// This is a property of *measurement*, not of the case: `run` is one call
    /// either way, and `expected` is still one call's answer, so nothing outside
    /// `icount.rs` needs to know about it.
    ///
    /// It exists because the harness reports `total - empty`, and a case whose
    /// own cost is comparable to the run-to-run variation of the calibration run
    /// cannot be measured that way. Three cases used to record a flat `0` and
    /// `prefilter/substring-short` recorded 612, which moved by 14 instructions
    /// (−2.3%, past the gate's 1% tolerance) purely from the length of the
    /// checkout path. Repeating a per-call case until it costs a few hundred
    /// thousand instructions makes the residue negligible without changing what
    /// is being measured — per-call overhead, times a constant.
    ///
    /// Throughput cases leave this at 1: they already scan 64 KB per call.
    pub reps: u32,
}

/// Whether a case's expected value can be cross-checked against the `regex` crate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Portable {
    /// `regex` accepts the pattern and counts matches identically, once the
    /// given inline-flag prefix (`"(?i)"`, `"(?m)"`, or `""`) is applied to make
    /// the crate see the same options the `regex!` invocation set.
    Count(&'static str),
    /// `regex` cannot express the pattern (backreferences, lookaround,
    /// possessive quantifiers, conditionals), or the workload is not a match
    /// count. `expected` is guarded only by this crate's own test suite.
    No,
}

/// Expand one workload keyword into the closure that measures it.
///
/// Every workload returns a `usize` that depends on the whole scan, so a case
/// cannot be optimised away and a wrong answer shows up as a count mismatch
/// rather than as a silent speedup.
#[cfg_attr(
    icount_isolate,
    allow(unused_macros, reason = "an isolated set case uses none of the table machinery")
)]
macro_rules! workload {
    ($ty:ident, count) => {
        |c: Corpus| $ty.count(c.text())
    };
    ($ty:ident, is_match) => {
        |c: Corpus| usize::from($ty.is_match(c.text()))
    };
    ($ty:ident, find_iter) => {
        |c: Corpus| $ty.find_iter(c.text()).map(|m| m.end() - m.start()).sum()
    };
    ($ty:ident, captures) => {
        |c: Corpus| {
            $ty.captures_iter(c.text())
                .map(|c| c.iter().flatten().count())
                .sum()
        }
    };
    // Named access, which is the idiomatic capture surface and the one that has
    // to resolve a name to a group index. The pattern carries four names and the
    // workload reads the first and the last, so a linear scan of the name table
    // pays its best and its worst case once per match.
    ($ty:ident, captures_by_name) => {
        |c: Corpus| {
            $ty.captures_iter(c.text())
                .map(|c| {
                    c.name_text("id").map_or(0, str::len) + c.name_text("status").map_or(0, str::len)
                })
                .sum()
        }
    };
    ($ty:ident, captures_read) => {
        |c: Corpus| {
            let h = c.text();
            let mut locs = $ty.capture_locations();
            let mut at = 0;
            let mut total = 0;
            while let Some(m) = $ty.captures_read_at(&mut locs, h, at) {
                total += locs.len();
                at = if m.end() == m.start() {
                    m.end() + 1
                } else {
                    m.end()
                };
                if at > h.len() {
                    break;
                }
            }
            total
        }
    };
    ($ty:ident, replace) => {
        |c: Corpus| $ty.replace_all(c.text(), "<>").len()
    };
    // The same shape with a template that actually references groups. The two
    // together are what separates the cost of *expanding* a template from the
    // cost of walking one: a `$`-free template has nothing to parse, so a change
    // to the parse must move this case and not the one above.
    ($ty:ident, replace_template) => {
        |c: Corpus| $ty.replace_all(c.text(), "<$2$1>").len()
    };
    ($ty:ident, split) => {
        |c: Corpus| $ty.split(c.text()).count()
    };
    // Per-record validation: many short calls rather than one long scan, which is
    // where per-call setup dominates and a length gate is worth having.
    ($ty:ident, validate) => {
        |c: Corpus| c.text().lines().filter(|l| $ty.is_match(l)).count()
    };
    // The streaming driver, fed in fixed-size blocks. Chunking is not observable,
    // so this must return exactly what a whole-haystack `count` returns -- which
    // is what makes the `regex`-crate cross-check meaningful here rather than
    // merely available. The block size is deliberately smaller than the corpus so
    // the per-block copy, the retained-byte rescan and the window trim all run
    // many times.
    ($ty:ident, push_blocks) => {
        |c: Corpus| {
            let h = c.text();
            let mut p = $ty::pusher();
            let mut n = 0;
            let mut at = 0;
            while at < h.len() {
                let mut end = (at + PUSH_BLOCK).min(h.len());
                while !h.is_char_boundary(end) {
                    end -= 1;
                }
                p.push(&h[at..end], |_| n += 1);
                at = end;
            }
            p.finish(|_| n += 1);
            n
        }
    };
    // `push_replace` at a chosen block size, which is exactly what `io::blocks`
    // calls per block. Varying only the block size isolates the per-block
    // overhead -- the quantity `DEFAULT_BLOCK_SIZE` is justified by -- from the
    // per-byte work, which is identical across the family.
    ($ty:ident, push_replace, $block:expr) => {
        |c: Corpus| {
            let h = c.text();
            let mut p = $ty::pusher();
            // A `String` sink rather than a discarding one: the output is the
            // same size and shape for all three block sizes, so it contributes
            // an identical constant to each and cancels out of the comparison.
            let mut out = String::with_capacity(h.len());
            let mut rep = "<>";
            let mut at = 0;
            while at < h.len() {
                let mut end = (at + $block).min(h.len());
                while !h.is_char_boundary(end) {
                    end -= 1;
                }
                p.push_replace(&h[at..end], &mut rep, &mut out);
                at = end;
            }
            p.finish_replace(&mut rep, &mut out);
            out.len()
        }
    };
    ($ty:ident, push_replace_4k) => {
        workload!($ty, push_replace, 4 * 1024)
    };
    ($ty:ident, push_replace_64k) => {
        workload!($ty, push_replace, 64 * 1024)
    };
    ($ty:ident, push_replace_256k) => {
        workload!($ty, push_replace, 256 * 1024)
    };
    ($ty:ident, push_split, $block:expr) => {
        |c: Corpus| {
            let h = c.text();
            let mut p = $ty::pusher();
            let mut out = String::with_capacity(h.len());
            let mut at = 0;
            while at < h.len() {
                let mut end = (at + $block).min(h.len());
                while !h.is_char_boundary(end) {
                    end -= 1;
                }
                p.push_split(&h[at..end], &mut out);
                at = end;
            }
            p.finish_split(&mut out);
            out.len()
        }
    };
    ($ty:ident, push_split_4k) => {
        workload!($ty, push_split, 4 * 1024)
    };
    ($ty:ident, push_split_64k) => {
        workload!($ty, push_split, 64 * 1024)
    };
    // The whole `io` layer: a reader, the block loop with its UTF-8 carry, the
    // deferred-error sink and the writer, none of which had any measurement.
    ($ty:ident, io_replace) => {
        |c: Corpus| {
            let h = c.text();
            let mut p = $ty::pusher();
            let mut out: Vec<u8> = Vec::new();
            regexity::io::replace_all(
                &mut p,
                std::io::Cursor::new(h.as_bytes()),
                &mut out,
                "<>",
            )
            .expect("in-memory io cannot fail");
            out.len()
        }
    };
    ($ty:ident, io_split, $block:expr) => {
        |c: Corpus| {
            let h = c.text();
            let mut p = $ty::pusher();
            let src = Chunked {
                bytes: h.as_bytes(),
                at: 0,
                chunk: $block,
            };
            let mut out = Vec::with_capacity(h.len());
            regexity::io::split(&mut p, src, &mut out).expect("in-memory io cannot fail");
            out.len()
        }
    };
    ($ty:ident, io_split_4k) => {
        workload!($ty, io_split, 4 * 1024)
    };
    ($ty:ident, io_split_64k) => {
        workload!($ty, io_split, 64 * 1024)
    };
    // A byte-mode matcher takes `&[u8]`. Most corpora are text, so a byte-mode
    // pattern spelling out a UTF-8 sequence finds exactly the characters that
    // sequence encodes; `Corpus::Binary` is the one that is not text at all.
    ($ty:ident, byte_count) => {
        |c: Corpus| $ty.count(c.bytes())
    };
}

/// Block size for the streaming cases: small enough against a 64 KB corpus that
/// the window is trimmed and refilled many times per run.
pub const PUSH_BLOCK: usize = 4096;

/// Declare one matcher with an optional trailing flag list.
#[cfg_attr(
    icount_isolate,
    allow(unused_macros, reason = "an isolated set case uses none of the table machinery")
)]
macro_rules! decl {
    ($ty:ident, $pat:literal,) => { regex!($ty, $pat); };
    ($ty:ident, $pat:literal, $($rest:tt)+) => { regex!($ty, $pat, $($rest)+); };
}

/// The repeat count for a table row: `1` unless the row ends with `repeat N`.
#[cfg_attr(
    icount_isolate,
    allow(unused_macros, reason = "an isolated set case uses none of the table machinery")
)]
macro_rules! reps {
    () => {
        1
    };
    ($n:literal) => {
        $n
    };
}

/// Whether a case survives isolation.
///
/// `--cfg icount_isolate --cfg icount_case="axis/detail"` compiles the suite down
/// to that one case, so that callgrind measures a binary containing no other
/// generated matcher. Without it, all 91 cases share one binary and one set of
/// LLVM inlining and layout decisions, and changing the emitted code for a single
/// pattern moves unrelated cases by several percent -- which is indistinguishable,
/// in the report, from a real regression.
///
/// A build without `icount_isolate` keeps everything, so the shared-binary suite
/// is unaffected and the two builds differ only in what is *absent*. The
/// predicate is spelled out at every site because `cfg` takes no macro call.
///
/// Generate every matcher type and the `FEATURES` registry from one table.
macro_rules! feature_suite {
    ($($axis:literal, $ty:ident, $name:literal, $pat:literal, [$($flag:tt)*],
       $corpus:ident, $work:ident, $portable:expr, $expected:literal
       $(, repeat $reps:literal)?;)*) => {
        // The declaration and the registry entry carry the same gate, so an
        // isolated build drops the matcher itself and not merely the row that
        // names it -- dropping only the row would leave the other 90 matchers in
        // the binary, still perturbing each other, and the measurement would look
        // isolated while measuring nothing of the sort.
        $( #[cfg(any(not(icount_isolate), icount_case = $name))]
           decl!($ty, $pat, $($flag)*); )*

        pub static FEATURES: &[Feature] = &[
            $( #[cfg(any(not(icount_isolate), icount_case = $name))] Feature {
                name: $name,
                axis: $axis,
                pattern: $pat,
                corpus: Corpus::$corpus,
                expected: $expected,
                portable: $portable,
                run: workload!($ty, $work),
                reps: reps!($($reps)?),
            } ),*
        ];
    };
}

#[cfg_attr(
    icount_isolate,
    allow(unused_imports, reason = "an isolated build keeps one case and drops the rest")
)]
use Portable::{Count, No};

feature_suite! {
    // ----- prefilters -------------------------------------------------------
    // One prefilter strategy per case, each hitting and missing, so that a
    // change to the selection heuristic shows up as a move between families
    // rather than as an unexplained shift in one number.
    "prefilter", PfSubstringHit,   "prefilter/substring-hit",      "Sherlock",                    [], Prose,  count, Count(""), 16;
    "prefilter", PfSubstringMiss,  "prefilter/substring-miss",     "Sherlock",                    [], Barren, count, Count(""), 0;
    // The trailing class is load-bearing: a bare ci literal is a *pure* literal
    // and compiles to `CiLiteralSet`, so `(?i)sherlock` measured Aho-Corasick
    // under a name promising `CiSubstring`. Following the literal with a class
    // makes it a prefilter for a larger pattern, which is what routes to
    // `CiSubstring`. Verified by dumping the generated source for both.
    "prefilter", PfCiSubstringHit, "prefilter/ci-substring-hit",   r"holmes[ ,.]",  [case_insensitive], Prose,  count, Count("(?i)"), 59;
    "prefilter", PfCiSubstringMiss,"prefilter/ci-substring-miss",  r"holmes[ ,.]",  [case_insensitive], Barren, count, Count("(?i)"), 0;
    // Non-prose probe selection. `ci_freq` is an English-prose table that buckets
    // every non-alphanumeric byte at 20, i.e. rarer than `k`, `v` or `b`, so on
    // structured text `CiSubstring` prefers ubiquitous punctuation for both of its
    // two probes. In a UUID the four `-` sit at 8, 13, 18 and 23, so probing `-` and
    // `-` five apart fires three times per line where only one is a real match. The
    // log case is the control: its needle has no byte that discriminates, so no
    // static table can help it.
    "prefilter", PfCiSubstringUuid,"prefilter/ci-substring-uuid",  r"-e29b-41d5[-]", [case_insensitive], Uuids, count, Count("(?i)"), 0;
    "prefilter", PfCiSubstringLogs,"prefilter/ci-substring-logs",  r"status=201[ ]", [case_insensitive], Logs,  count, Count("(?i)"), 0;
    "prefilter", PfTeddyHit,       "prefilter/teddy-hit",          "Sherlock|Watson|Baker",       [], Prose,  count, Count(""), 32;
    "prefilter", PfTeddyMiss,      "prefilter/teddy-miss",         "Sherlock|Watson|Baker",       [], Barren, count, Count(""), 0;
    // `teddy-*` above is aho-corasick's *case-sensitive* Teddy. `CiTeddy` in
    // `helpers::simd::ci_teddy` is a different searcher and had no case at all, so
    // changes to it moved no number in this suite. It is selected only for a pure
    // case-insensitive alternation of 5..=8 literals of at least `FP` = 3 bytes;
    // five three-byte words are the smallest shape that qualifies, and they are the
    // ci counterpart of `literal-set-*` below. Verified by expanding the generated
    // source and finding `CiTeddy::new`.
    "prefilter", PfCiTeddyHit,     "prefilter/ci-teddy-hit",       r"the|and|for|but|not", [case_insensitive], Prose,  count, Count("(?i)"), 1589;
    "prefilter", PfCiTeddyMiss,    "prefilter/ci-teddy-miss",      r"the|and|for|but|not", [case_insensitive], Barren, count, Count("(?i)"), 0;
    "prefilter", PfLiteralSetHit,  "prefilter/literal-set-hit",    "the|and|for|but",             [], Prose,  count, Count(""), 1297;
    "prefilter", PfLiteralSetMiss, "prefilter/literal-set-miss",   "the|and|for|but",             [], Barren, count, Count(""), 0;
    "prefilter", PfNoneHit,        "prefilter/none-hit",           r"[a-z]{4}",                   [], Prose,  count, Count(""), 7254;
    "prefilter", PfNoneMiss,       "prefilter/none-miss",          r"[0-9]{4}",                   [], Barren, count, Count(""), 0;
    "prefilter", PfInnerLiteral,   "prefilter/inner-literal",      r"[A-Za-z]+ Holmes",           [], Prose,  count, Count(""), 43;
    "prefilter", PfShort,          "prefilter/substring-short",    "Sherlock",                    [], ProseShort, count, Count(""), 1, repeat 512;

    // ----- class scanning ---------------------------------------------------
    // `scan_to` is selected by stop-byte count, `RangeScanner` by range count and
    // density; these cases sit on both sides of each cut-off.
    "class", ScanStop1,   "class/stop-1",            "[^a]+",              [], Prose,   count, Count(""), 3938;
    "class", ScanStop2,   "class/stop-2",            "[^ab]+",             [], Prose,   count, Count(""), 4467;
    "class", ScanStop3,   "class/stop-3",            "[^abc]+",            [], Prose,   count, Count(""), 5342;
    "class", ScanStop4,   "class/stop-4",            "[^abcd]+",           [], Prose,   count, Count(""), 7152;
    "class", RangeAscii,  "class/range-ascii",       "[a-z]+",             [], Prose,   count, Count(""), 11776;
    "class", RangeHigh,   "class/range-high",        r"[\u0080-\u4e00]+",[], Unicode, count, Count(""), 7563;
    "class", ClassDense,  "class/dense",             r"[\x00-\x7e]+",      [], Prose,   count, Count(""), 3;
    "class", ClassSparse, "class/sparse",            "[qxz]+",             [], Prose,   count, Count(""), 135;
    "class", ClassManyRanges, "class/many-ranges",   "[a-ce-gi-km-oq-su-wy-z]+", [], Prose, count, Count(""), 15014;
    "class", ClassScattered, "class/scattered",     "[#%&J-KQXZj-kqxz]+", [], Prose, count, Count(""), 633;
    "class", ClassScattered15, "class/scattered-15", "[#%&*+/;=?@JQXZjqxz]+", [], Prose, count, Count(""), 346;
    "class", ClassScattered25, "class/scattered-25", r"[!#%)+/;=?BDFHJLNPRTVXZ\\^`]+", [], Prose, count, Count(""), 808;
    "class", ClassScattered32, "class/scattered-32", r"[!#%')+.02468:<>@BDFHJLNPRTVXZ_{}]+", [], Prose, count, Count(""), 1666;
    "class", ClassShort,  "class/range-ascii-short", "[a-z]+",             [], ProseShort, count, Count(""), 10, repeat 256;

    // The mixed shape: an ASCII majority with one non-ASCII member, which
    // disqualifies the whole class from the ASCII bitmap. Over `Prose` the
    // non-ASCII member never matches, so every instruction the class spends
    // above U+007F is spent on characters that could not be there.
    "class", ClassMixed,  "class/mixed-ascii-nonascii", r"[a-zA-Z0-9_\u00e9]+", [], Prose, count, No, 12231;
    "class", ClassMixedWide, "class/mixed-scattered-33", r"[!#%')+.02468:<>@BDFHJLNPRTVXZ_{}\u00e9]+", [], Prose, count, No, 1668;
    // Non-ASCII classes, scaled by range count. A class that fits in a byte
    // bitmap is tested by table lookup and does not care how many ranges it has;
    // one that does not fit compiles to `items_test`, a linear `||` chain, whose
    // cost grows with the number of ranges. `class/scattered-*` scales the range
    // count on the representation where it does not matter, so the path with the
    // growth had no coverage at all -- and P2 proposes changing exactly that
    // lowering.
    //
    // All three match the *same* eight characters, so the count is identical and
    // the only variable is chain length. The padding ranges are non-adjacent, so
    // the class normaliser cannot coalesce them back into one, and all sit below
    // U+00E9 so they are tested before every character that does match.
    "class", ClassNonAscii8,  "class/nonascii-8", r"[\u00e9\u00f1\u03b1\u03b2\u0440\u0443\u4e16\u754c]+",  [], Unicode, count, No, 10083;
    "class", ClassNonAscii16, "class/nonascii-16", r"[\u0080-\u0081\u0084-\u0085\u0088-\u0089\u008c-\u008d\u0090-\u0091\u0094-\u0095\u0098-\u0099\u009c-\u009d\u00e9\u00f1\u03b1\u03b2\u0440\u0443\u4e16\u754c]+", [], Unicode, count, No, 10083;
    "class", ClassNonAscii32, "class/nonascii-32", r"[\u0080-\u0081\u0084-\u0085\u0088-\u0089\u008c-\u008d\u0090-\u0091\u0094-\u0095\u0098-\u0099\u009c-\u009d\u00a0-\u00a1\u00a4-\u00a5\u00a8-\u00a9\u00ac-\u00ad\u00b0-\u00b1\u00b4-\u00b5\u00b8-\u00b9\u00bc-\u00bd\u00c0-\u00c1\u00c4-\u00c5\u00c8-\u00c9\u00cc-\u00cd\u00d0-\u00d1\u00d4-\u00d5\u00d8-\u00d9\u00dc-\u00dd\u00e9\u00f1\u03b1\u03b2\u0440\u0443\u4e16\u754c]+", [], Unicode, count, No, 10083;

    // ----- leading class runs -----------------------------------------------
    // The shape the run scanner exists for: a bounded repeat over a class too
    // dense for a first-set scan, over a corpus whose runs are almost all
    // shorter than the repeat demands. The four minimums bracket the threshold
    // in `MIN_CLASS_RUN` -- `{2}` is below it and must stay on the unscanned
    // path, the other three are above it and the win must grow with the
    // minimum, because the work a rejected position avoids is proportional to
    // it. `run/dense-hit` is the same pattern over a corpus that is one long
    // run, where the scan can skip nothing and so must not cost anything
    // either.
    "class", Run2,  "run/min-2",     "[A-Za-z0-9+/]{2}",  [], Logs, count, No, 26532;
    "class", Run4,  "run/min-4",     "[A-Za-z0-9+/]{4}",  [], Logs, count, No, 10677;
    "class", Run8,  "run/min-8",     "[A-Za-z0-9+/]{8}",  [], Logs, count, No, 3132;
    "class", Run16, "run/min-16",    "[A-Za-z0-9+/]{16}", [], Logs, count, No, 1562;
    "class", Run32, "run/min-32",    "[A-Za-z0-9+/]{32}", [], Logs, count, No, 175;
    "class", RunWord8, "run/word-8",  "[a-z]{8}",          [], Prose, count, No, 1005;


    // ----- loops ------------------------------------------------------------
    // Greedy, lazy and atomic differ only in give-back, so the three run the same
    // pattern shape over the same corpus.
    "loop", LoopGreedy,     "loop/single-greedy",     "a[a-z]*e",      [], Prose,  count, Count(""), 967;
    "loop", LoopLazy,       "loop/single-lazy",       "a[a-z]*?e",     [], Prose,  count, Count(""), 979;
    "loop", LoopAtomic,     "loop/single-atomic",     "a[a-z]*+e",     [dialect = Pcre], Prose,  count, No, 0;
    "loop", LoopGeneral,    "loop/general",           "(?:ab|cd)+",    [], Lower,  count, Count(""), 2521;
    "loop", LoopBounded,    "loop/bounded-small",     "[a-z]{4}",      [], Prose,  count, Count(""), 7254;
    "loop", LoopBoundedBig, "loop/bounded-large",     "[a-z]{40}",     [], Lower,  count, Count(""), 1638;
    "loop", LoopAutoAtomicHit,  "loop/auto-atomic-hit",  "[a-z]+ ",    [], Prose,  count, Count(""), 9042;
    "loop", LoopAutoAtomicMiss, "loop/auto-atomic-miss", "[a-z]+[a-z]",[], Prose,  count, Count(""), 11164;
    "loop", LoopNested,     "loop/nested",            "(?:[a-z]+ )+",  [], Prose,  count, Count(""), 2457;

    // ----- unicode ----------------------------------------------------------
    "unicode", UniCategory, "unicode/category",   r"\p{Lu}+",  [], Unicode, count, Count(""), 0;
    "unicode", UniScript,   "unicode/script",     r"\p{Greek}+",[], Unicode, count, Count(""), 2521;
    "unicode", UniGeneral,  "unicode/general",    r"\pL+",     [], Unicode, count, Count(""), 12604;
    "unicode", UniBlock,    "unicode/block",      r"\p{IsGreek}+", [], Unicode, count, No, 2521;
    "unicode", UniCatProse, "unicode/category-prose", r"\p{Lu}\w+", [], Prose, count, Count(""), 1302;
    // A boolean property rather than a general category. With `unicode-bool` off
    // -- which is the default, and the configuration this suite builds -- these do
    // not resolve to baked ranges, so this is the only case that exercises the
    // lowering for them.
    "unicode", UniBool,     "unicode/bool-property", r"\p{Alphabetic}+", [], Unicode, count, No, 12604;
    "unicode", UniFold,     "unicode/case-fold",  r"\u0391\u0392",  [case_insensitive], Unicode, count, No, 2521;
    "unicode", UniWord,     "unicode/word",       r"\w+",      [], Unicode, count, Count(""), 12604;
    "unicode", AsciiWord,   "unicode/ascii-word", "[A-Za-z0-9_]+", [], Unicode, count, Count(""), 2521;
    "unicode", UniBoundary, "unicode/boundary",   r"\b\w+\b",  [], Unicode, count, Count(""), 12604;
    "unicode", UniDigits,   "unicode/digit",      r"\d+",      [], Digits,  count, Count(""), 4096;

    // ----- backtracking constructs -----------------------------------------
    // Not expressible in the `regex` crate, so `expected` here rests on this
    // crate's own semantics tests rather than on an independent engine.
    "backtrack", BackrefFwd,   "backtrack/backref",         r"([a-z])\1",       [dialect = Pcre], Prose,   count, No, 1092;
    "backtrack", BackrefCasei, "backtrack/backref-casei",   r"([a-z])\1",  [case_insensitive, dialect = Pcre], Prose, count, No, 1101;
    "backtrack", BackrefCaseiLong, "backtrack/backref-casei-long", r"([a-z]+) \1", [case_insensitive, dialect = Pcre], Prose, count, No, 410;
    "backtrack", LookAhead,    "backtrack/lookahead",       r"[a-z]+(?= )",     [dialect = Pcre], Prose,   count, No, 9042;
    "backtrack", LookAheadNeg, "backtrack/lookahead-neg",   r"[a-z]+(?! )",     [dialect = Pcre], Prose,   count, No, 11281;
    "backtrack", LookBehind,   "backtrack/lookbehind",      r"(?<= )[a-z]+",    [dialect = Pcre], Prose,   count, No, 9554;
    // These two are within a dozen instructions of each other, and that is the
    // point rather than a redundancy: `[a-z]++` is defined as sugar for
    // `(?>[a-z]+)`, so the pair asserts the sugar stays free. Either case alone
    // would keep measuring its own construct while missing a codegen change that
    // gave possessive quantifiers a separate, slower path -- the gate compares
    // each case to its own baseline, so a regression in one and not the other
    // fires exactly as it should. See B11 in `docs/TODO.md`.
    "backtrack", AtomicGroup,  "backtrack/atomic-group",    r"(?>[a-z]+)e",     [dialect = Pcre], Prose,   count, No, 0;
    "backtrack", Possessive,   "backtrack/possessive",      r"[a-z]++e",        [dialect = Pcre], Prose,   count, No, 0;

    // ----- surfaces ---------------------------------------------------------
    // The same pattern over the same corpus through every public entry point, so
    // that per-match overhead is separable from scanning cost.
    "surface", SurfCount,      "surface/count",        r"[a-z]+",              [], Prose, count,        Count(""), 11776;
    "surface", SurfIsMatch,    "surface/is-match",     r"[a-z]+",              [], Prose, is_match,     No, 1, repeat 2048;
    "surface", SurfFindIter,   "surface/find-iter",    r"[a-z]+",              [], Prose, find_iter,    No, 48216;
    "surface", SurfCaptures,   "surface/captures",     r"([a-z]+) ([a-z]+)",   [], Prose, captures,     No, 14562;
    "surface", SurfCapsRead,   "surface/captures-read",r"([a-z]+) ([a-z]+)",   [], Prose, captures_read,No, 14562;
    "surface", SurfCapsByName,"surface/captures-by-name", r"(?<id>\d+) (?<kind>[a-z]+) path=(?<path>\S+) status=(?<status>\d+)", [], Logs, captures_by_name, No, 7570;
    "surface", SurfReplace,    "surface/replace-all",  r"[a-z]+",              [], Prose, replace,      No, 40872;
    "surface", SurfReplaceTpl, "surface/replace-template", r"([a-z])([a-z]*)",  [], Prose, replace_template, No, 89088;
    "surface", SurfSplit,      "surface/split",        r"[a-z]+",              [], Prose, split,        No, 11777;

    // ----- capture-slot scaling ---------------------------------------------
    // The same match, cut into a different number of groups. Every one of these
    // pins `token=` and then consumes exactly the same 32 characters of the
    // token with exactly the same character class, so the scanning work, the
    // candidate starts and the number of matches are identical across the four
    // -- 175 matches each -- and the only thing that varies is how many capture
    // slots the match has to record and the workload has to read. Nothing else
    // in the suite varies `N` at all, so before these existed the per-slot cost
    // was unmeasured.
    //
    // `NCAPS` is `total_slots`, i.e. two per group, so 2/8/16/32 groups is
    // 4/16/32/64 slots. They are powers of two because the 32-character token
    // has to divide evenly between them; groups of unequal width would vary the
    // unrolling of the bounded repeats as well as the slot count, and the point
    // of the family is that only one thing moves.
    //
    // What they measured when they were added: 228,824 / 300,015 / 358,602 /
    // 491,774 instructions, i.e. roughly 45-70 instructions per extra group per
    // match, rising smoothly with no discontinuity anywhere.
    //
    // The reset cases below measure the other dimension: no prefilter, no
    // matches, and one failed attempt at every byte, bracketing 49 internal
    // slots. They guard whether LLVM keeps eliminating the per-attempt reset.
    "caps", CapsGroups2,  "caps/groups-2",  r"token=([a-z0-9]{16})([a-z0-9]{16})", [], Logs, captures, No, 525;
    "caps", CapsGroups8,  "caps/groups-8",  r"token=([a-z0-9]{4})([a-z0-9]{4})([a-z0-9]{4})([a-z0-9]{4})([a-z0-9]{4})([a-z0-9]{4})([a-z0-9]{4})([a-z0-9]{4})", [], Logs, captures, No, 1575;
    "caps", CapsGroups16, "caps/groups-16", r"token=([a-z0-9]{2})([a-z0-9]{2})([a-z0-9]{2})([a-z0-9]{2})([a-z0-9]{2})([a-z0-9]{2})([a-z0-9]{2})([a-z0-9]{2})([a-z0-9]{2})([a-z0-9]{2})([a-z0-9]{2})([a-z0-9]{2})([a-z0-9]{2})([a-z0-9]{2})([a-z0-9]{2})([a-z0-9]{2})", [], Logs, captures, No, 2975;
    "caps", CapsGroups32, "caps/groups-32", r"token=([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])([a-z0-9])", [], Logs, captures, No, 5775;
    "caps", CapsReset24, "caps/reset-24", r"(?s)(.)[^y]|(x)()()()()()()()()()()()()()()()()()()()()()()()", [], Reset, captures, No, 0;
    "caps", CapsReset26, "caps/reset-26", r"(?s)(.)[^y]|(x)()()()()()()()()()()()()()()()()()()()()()()()()()", [], Reset, captures, No, 0;
    "caps", CapsResetConfirmed24, "caps/reset-confirmed-24", r"(?s)([a-z]{4})[^y]|(x)()()()()()()()()()()()()()()()()()()()()()()()", [], Reset, captures, No, 0;
    "caps", CapsResetConfirmed26, "caps/reset-confirmed-26", r"(?s)([a-z]{4})[^y]|(x)()()()()()()()()()()()()()()()()()()()()()()()()()", [], Reset, captures, No, 0;
    "caps", CapsResetRtl24, "caps/reset-rtl-24", r"(?s)(.)[^y]|(x)()()()()()()()()()()()()()()()()()()()()()()()", [right_to_left, dialect = DotNet], Reset, captures, No, 0;
    "caps", CapsResetRtl26, "caps/reset-rtl-26", r"(?s)(.)[^y]|(x)()()()()()()()()()()()()()()()()()()()()()()()()()", [right_to_left, dialect = DotNet], Reset, captures, No, 0;

    // Right-to-left iteration materializes its results to return them in text
    // order. Each surface is measured at 1 KiB and 64 KiB with a match at every
    // byte and with a sparse literal, making both the slope and match-density
    // term visible.
    "rtl", RtlFindDense1k,  "rtl/find-dense-1k",  r"y",   [right_to_left, dialect = DotNet], Reset1k, find_iter, No, 1024;
    "rtl", RtlFindDense64k, "rtl/find-dense-64k", r"y",   [right_to_left, dialect = DotNet], Reset,   find_iter, No, 65536;
    "rtl", RtlFindSparse1k, "rtl/find-sparse-1k", r"the", [right_to_left, dialect = DotNet], Prose1k, find_iter, No, 21;
    "rtl", RtlFindSparse64k,"rtl/find-sparse-64k",r"the", [right_to_left, dialect = DotNet], Prose,   find_iter, No, 2178;
    "rtl", RtlCapsDense1k,  "rtl/caps-dense-1k",  r"(y)", [right_to_left, dialect = DotNet], Reset1k, captures, No, 2048;
    "rtl", RtlCapsDense64k, "rtl/caps-dense-64k", r"(y)", [right_to_left, dialect = DotNet], Reset,   captures, No, 131072;
    "rtl", RtlCapsSparse1k, "rtl/caps-sparse-1k", r"(the)", [right_to_left, dialect = DotNet], Prose1k, captures, No, 14;
    "rtl", RtlCapsSparse64k,"rtl/caps-sparse-64k",r"(the)", [right_to_left, dialect = DotNet], Prose,   captures, No, 1452;
    "rtl", RtlReplaceDense1k,  "rtl/replace-dense-1k",  r"y",   [right_to_left, dialect = DotNet], Reset1k, replace, No, 2048;
    "rtl", RtlReplaceDense64k, "rtl/replace-dense-64k", r"y",   [right_to_left, dialect = DotNet], Reset,   replace, No, 131072;
    "rtl", RtlReplaceSparse1k, "rtl/replace-sparse-1k", r"the", [right_to_left, dialect = DotNet], Prose1k, replace, No, 1017;
    "rtl", RtlReplaceSparse64k,"rtl/replace-sparse-64k",r"the", [right_to_left, dialect = DotNet], Prose,   replace, No, 64810;

    // ----- anchors and boundaries ------------------------------------------
    "anchor", AnchorStart,  "anchor/start",       "^Sherlock",        [], Prose, count, Count(""), 0, repeat 2048;
    "anchor", AnchorMulti,  "anchor/multiline",   "^[A-Z]",[multi_line], Prose, count, Count("(?m)"), 128;
    // The same anchor in a dialect whose line terminators are a *set* of
    // characters, which routes `^` through `is_bol_any` rather than the
    // single-byte `is_bol`. Without this the `*_any` helpers had no case at all.
    "anchor", AnchorMultiJs, "anchor/multiline-js", "^[A-Z]", [multi_line, dialect = JavaScript], Prose, count, No, 128;
    "anchor", AnchorEnd,    "anchor/end-multi",   "[a-z]$",[multi_line], Prose, count, Count("(?m)"), 762;
    "anchor", AnchorWordB,  "anchor/word",        r"\bthe\b",         [], Prose, count, Count(""), 566;
    "anchor", AnchorAlt,    "anchor/in-alternation", "^Sherlock|^Watson", [], Prose, count, Count(""), 0, repeat 2048;

    // ----- alternation dispatch ---------------------------------------------
    // Branches that share a first byte used to defeat the `match` dispatch
    // entirely, so every branch was tried in sequence. These two are the same
    // shape with and without a shared byte, and are deliberately not pure
    // literals, so that a literal prefilter does not answer the question first.
    "alt", AltDistinct, "alt/distinct-first-byte", r"S[a-z]+e|H[a-z]+e|W[a-z]+e|B[a-z]+e", [], Prose, count, Count(""), 177;
    "alt", AltShared,   "alt/shared-first-byte",   r"S[a-z]+e|S[a-z]+d|H[a-z]+e|H[a-z]+d", [], Prose, count, Count(""), 147;
    // Five Unicode-capable branches used to count as unknown in all 53 ASCII
    // arms, exceeding the switch's duplication budget. The explicit high-byte
    // fallback keeps their ASCII member bucketed without losing `é`.
    "alt", AltUnicodeWide, "alt/unicode-wide-switch", r"(?=.)(A\x00|B\x00|C\x00|D\x00|E\x00|F\x00|G\x00|H\x00|I\x00|J\x00|K\x00|L\x00|M\x00|N\x00|O\x00|P\x00|Q\x00|R\x00|S\x00|T\x00|U\x00|V\x00|W\x00|X\x00|Y\x00|Z\x00|a\x00|b\x00|c\x00|d\x00|e\x00|f\x00|g\x00|h\x00|i\x00|j\x00|k\x00|l\x00|m\x00|n\x00|o\x00|p\x00|q\x00|r\x00|s\x00|t\x00|u\x00|v\x00|w\x00|x\x00|y\x00|z\x00|0\x00|[aé]\x00q0|[aé]\x00q1|[aé]\x00q2|[aé]\x00q3|[aé]\x00q4)", [dialect = Pcre], Barren, count, No, 0;

    // Every branch requires the same trailing literal. Without common-suffix
    // factoring the root stays an alternation, `detect_reverse_inner` never sees
    // it, and `next_start` scans for the union of the branches' first bytes --
    // `[0-9A-Zt]`, which is dense in prose. Factored, `next_start` becomes a
    // `memmem` skip-scan for "ing".
    "alt", AltSuffix, "alt/shared-suffix", r"[0-9]+ing|[A-Z]+ing|th[a-z]+ing", [], Prose, count, Count(""), 20;
    "alt", AltWide, "alt/shared-wide", r"S[a-z]+e|S[a-z]+d|S[a-z]+t|H[a-z]+e|H[a-z]+d|H[a-z]+t|W[a-z]+e|W[a-z]+d|W[a-z]+t", [], Prose, count, Count(""), 197;

    // ----- byte-mode literals ----------------------------------------------
    // A byte-mode literal above `\x7f` has to reach a byte-oriented prefilter: the
    // `&str` ones would search for its UTF-8 encoding instead, so the whole
    // prefilter used to be dropped on exactly the workload byte mode exists for.
    // `\xc3\xa9` is the UTF-8 encoding of `\u{e9}`, which the unicode corpus is
    // full of and the barren corpus has none of.
    "bytes", ByteLitHit,  "bytes/non-ascii-literal-hit",  r"\xc3\xa9", [bytes], Unicode, byte_count, No, 2521;
    "bytes", ByteLitMiss, "bytes/non-ascii-literal-miss", r"\xc3\xa9", [bytes], Barren,  byte_count, No, 0;
    // The ASCII control: same shape, already had a prefilter, must not move.
    "bytes", ByteLitAscii, "bytes/ascii-literal",         r"the",       [bytes], Prose,   byte_count, No, 726;
    // The shape the published report loses hardest on: an 8-byte signature
    // searched for in 64 KB of data that is not text, with exactly one hit. Every
    // other byte case is either dense in matches or runs over prose, so this path
    // -- one `memmem` sweep to a single match over binary -- had no deterministic
    // measurement at all, and a 114x wall-clock gap could be neither reproduced
    // nor refuted. See B1 in `docs/TODO.md`.
    "bytes", ByteSignature,"bytes/binary-signature",      r"\x89PNG\r\n\x1a\n", [bytes], Binary, byte_count, No, 1;

    // ----- streaming --------------------------------------------------------
    // The `push`/`finish` driver had no benchmark of any kind, despite being a
    // complete public matching surface with a non-trivial hot loop: every block
    // copies into the window, rescans retained bytes and trims by `copy_within`.
    // The pair differs only in how much of the window survives each block -- a
    // pattern whose window is a few bytes trims almost everything, one whose
    // window is wide retains and rescans much more -- which is the axis the
    // rescan-and-trim policy actually lives on.
    "push", PushNarrow, "push/narrow-window", r"[a-z]{4,8}",  [push], Prose, push_blocks, Count(""), 6249;
    "push", PushWide,   "push/wide-window",   r"[A-Za-z ]{20,60}", [push], Prose, push_blocks, Count(""), 1287;

    // ----- io ---------------------------------------------------------------
    // `DEFAULT_BLOCK_SIZE` is documented as "large enough that the read is not
    // the bottleneck". These three run the identical workload over the identical
    // 1 MiB corpus and differ only in block size, so the spread between them *is*
    // the per-block overhead that claim is about. See B8 in `docs/TODO.md`.
    "io", IoBlk4k,   "io/push-replace-4k",   r"[a-z]{4,8}", [push], Stream, push_replace_4k,   No, 701072;
    "io", IoBlk64k,  "io/push-replace-64k",  r"[a-z]{4,8}", [push], Stream, push_replace_64k,  No, 701072;
    "io", IoBlk256k, "io/push-replace-256k", r"[a-z]{4,8}", [push], Stream, push_replace_256k, No, 701072;
    // The full layer, end to end, over an in-memory reader.
    "io", IoReplace, "io/replace-all",       r"[a-z]{4,8}", [push], Stream, io_replace,        No, 701072;
    "split-stream", SplitPushDense4k,  "split-stream/push-dense-4k",  r" ",        [push], Stream, push_split_4k,  No, 873808;
    "split-stream", SplitPushDense64k, "split-stream/push-dense-64k", r" ",        [push], Stream, push_split_64k, No, 873808;
    "split-stream", SplitPushSparse4k, "split-stream/push-sparse-4k", r"Sherlock", [push], Stream, push_split_4k,  No, 1046528;
    "split-stream", SplitPushSparse64k,"split-stream/push-sparse-64k",r"Sherlock", [push], Stream, push_split_64k, No, 1046528;
    "split-stream", SplitIoDense4k,    "split-stream/io-dense-4k",    r" ",        [push], Stream, io_split_4k,    No, 873808;
    "split-stream", SplitIoDense64k,   "split-stream/io-dense-64k",   r" ",        [push], Stream, io_split_64k,   No, 873808;
    "split-stream", SplitIoSparse4k,   "split-stream/io-sparse-4k",   r"Sherlock", [push], Stream, io_split_4k,    No, 1046528;
    "split-stream", SplitIoSparse64k,  "split-stream/io-sparse-64k",  r"Sherlock", [push], Stream, io_split_64k,   No, 1046528;

    // ----- length gating ----------------------------------------------------
    // Validation-shaped work: one `is_match` per short record. A pattern with a
    // known minimum width can reject a shorter record without scanning it, so the
    // accept and reject arms of the same pattern are separate cases — the gate is
    // only a win if the reject arm falls without making the accept arm pay.
    // These are marked unportable because the workload is a per-record validation
    // rather than a count of matches in the corpus, so the registry value is not a
    // number `find_iter` over the whole haystack could reproduce. `validate_cases_
    // agree_with_the_regex_crate` in `tests/feature_counts.rs` cross-checks them
    // line by line instead.
    "length", LenUuidAccept, "length/uuid-accept", "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$", [], Uuids,      validate, No, 1771;
    "length", LenUuidReject, "length/uuid-reject", "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$", [], UuidsShort, validate, No, 0;
    // The control for the two above: the same validation shape with an unanchored
    // pattern, which deliberately gets no gate. It is the case that would move if
    // the gate were ever extended to unanchored patterns, and the case that would
    // catch it being extended by accident.
    "length", LenUnanchored, "length/unanchored-no-gate", "[0-9a-f]{40}", [], UuidsShort, validate, No, 0;


    // ----- rebar losses -----------------------------------------------------
    // Every case below mirrors one where the rebar comparison against
    // `rust/regex` put us behind, so that the gap has a deterministic number in
    // this repository rather than only a wall-clock one on a shared machine.
    // They are *mirrors*, not copies: the pattern is byte-for-byte the
    // benchmark's, but the haystack is a generated corpus with the same
    // character as the benchmark's, since rebar's haystacks are megabytes of
    // downloaded data this suite cannot carry.
    //
    // Each loss is paired with the control that localised it. The pair is the
    // measurement -- a single number here says only "this pattern costs
    // something" -- so neither half may be deleted without the other.

    // P6. `08-words/all-english` is a 3.0x win and `08-words/long-english` a
    // 2.1x loss; the only difference is the minimum bound, so the bound is what
    // costs. Both scan the same class over the same corpus.
    "rebar", RebarWordsAll,  "rebar/words-all-en",  r"\b[0-9A-Za-z_]+\b",      [], Prose, count, Count(""), 12229;
    "rebar", RebarWordsLong, "rebar/words-long-en", r"\b[0-9A-Za-z_]{12,}\b",  [], Prose, count, Count(""), 71;

    // P5. `10-bounded-repeat/letters-en` is at parity and `letters-ru` a 3.6x
    // loss. The repeat is identical; what is repeated is not, so the pair holds
    // the bound fixed and varies only the class -- and with it the corpus, since
    // a Unicode class over ASCII text would measure neither benchmark.
    "rebar", RebarLettersEn, "rebar/letters-en", r"[A-Za-z]{8,13}", [], Prose,    count, Count(""), 1064;
    "rebar", RebarLettersRu, "rebar/letters-ru", r"\p{L}{8,13}",    [], Cyrillic, count, Count(""), 1366;
    // The other half of P5, and a different mechanism: the repeated thing is a
    // group rather than a class. Kept separate because P5 says to split it out
    // if it turns out not to share the Unicode cause.
    "rebar", RebarCapitals,  "rebar/capitals",   r"(?:[A-Z][a-z]+\s*){10,100}", [], Capitals, count, Count(""), 268;

    // Unicode and ASCII case-insensitive literal prefilter controls.
    "rebar", RebarLitEn,    "rebar/lit-casei-en",    "Sherlock Holmes", [case_insensitive], Prose,    count, Count("(?i)"), 17;
    "rebar", RebarLitRu,    "rebar/lit-casei-ru",    "Шерлок Холмс",    [case_insensitive], Cyrillic, count, Count("(?i)"), 682;
    "rebar", RebarAltEn,    "rebar/alt-casei-en",    "Sherlock Holmes|John Watson|Irene Adler|Inspector Lestrade|Professor Moriarty", [case_insensitive], Prose,    count, Count("(?i)"), 28;
    "rebar", RebarAltRu,    "rebar/alt-casei-ru",    "Шерлок Холмс|Джон Уотсон|Ирен Адлер|инспектор Лестрейд|профессор Мориарти",     [case_insensitive], Cyrillic, count, Count("(?i)"), 682;

    // P2. `04-ruff-noqa/real` is a 7.4x loss and `tweaked` -- the same pattern
    // with the nullable leading group removed, so that it starts with a literal
    // -- is at parity. The pair is the whole evidence that the leading `(\s*)`
    // is what costs, so `tweaked` is not an optional extra.
    "rebar", RebarNoqaReal,    "rebar/noqa-real",    r"(\s*)((?:# [Nn][Oo][Qq][Aa])(?::\s?(([A-Z]+[0-9]+(?:[,\s]+)?)+))?)", [], Code, count, Count(""), 81;
    "rebar", RebarNoqaTweaked, "rebar/noqa-tweaked", r"(?:# [Nn][Oo][Qq][Aa])(?::\s?(([A-Z]+[0-9]+(?:[,\s]+)?)+))?",        [], Code, count, Count(""), 81;

    // The same regex over a hundred bytes and over ten thousand. The optimized
    // short workload is below the empty-harness subtraction floor, so repeat it
    // enough times to keep a nonzero deterministic regression sentinel.
    "rebar", RebarRedosShort, "rebar/redos-short", r".*.*=.*", [], RedosShort, count, Count(""), 1, repeat 100;
    "rebar", RebarRedosLong,  "rebar/redos-long",  r".*.*=.*", [], Redos,      count, Count(""), 1;

    // ----- the DFA tier -----------------------------------------------------
    // F2's premise, stated as a measurement. The tier claims a table walk beats
    // trying every branch of a wide alternation at every position, and until
    // this row existed nothing in the suite selected the tier at all -- so the
    // claim was calibrated only by what it did *not* regress.
    //
    // Twenty branches is just over `MIN_ALTERNATION_FOR_DFA`; rebar's `03-date`
    // has 990. `Digits` is the corpus that makes the case honest: every byte is
    // a digit or a separator, so the leading `[0-9]` admits a position roughly
    // every other byte and the engine then tries all twenty branches there and
    // fails. A corpus with no digits would let the first-byte dispatch reject
    // everything and would measure nothing.
    "dfa", DfaWideAlt, "dfa/wide-alternation",
        r"(?-u:[0-9](?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve))",
        [], Digits, count, Count(""), 0;
    // The same table with Unicode word boundaries. ASCII input stays on the
    // table; non-ASCII input falls back to the ordinary matcher.
    "dfa", DfaWideAltBoundary, "dfa/wide-alternation-boundary",
        r"\b(?-u:[0-9](?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve))\b",
        [], Digits, count, Count(""), 0;
    // `03-date` contains captures but asks only for whole-match spans. These
    // cases guard the split where the DFA answers `find`/`count` directly and
    // the backtracker runs only when the caller actually requests captures.
    // The text and byte rows exercise the two independently lowered alphabets.
    "dfa", DfaCapturedDate, "dfa/captured-date",
        r"([0-9])(?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve)",
        [case_insensitive], DateTokens, count, Count("(?i)"), 9362;
    "dfa", DfaCapturedDateBytes, "dfa/captured-date-bytes",
        r"([0-9])(?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec|mon|tue|wed|thu|fri|sat|sun|eve)",
        [bytes, case_insensitive], DateTokens, byte_count, Count("(?i)"), 9362;
}


/// Build the `regex`-crate equivalent of a case, for cross-checking counts.
///
/// Returns `None` for cases the crate cannot express.
#[must_use]
pub fn regex_for(f: &Feature) -> Option<regex::Regex> {
    let Portable::Count(flags) = f.portable else {
        return None;
    };
    regex::RegexBuilder::new(&format!("{flags}{}", f.pattern))
        .unicode(true)
        .build()
        .ok()
}

// ----- RegexSet cases -------------------------------------------------------
//
// Sets are declared separately because `regex_set!` takes a list of patterns
// rather than one, so they cannot share the table above. That also means the
// isolation gate has to be written out by hand here: a set serves several cases,
// so its declaration survives if *any* of them is the one being isolated.

#[cfg(any(
    not(icount_isolate),
    icount_case = "set/literal-rich-hit",
    icount_case = "set/literal-rich-miss",
    icount_case = "set/is-match"
))]
regex_set! {SetLiteralRich, [r"Sherlock", r"Watson", r"Baker", r"Adler", r"Lestrade"]}
#[cfg(any(not(icount_isolate), icount_case = "set/literal-dense"))]
regex_set! {SetLiteralDense, [r"the", r"and", r"of", r"to", r"in"]}
#[cfg(any(
    not(icount_isolate),
    icount_case = "set/literal-poor-hit",
    icount_case = "set/literal-poor-miss"
))]
regex_set! {SetLiteralPoor, [r"[a-z]{6}", r"[A-Z][a-z]+", r"\d+", r"[aeiou]{3}", r"[^ ]{9}"]}

/// One `RegexSet` benchmark case.
pub struct SetFeature {
    pub name: &'static str,
    pub corpus: Corpus,
    pub expected: usize,
    pub run: fn(&str) -> usize,
}

pub static SET_FEATURES: &[SetFeature] = &[
    #[cfg(any(not(icount_isolate), icount_case = "set/literal-rich-hit"))]
    SetFeature {
        name: "set/literal-rich-hit",
        corpus: Corpus::Prose,
        expected: 4,
        run: |h| SetLiteralRich.matches(h).iter().count(),
    },
    #[cfg(any(not(icount_isolate), icount_case = "set/literal-rich-miss"))]
    SetFeature {
        name: "set/literal-rich-miss",
        corpus: Corpus::Barren,
        expected: 0,
        run: |h| SetLiteralRich.matches(h).iter().count(),
    },
    #[cfg(any(not(icount_isolate), icount_case = "set/literal-poor-hit"))]
    SetFeature {
        name: "set/literal-poor-hit",
        corpus: Corpus::Prose,
        expected: 5,
        run: |h| SetLiteralPoor.matches(h).iter().count(),
    },
    #[cfg(any(not(icount_isolate), icount_case = "set/literal-poor-miss"))]
    SetFeature {
        name: "set/literal-poor-miss",
        corpus: Corpus::Barren,
        expected: 0,
        run: |h| SetLiteralPoor.matches(h).iter().count(),
    },
    // Every needle occurs thousands of times in English prose, so the shared
    // prefilter reports a match span constantly and `mark_window` -- the
    // straddling-needle rescan -- runs as often as it ever will.
    #[cfg(any(not(icount_isolate), icount_case = "set/literal-dense"))]
    SetFeature {
        name: "set/literal-dense",
        corpus: Corpus::Prose,
        expected: 5,
        run: |h| SetLiteralDense.matches(h).iter().count(),
    },
    #[cfg(any(not(icount_isolate), icount_case = "set/is-match"))]
    SetFeature {
        name: "set/is-match",
        corpus: Corpus::Prose,
        expected: 1,
        run: |h| usize::from(SetLiteralRich.is_match(h)),
    },
];
