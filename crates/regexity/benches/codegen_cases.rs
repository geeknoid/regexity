// The compile-time cost corpus: patterns whose codegen cost is worth tracking.
//
// Included (via `include!`) by `benches/compile_time.rs` and
// `tests/codegen_size.rs`.
//
// Every other benchmark in this repository measures *match* time. This corpus
// exists for the cost `regexity` imposes on its user's build, which is the cost
// that distinguishes it from a runtime engine and the one a user pays on every
// rebuild.
//
// The measurements that motivated this are worth keeping in view, because they
// are not what one would guess. For 100 patterns of this kind, producing 1.76 MB
// of generated Rust, `regexity`'s own analysis takes 0.42 s while the release
// build of the result takes 31.89 s. The analysis is 1.3% of the cost. **Emitted
// bytes, not analysis time, is the thing to watch** — anything that caches or
// precomputes our own work targets the 1.3% and leaves the rest untouched.
//
// So generated size is the gated metric here. It is deterministic, so it can be
// pinned exactly; build times are recorded as context and are far too noisy on a
// shared machine to gate anything.
//
// It is a weaker proxy for build cost than the paragraph above suggests, though,
// and that is worth knowing before trading match performance for size. Lifting
// the ~2.4 KB `impl Regex` block out of every matcher and into the runtime's
// `impl_regex!` cut the total here by 10.9% -- and by over 50% on the small
// patterns -- but moved an end-to-end release build of 100 mixed patterns only
// from 4.38 s to 4.25 s, and 200 small patterns from 2.28 s to 2.23 s. Both are
// barely outside the run-to-run spread. Not all emitted bytes cost the same:
// straight-line delegation is cheap for rustc and LLVM, and the matcher
// functions are not.
//
// A second, sharper proxy now sits beside it. `icount_baseline.sh --text` builds
// the icount harness once per case with only that case compiled in, and reports
// `.text` bytes less what an empty harness costs -- the machine-code footprint of
// one generated matcher and the runtime it drags in, which is what an
// instruction cache sees. `benches/text_size_baseline.txt` pins it for the gate
// tier at 2%, the same tolerance emitted source gets. The two disagree usefully:
// `prefilter/teddy-miss` is 211 KB of `.text` against `unicode/word`'s 6.6 KB,
// a ratio no source-byte count reproduces.
//
// The other half of the honesty is the profile. Everything above, and every
// number this repository gates on, is measured under `[profile.release] lto =
// "fat", codegen-units = 1` with `-C target-cpu=x86-64-v3`. A downstream user
// gets `lto = false, codegen-units = 16` and baseline x86-64.
// `icount_baseline.sh --downstream` builds and measures both, and the answer is
// that the profile is **not** a fair proxy. Across the gate tier the downstream
// build retires between -1.6% and +48.7% more instructions:
// `prefilter/substring-hit` +48.7%, `loop/general` +43.6%, `surface/captures`
// +40.8%, `io/replace-all` +27.9%, `prefilter/teddy-miss` +20.9%,
// `loop/auto-atomic-hit` +13.9%, `class/range-ascii` +13.5%,
// `set/literal-poor-miss` +13.1%, `backtrack/lookahead` +12.0%, `unicode/word`
// +1.4%, `run/min-8` -0.1%, `class/scattered-25` -1.6%.
//
// Two cases fall on the other side of zero, which is the part that matters: the
// gap is not a constant factor that could be divided out, so a change can look
// like an improvement here and be neutral or worse for a user. The AVX2 backend
// is still selected at run time downstream -- what changes is everything around
// it, which compiles for baseline x86-64 and is inlined across crates far less.
//
// So read the gated numbers as a regression detector for changes to this
// codebase, not as a prediction of what a user's binary costs. When a change
// trades one of these against the other -- inlining policy especially, where a
// past sweep found the two profiles disagreeing in sign -- run `--downstream`
// before believing the suite.

/// One pattern whose codegen cost is tracked.
pub struct CodegenCase {
    /// Stable id, used as the baseline key and as the generated type name.
    pub name: &'static str,
    /// What kind of cost this case is here to represent.
    pub about: &'static str,
    pub input: CodegenInput,
}

