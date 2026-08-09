// The compile-time cost corpus: patterns whose codegen cost is worth tracking.
//
// Included by the paired Criterion and Gungraun compiler benchmarks, by the
// generated-size report, and by `tests/compiler_code_size.rs`.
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
// Generated size is deterministic. Build times provide context and are too noisy
// on a shared machine to gate anything.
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
// Criterion reports elapsed analysis latency and Gungraun reports deterministic
// instruction cost over this same registry. The size report measures generated
// bytes separately because neither timing metric predicts the emitted Rust size.

/// One pattern whose codegen cost is tracked.
pub struct CodegenCase {
    /// Stable id, used as the benchmark key and as the generated type name.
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

/// `RegexSet` shapes whose compiler cost is tracked.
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

    /// Builds the selected benchmark pattern or set.
    ///
    /// # Errors
    ///
    /// Returns the compiler error if the selected pattern or set cannot be compiled.
    pub fn build(
        &self,
        type_name: String,
    ) -> Result<regexity_macros_impl::proc_macro2::TokenStream, regexity_macros_impl::CompileError>
    {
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

/// Patterns covering literal alternation, repetition, Unicode, captures, and long real-world input.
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
        input: CodegenInput::Regex(
            r"^(\d{4})-(\d{2})-(\d{2})[Tt ](\d{2}):(\d{2}):(\d{2})(?:\.(\d+))?(?:[Zz]|[+-]\d{2}:\d{2})$",
        ),
    },
    CodegenCase {
        name: "ipv4",
        about: "a deep alternation of numeric ranges",
        input: CodegenInput::Regex(
            r"^(?:(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\.){3}(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)$",
        ),
    },
    CodegenCase {
        name: "apache-log",
        about: "many captures over a long structured line",
        input: CodegenInput::Regex(
            r#"^(\S+) (\S+) (\S+) \[([^\]]+)\] "(\w+) (\S+) ([^"]*)" (\d{3}) (\d+|-)$"#,
        ),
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
        input: CodegenInput::Regex(
            "alpha|bravo|charlie|delta|echo|foxtrot|golf|hotel|india|juliet|kilo|lima|mike|november|oscar|papa",
        ),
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
        input: CodegenInput::Regex(
            r"(?:(?:(?:(?:(?:(?:(?:(?:(?:(?:(?:(?:a|bc)*d)*e)*f)*g)*h)*i)*j)*k)*l)*m)*n)*",
        ),
    },
    CodegenCase {
        name: "nested-groups",
        about: "nested captures and alternation",
        input: CodegenInput::Regex(r"^((\w+)(?:\.(\w+))*)(?:\[(\d+)\])?(?:\s*=\s*(.*))?$"),
    },
    CodegenCase {
        name: "class-heavy",
        about: "several distinct character classes in sequence",
        input: CodegenInput::Regex(
            r"[A-Fa-f0-9]{2}[:-][A-Fa-f0-9]{2}[:-][A-Fa-f0-9]{2}[^\s;,]{0,20}",
        ),
    },
    CodegenCase {
        name: "url",
        about: "optional groups and nested alternation",
        input: CodegenInput::Regex(
            r"^(https?|ftp)://([^/\s:]+)(?::(\d+))?(/[^\s?#]*)?(?:\?([^\s#]*))?(?:#(\S*))?$",
        ),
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