/// Input compiled by one code-generation case.
pub enum CodegenInput {
    Regex(&'static str),
    Set(SetRegime),
}

/// RegexSet shapes whose compiler cost is tracked.
#[derive(Clone, Copy)]
pub enum SetRegime {
    PureLiteral,
    LiteralPoor,
    Mixed,
    Wide,
    Routes,
}

impl SetRegime {
    fn patterns(self) -> Vec<String> {
        match self {
            Self::PureLiteral => (0..32).map(|i| format!("literal-{i:03}")).collect(),
            Self::LiteralPoor => (1..=32)
                .map(|i| format!(r"[a-z]{{{i},{}}}\d?", i + 3))
                .collect(),
            Self::Mixed => (0..16)
                .map(|i| {
                    if i % 2 == 0 {
                        format!("route-{i:02}")
                    } else {
                        format!(r"[a-z]{{{i},{}}}\d?", i + 4)
                    }
                })
                .collect(),
            Self::Wide => (0..160).map(|i| format!("keyword-{i:03}")).collect(),
            Self::Routes => [
                r"^/api/v1/users/\d+$",
                r"^/api/v1/users/\d+/posts$",
                r"^/api/v1/posts/[0-9a-f]{8}$",
                r"^/api/v1/search\?q=.*$",
                r"^/static/[\w./-]+\.(?:css|js|png|svg)$",
                r"^/health$",
                r"^/metrics$",
                r"^/admin/[\w/]+$",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        }
    }
}

impl CodegenCase {
    pub fn input_len(&self) -> usize {
        match self.input {
            CodegenInput::Regex(pattern) => pattern.len(),
            CodegenInput::Set(regime) => regime.patterns().iter().map(String::len).sum(),
        }
    }

    pub fn build(
        &self,
        type_name: String,
    ) -> Result<
        regexity_macros_impl::proc_macro2::TokenStream,
        regexity_macros_impl::CompileError,
    > {
        match self.input {
            CodegenInput::Regex(pattern) => {
                regexity_macros_impl::RegexBuilder::new(type_name, pattern).build()
            }
            CodegenInput::Set(regime) => {
                regexity_macros_impl::RegexSetBuilder::new(type_name, regime.patterns()).build()
            }
        }
    }
}

/// Patterns chosen to span the shapes that drive emitted size: literal
/// alternations, bounded repetition (which is unrolled), Unicode classes (which
/// bake tables), captures, and the long real-world patterns people actually
/// write.
pub static CODEGEN_CASES: &[CodegenCase] = &[
    CodegenCase {
        name: "literal",
        about: "a bare literal — the floor for any generated matcher",
        input: CodegenInput::Regex("Sherlock"),
    },
    CodegenCase {
        name: "email",
        about: "a typical validation pattern",
        input: CodegenInput::Regex(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$"),
    },
    CodegenCase {
        name: "rfc3339",
        about: "many small bounded repeats and captures",
        input: CodegenInput::Regex(r"^(\d{4})-(\d{2})-(\d{2})[Tt ](\d{2}):(\d{2}):(\d{2})(?:\.(\d+))?(?:[Zz]|[+-]\d{2}:\d{2})$"),
    },
    CodegenCase {
        name: "ipv4",
        about: "a deep alternation of numeric ranges",
        input: CodegenInput::Regex(r"^(?:(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\.){3}(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)$"),
    },
    CodegenCase {
        name: "apache-log",
        about: "many captures over a long structured line",
        input: CodegenInput::Regex(r#"^(\S+) (\S+) (\S+) \[([^\]]+)\] "(\w+) (\S+) ([^"]*)" (\d{3}) (\d+|-)$"#),
    },
    CodegenCase {
        name: "unroll-64",
        about: "a bounded repeat past the unrolling limit, so emitted as a counter",
        input: CodegenInput::Regex("(?:abc){1,64}"),
    },
    CodegenCase {
        name: "unroll-1000",
        about: "the same shape at a far larger bound — a counter is flat in it",
        input: CodegenInput::Regex("(?:abc){1,1000}"),
    },
    CodegenCase {
        name: "unroll-8",
        about: "the same shape below the limit, still unrolled, to show how size scales",
        input: CodegenInput::Regex("(?:abc){1,8}"),
    },
    // The three cases above all vary `max` with `min = 1`, which is the axis
    // `MAX_UNROLL` bounds. These four vary `min`, which is the axis nothing
    // bounds: the mandatory copies are emitted straight-line whatever the count,
    // in both the bounded and the unbounded form. Without them the size gate is
    // blind to the only emission path whose size grows without limit in a
    // user-supplied integer. `mandatory-1000` is deliberately large; that number
    // is the finding.
    CodegenCase {
        name: "mandatory-8",
        about: "a mandatory repeat below the unrolling limit — the floor of the min axis",
        input: CodegenInput::Regex("(?:abc){8}"),
    },
    CodegenCase {
        name: "mandatory-64",
        about: "the same shape past the limit, which bounds `max - min` and not `min`",
        input: CodegenInput::Regex("(?:abc){64}"),
    },
    CodegenCase {
        name: "mandatory-1000",
        about: "the same shape at a far larger count, to show the curve is linear in it",
        input: CodegenInput::Regex("(?:abc){1000}"),
    },
    CodegenCase {
        name: "mandatory-open-64",
        about: "the unbounded form, whose mandatory prefix is emitted the same way",
        input: CodegenInput::Regex("(?:abc){64,}"),
    },
    CodegenCase {
        name: "alt-16",
        about: "a sixteen-way literal alternation",
        input: CodegenInput::Regex("alpha|bravo|charlie|delta|echo|foxtrot|golf|hotel|india|juliet|kilo|lima|mike|november|oscar|papa"),
    },
    CodegenCase {
        name: "unicode-class",
        about: "a Unicode class, which bakes code-point ranges into the output",
        input: CodegenInput::Regex(r"\p{Greek}+\p{Lu}\p{Nd}{2,4}"),
    },
    // Deep nesting, which is the shape that makes any per-node full-subtree walk
    // in the analysis passes degenerate toward quadratic. Nothing else in this
    // list nests more than three deep, so without it the superlinear term is
    // unmeasurable rather than absent.
    CodegenCase {
        name: "deep-nest",
        about: "twelve levels of nested general loops, to expose per-node subtree walks",
        input: CodegenInput::Regex(r"(?:(?:(?:(?:(?:(?:(?:(?:(?:(?:(?:(?:a|bc)*d)*e)*f)*g)*h)*i)*j)*k)*l)*m)*n)*"),
    },
    CodegenCase {
        name: "nested-groups",
        about: "nested captures and alternation",
        input: CodegenInput::Regex(r"^((\w+)(?:\.(\w+))*)(?:\[(\d+)\])?(?:\s*=\s*(.*))?$"),
    },
    CodegenCase {
        name: "class-heavy",
        about: "several distinct character classes in sequence",
        input: CodegenInput::Regex(r"[A-Fa-f0-9]{2}[:-][A-Fa-f0-9]{2}[:-][A-Fa-f0-9]{2}[^\s;,]{0,20}"),
    },
    CodegenCase {
        name: "url",
        about: "optional groups and nested alternation",
        input: CodegenInput::Regex(r"^(https?|ftp)://([^/\s:]+)(?::(\d+))?(/[^\s?#]*)?(?:\?([^\s#]*))?(?:#(\S*))?$"),
    },
    CodegenCase {
        name: "set-pure-32",
        about: "32 pure literals sharing one set prefilter",
        input: CodegenInput::Set(SetRegime::PureLiteral),
    },
    CodegenCase {
        name: "set-literal-poor-32",
        about: "32 members without a useful required literal",
        input: CodegenInput::Set(SetRegime::LiteralPoor),
    },
    CodegenCase {
        name: "set-mixed-16",
        about: "a set alternating pure literals and literal-poor members",
        input: CodegenInput::Set(SetRegime::Mixed),
    },
    CodegenCase {
        name: "set-wide-160",
        about: "more than 128 pure members, crossing the inline bitset boundary",
        input: CodegenInput::Set(SetRegime::Wide),
    },
    CodegenCase {
        name: "set-routes-8",
        about: "the representative request-routing set from the customer suite",
        input: CodegenInput::Set(SetRegime::Routes),
    },
];

/// Growth beyond this is a change worth explaining in a commit message.
///
/// Not zero, because the generated code embeds names and the odd formatting
/// choice that a refactor can legitimately perturb; not large, because the whole
/// point is to notice size creep before it reaches a user's build.
const TOLERANCE_PCT: f64 = 2.0;

// Paths are written out in full because this file is `include!`d into modules
// that already import `std::path`, and a duplicate `use` of the same name in one
// scope does not compile.
fn baseline_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("benches/codegen_size_baseline.txt")
}

/// One `name\tbytes` baseline line, or `None` if it is blank, a comment, or
/// malformed. Callers decide whether a malformed line is fatal: the benchmark
/// regenerates the file and so must tolerate a broken one, while the test gates
/// on it and so does not.
fn parse_baseline_line(line: &str) -> Option<(String, usize)> {
    if line.starts_with('#') || line.trim().is_empty() {
        return None;
    }
    let (name, bytes) = line.split_once('\t')?;
    Some((name.to_owned(), bytes.trim().parse().ok()?))
}
