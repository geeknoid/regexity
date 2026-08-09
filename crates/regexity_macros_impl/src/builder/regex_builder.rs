use proc_macro2::TokenStream;
use quote::quote;

use std::cell::OnceCell;
use std::rc::Rc;

use crate::ast::{INFINITE, Node};
use crate::backend_programs::{BackendPrograms, CompiledArtifacts};
use crate::builder::builder_options::BuilderOptions;
use crate::builder::compile_error::CompileError;
use crate::builder::regex_options::RegexOptions;
use crate::dialect::Dialect;
use crate::dir::Dir;
use crate::emit::{
    BackendDecline, CodegenFacts, CpsWorkBound, EmitContext, PatternFacts, PlanBackend, PushBounds,
    RequiredFacts, SemanticProfile, dfa_beats_the_alternative, emit_regex_facts,
    emit_regex_reporting, requires_runtime_budget,
};
use crate::fast_hash::FastHashMap;
use crate::{dfa, parser, reduce};

#[cfg(test)]
pub(crate) mod native_tests {
    use std::fmt::Write as _;
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::RegexBuilder;
    use crate::{PlanBackend, dialect::Dialect};

    struct Scratch(PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).expect("remove native test files");
        }
    }

    fn runtime() -> PathBuf {
        let executable = std::env::current_exe().expect("compiler test executable");
        let deps = executable.parent().expect("test dependency directory");
        let hash = executable
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap()
            .rsplit_once('-')
            .unwrap()
            .1;
        let fingerprints = deps.parent().unwrap().join(".fingerprint");
        let metadata: serde_json::Value = serde_json::from_slice(
            &fs::read(fingerprints.join(format!(
                "regexity_macros_impl-{hash}/test-lib-regexity_macros_impl.json"
            )))
            .expect("compiler test metadata"),
        )
        .expect("Cargo metadata JSON");
        let dependency = metadata["deps"]
            .as_array()
            .unwrap()
            .iter()
            .find(|record| record[1].as_str() == Some("regexity"))
            .expect("compiler test runtime dependency");
        let expected = format!("{:016x}", dependency[3].as_u64().unwrap().swap_bytes());
        let mut libraries = Vec::new();
        for entry in fs::read_dir(fingerprints).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name();
            let Some(hash) = name
                .to_str()
                .and_then(|name| name.strip_prefix("regexity-"))
            else {
                continue;
            };
            let fingerprint = entry.path().join("lib-regexity");
            let actual = match fs::read_to_string(&fingerprint) {
                Ok(actual) => actual,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => panic!("read {}: {error}", fingerprint.display()),
            };
            let library = deps.join(format!("libregexity-{hash}.rlib"));
            if actual.trim() == expected && library.is_file() {
                libraries.push(library);
            }
        }
        assert_eq!(
            libraries.len(),
            1,
            "Cargo-bound native test runtime: {libraries:?}"
        );
        libraries.remove(0)
    }

    impl RegexBuilder {
        pub(crate) fn assert_native(&self, assertions: &str) {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let scratch = Scratch(std::env::temp_dir().join(format!(
                "regexity-native-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed),
            )));
            fs::create_dir(&scratch.0).expect("create native test directory");
            let source = scratch.0.join("main.rs");
            let executable = scratch.0.join("native");
            let tokens = self.build().expect("native test code generation");
            fs::write(&source, format!(
                "{tokens}\nuse regexity::Regex as _;\nuse {} as NativeMatcher;\nfn main() {{ {assertions} }}",
                self.type_name,
            )).expect("write native test program");
            let library = runtime();
            let compiled = Command::new("rustc")
                .arg("--edition=2024")
                .args(["-C", "opt-level=0", "-C", "debuginfo=0", "-A", "warnings"])
                .arg("--extern")
                .arg(format!("regexity={}", library.display()))
                .arg("-L")
                .arg(format!(
                    "dependency={}",
                    library.parent().unwrap().display()
                ))
                .arg(&source)
                .arg("-o")
                .arg(&executable)
                .output()
                .expect("compile generated native test");
            assert!(
                compiled.status.success(),
                "native compilation: {}",
                String::from_utf8_lossy(&compiled.stderr)
            );
            let output = Command::new(&executable)
                .output()
                .expect("run generated native test");
            assert!(
                output.status.success(),
                "native assertions for {:?}: {}",
                self.pattern,
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }

    pub(crate) fn assert_parity(pattern: &str, haystacks: &[&str], backend: PlanBackend) {
        let oracle = regex::Regex::new(pattern).expect("oracle pattern");
        let mut assertions = String::new();
        for &text in haystacks {
            let spans: Vec<_> = oracle
                .find_iter(text)
                .map(|m| (m.start(), m.end()))
                .collect();
            writeln!(assertions, "assert_eq!(NativeMatcher.find_iter({text:?}).map(|m| (m.start(), m.end())).collect::<Vec<_>>(), vec!{spans:?});").unwrap();
            writeln!(
                assertions,
                "assert_eq!(NativeMatcher.count({text:?}), {});",
                spans.len()
            )
            .unwrap();
            for at in (0..=text.len()).filter(|&at| text.is_char_boundary(at)) {
                let expected = oracle.find_at(text, at).map(|m| (m.start(), m.end()));
                let groups: Option<Vec<_>> = oracle.captures_at(text, at).map(|caps| {
                    (0..caps.len())
                        .map(|g| caps.get(g).map(|m| (m.start(), m.end())))
                        .collect()
                });
                writeln!(assertions, "assert_eq!(NativeMatcher.find_at({text:?}, {at}).map(|m| (m.start(), m.end())), {expected:?});").unwrap();
                let groups = groups.map_or_else(
                    || "None".to_owned(),
                    |groups| format!("Some(vec!{groups:?})"),
                );
                writeln!(assertions, "assert_eq!(NativeMatcher.captures_at({text:?}, {at}).map(|caps| (0..caps.len()).map(|g| caps.get(g).map(|m| (m.start(), m.end()))).collect::<Vec<_>>()), {groups});").unwrap();
            }
        }
        RegexBuilder::new("NativeProbe", pattern)
            .dialect(Dialect::Rust)
            .force_backend(backend)
            .assert_native(&assertions);
    }
}

/// Builder that compiles a single static regex pattern into Rust source for a
/// dedicated matcher type.
///
/// Configure the type name, pattern, and options, then call [`build`](Self::build)
/// to run the full pipeline (parse → reduce/optimize → emit). The returned token
/// push defines a matcher type named after the builder. Intended for use from a
/// `build.rs` (write the tokens to a file and `include!` them).
///
/// ```
/// # fn main() -> Result<(), regexity_macros_impl::CompileError> {
/// use regexity_macros_impl::RegexBuilder;
///
/// let tokens = RegexBuilder::new("Ident", r"[A-Za-z_][A-Za-z0-9_]*").build()?;
/// // write `tokens` to `$OUT_DIR/generated.rs`, then `include!` it.
/// assert!(tokens.to_string().contains("struct Ident"));
/// # Ok(())
/// # }
/// ```
///
/// The setters chain, and each one either narrows what the pattern may contain
/// or changes the shape of the generated type:
///
/// ```
/// # fn main() -> Result<(), regexity_macros_impl::CompileError> {
/// use regexity_macros_impl::RegexBuilder;
/// use regexity_macros_impl::dialect::Dialect;
/// use regexity_macros_impl::proc_macro2::TokenStream;
///
/// let tokens = RegexBuilder::new("Tag", r"<(\w{1,32})>")
///     .case_insensitive(true)
///     .dialect(Dialect::JavaScript)
///     .visibility("pub(crate)".parse::<TokenStream>().unwrap())
///     .push(true)
///     .build()?;
///
/// let source = tokens.to_string();
/// assert!(source.contains("pub (crate) struct Tag"));
/// # Ok(())
/// # }
/// ```
///
/// Misconfiguration is reported by [`build`](Self::build), never by a setter, so
/// there is exactly one place to handle it:
///
/// ```
/// use regexity_macros_impl::RegexBuilder;
///
/// // `push` needs a statically bounded match width; `+` is unbounded.
/// let err = RegexBuilder::new("Loose", r"a+").push(true).build().unwrap_err();
/// assert!(err.to_string().contains("statically-bounded"));
/// ```
#[derive(Clone, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a builder of independent on/off switches is the shape the lint exempts by intent"
)]
pub struct RegexBuilder {
    type_name: String,
    pattern: String,
    visibility: TokenStream,
    attributes: TokenStream,
    runtime_path: TokenStream,
    opts: BuilderOptions,
    reduce: bool,
    heuristics: bool,
    push: bool,
    dfa: bool,
    forced_backend: Option<PlanBackend>,
    forced_operation: Option<(crate::emit::RegexOperation, PlanBackend)>,
}

/// One member of a batch, analyzed but not yet lowered.
///
/// The output of [`RegexBuilder::analyze`]: a parsed, reduced and fully
/// analyzed expression together with the context that will emit it. Holding
/// this is what lets a batch see every member's selected plan before the first
/// one turns into tokens.
pub(crate) struct AnalyzedMember {
    /// Everything the emitter needs, including the selected DFA tables.
    pub(crate) ctx: EmitContext,
    /// The reduced tree the emitter walks.
    pub(crate) root: Node,
}

#[derive(PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the exact compilation key retains independent builder switches"
)]
struct CompilationKey {
    options: RegexOptions,
    dialect: Dialect,
    terminator: u8,
    reduce: bool,
    heuristics: bool,
    push: bool,
    dfa: bool,
    forced_backend: Option<PlanBackend>,
    forced_operation: Option<(crate::emit::RegexOperation, PlanBackend)>,
}

#[derive(Default)]
pub(crate) struct BatchCompilationCache {
    entries: FastHashMap<String, Vec<(CompilationKey, Rc<CompiledArtifacts>)>>,
}

impl BatchCompilationCache {
    pub(crate) fn analyze(
        &mut self,
        builder: &RegexBuilder,
    ) -> Result<AnalyzedMember, CompileError> {
        let key = CompilationKey {
            options: builder.opts.resolved(),
            dialect: builder.opts.profile().dialect,
            terminator: builder.opts.line_terminator(),
            reduce: builder.reduce,
            heuristics: builder.heuristics,
            push: builder.push,
            dfa: builder.dfa,
            forced_backend: builder.forced_backend,
            forced_operation: builder.forced_operation,
        };
        let entries = self.entries.entry(builder.pattern.clone()).or_default();
        let artifacts =
            if let Some((_, artifacts)) = entries.iter().find(|(existing, _)| existing == &key) {
                Rc::clone(artifacts)
            } else {
                let artifacts = Rc::new(CompiledArtifacts::default());
                entries.push((key, Rc::clone(&artifacts)));
                artifacts
            };
        builder.analyze_with_artifacts(artifacts)
    }
}

#[cfg(test)]
mod artifact_cache_tests {
    use super::*;

    #[test]
    fn unicode_pair_reuse_preserves_forward_reverse_encoding_and_byte_mode() {
        use crate::dfa::ReverseEngine;
        use crate::dfa_search::{DfaOutcome, DfaTables, find_end, find_start};

        fn tables(dfa: &crate::dfa::Dfa, quit_non_ascii: bool) -> DfaTables<'_> {
            DfaTables {
                byte_classes: &dfa.byte_classes,
                class_count: dfa.class_count,
                trans: &dfa.trans,
                eoi_match: &dfa.eoi_match,
                starts: &dfa.starts,
                quit_non_ascii,
                premultiplied: false,
                row_shift: 0,
                ordinary_limit: 0,
            }
        }

        let mut cache = BatchCompilationCache::default();
        let builder = RegexBuilder::new("Unicode", r"\xE9[\xE4a]z\z")
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa);
        let unicode = cache.analyze(&builder).unwrap();
        let duplicate = cache.analyze(&builder).unwrap();
        let bytes = cache.analyze(&builder.clone().bytes(true)).unwrap();
        assert!(Rc::ptr_eq(
            unicode.ctx.dfa.as_ref().unwrap(),
            duplicate.ctx.dfa.as_ref().unwrap(),
        ));
        assert!(!Rc::ptr_eq(
            unicode.ctx.dfa.as_ref().unwrap(),
            bytes.ctx.dfa.as_ref().unwrap(),
        ));

        for (member, haystack, start) in [
            (&duplicate, "xéäz".as_bytes(), 1),
            (&duplicate, "中éaz".as_bytes(), 3),
            (&bytes, b"x\xE9az".as_slice(), 1),
        ] {
            // No table argument: the reverse request must obtain the complete
            // cached pair rather than reuse a caller-supplied table.
            let plan = member.ctx.programs.reverse(None).unwrap();
            let ReverseEngine::Dfa(compiled) = &plan.engine else {
                panic!("a small end-anchored pattern must retain its eager pair");
            };
            assert_eq!(compiled.as_ref(), member.ctx.dfa.as_deref().unwrap());
            let end = match find_end(
                &tables(&compiled.forward, compiled.quit_non_ascii),
                haystack,
                0,
                compiled.terminator,
            ) {
                DfaOutcome::Found(end) => end,
                other => panic!("forward UTF-8/byte encoding lost the match: {other:?}"),
            };
            assert_eq!(end, haystack.len());
            assert_eq!(
                find_start(
                    &tables(&compiled.reverse, compiled.quit_non_ascii),
                    haystack,
                    end,
                    0,
                    compiled.terminator
                ),
                DfaOutcome::Found(start),
            );
        }
        let compiled = unicode.ctx.dfa.as_deref().unwrap();
        let tables = DfaTables {
            byte_classes: &compiled.forward.byte_classes,
            class_count: compiled.forward.class_count,
            trans: &compiled.forward.trans,
            eoi_match: &compiled.forward.eoi_match,
            starts: &compiled.forward.starts,
            quit_non_ascii: compiled.quit_non_ascii,
            premultiplied: false,
            row_shift: 0,
            ordinary_limit: 0,
        };
        assert_eq!(
            find_end(&tables, b"x\xE9az", 0, compiled.terminator),
            DfaOutcome::NoMatch,
        );
    }

    #[test]
    fn duplicate_members_share_payloads_without_sharing_demands() {
        let mut cache = BatchCompilationCache::default();
        let builder = RegexBuilder::new("First", r"ab[cd]")
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa);
        let first = cache.analyze(&builder).unwrap();
        let mut sibling = builder.clone();
        sibling.type_name = "Second".to_owned();
        let second = cache.analyze(&sibling).unwrap();
        assert!(Rc::ptr_eq(
            first.ctx.dfa.as_ref().unwrap(),
            second.ctx.dfa.as_ref().unwrap()
        ));
        let eager = first.ctx.dfa.as_deref().unwrap();
        assert!(std::ptr::eq(
            eager,
            first.ctx.programs.operation_dfa().unwrap()
        ));
        assert!(first.ctx.programs.peek_nfa().is_none());
        assert!(second.ctx.programs.peek_nfa().is_none());
        let first_nfa = first.ctx.programs.nfa().unwrap();
        assert!(second.ctx.programs.peek_nfa().is_none());
        let second_nfa = second.ctx.programs.nfa().unwrap();
        assert!(std::ptr::eq(first_nfa, second_nfa));
        assert!(!Rc::ptr_eq(&first.ctx.programs, &second.ctx.programs));
    }

    #[test]
    fn compilation_keys_separate_flags_and_preserve_declines() {
        let mut cache = BatchCompilationCache::default();
        let builder = RegexBuilder::new("First", r"ab[cd]")
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Dfa);
        let first = cache.analyze(&builder).unwrap();
        let insensitive = cache
            .analyze(&builder.clone().case_insensitive(true))
            .unwrap();
        assert!(!Rc::ptr_eq(
            first.ctx.dfa.as_ref().unwrap(),
            insensitive.ctx.dfa.as_ref().unwrap()
        ));
        let bytes = cache.analyze(&builder.clone().bytes(true)).unwrap();
        assert!(!Rc::ptr_eq(
            first.ctx.dfa.as_ref().unwrap(),
            bytes.ctx.dfa.as_ref().unwrap()
        ));
        let declined = RegexBuilder::new("Declined", r"abc\Z")
            .dialect(Dialect::Pcre)
            .force_backend(PlanBackend::Dfa);
        let first = cache.analyze(&declined).unwrap();
        let second = cache.analyze(&declined).unwrap();
        assert!(first.ctx.dfa.is_none());
        assert_eq!(first.ctx.dfa_decline, second.ctx.dfa_decline);
        assert!(first.ctx.programs.operation_dfa().is_none());
        assert!(second.ctx.programs.operation_dfa().is_none());
    }
}

impl RegexBuilder {
    /// The name of the matcher type this builder generates.
    pub(crate) fn type_name(&self) -> &str {
        &self.type_name
    }

    /// Start a builder for a matcher named `type_name` matching `pattern`. The
    /// generated type is `pub` and references the runtime as `::regexity` by default.
    pub fn new(type_name: impl Into<String>, pattern: impl Into<String>) -> Self {
        Self {
            type_name: type_name.into(),
            pattern: pattern.into(),
            visibility: quote! { pub },
            attributes: TokenStream::new(),
            runtime_path: quote! { ::regexity },
            opts: BuilderOptions::default(),
            reduce: true,
            heuristics: true,
            push: false,
            dfa: true,
            forced_backend: None,
            forced_operation: None,
        }
    }

    /// Also generate a companion push matcher, `<TypeName>Push` (default
    /// `false`).
    ///
    /// The companion implements [`Push`], which takes blocks of input through
    /// `push` and reports matches at absolute offsets, holding an inline window
    /// sized from the pattern. Sans-io: it does no reading and allocates
    /// nothing.
    ///
    /// Sizing that window means knowing how much already-pushed input to keep so
    /// that a match spanning a block boundary is not lost. That bound is the
    /// pattern's maximum match width plus its maximum lookbehind width, so a
    /// pattern whose width is not statically known **fails to compile** under
    /// this flag rather than matching approximately: `\d{3}-\d{4}` is accepted,
    /// `.*` and `\w+` are not.
    ///
    /// The rejected alternative was capping unbounded quantifiers at a
    /// caller-supplied window. That applies to every pattern, but a run longer
    /// than the window stops matching, so the push and non-push matchers
    /// disagree on the same input with no way for the caller to notice. Refusing
    /// to compile is the same trade [`Self::dialect`] makes.
    ///
    /// [`Push`]: https://docs.rs/regexity/latest/regexity/trait.Push.html
    #[must_use]
    pub fn push(mut self, yes: bool) -> Self {
        self.push = yes;
        self
    }

    /// Whether to run the AST reduction pass before emitting (default `true`).
    ///
    /// Reduction merges alternation branches into character classes, factors
    /// common prefixes, collapses quantifiers, and makes loops atomic where it
    /// can prove doing so is unobservable. It is purely an optimization: a
    /// matcher built with it disabled must agree with one built with it enabled
    /// on every haystack, for spans and captures alike.
    ///
    /// That equivalence is the reason this switch is public. Several of the
    /// rewrites are only sound under a hand-written side condition, and a bug in
    /// one of those gates enables an unsound rewrite silently rather than
    /// failing. Building both ways and comparing turns that into a test --
    /// `reduce_parity` in `regexity_fuzz_tests` does exactly this over the whole
    /// generated pattern pool.
    ///
    /// There is no reason to disable it in production code; the unreduced
    /// matcher is slower and no more correct.
    #[must_use]
    pub fn reduce(mut self, yes: bool) -> Self {
        self.reduce = yes;
        self
    }

    /// Whether to let the emit stage choose search heuristics (default `true`).
    ///
    /// Where [`Self::reduce`] optimizes the AST, this optimizes the *search*:
    /// leading-literal and multi-literal prefilters, the reverse inner-literal
    /// walk, the trailing class-pair anchor, the start-position analysis, and the
    /// fusion of a leading class run into the entry point. Disabled, optional
    /// candidate skipping and backend selection are disabled. Automatic
    /// selection still applies the mandatory bounded-work floor: it uses the
    /// straight-line CPS engine when its work bound permits it, and otherwise
    /// lowers through the bounded Pike-VM floor. Explicit backend forcing is a
    /// separate testing seam; see [`Self::force_backend`].
    ///
    /// Like reduction, this is purely an optimization: a matcher built with it
    /// disabled must agree with one built with it enabled on every haystack, for
    /// spans and captures alike. And for the same reason, that equivalence is
    /// worth being able to test. These heuristics carry real semantics -- a
    /// prefilter decides which positions are *skipped*, so one that skips too
    /// much is a silent wrong answer rather than a crash, and each is guarded by
    /// a hand-written side condition. Building both ways and comparing turns that
    /// into a test: `heuristic_parity` in `regexity_fuzz_tests` does exactly this over
    /// the whole generated pattern pool.
    ///
    /// There is no reason to disable it in production code; the resulting matcher
    /// is dramatically slower and no more correct.
    #[must_use]
    pub fn heuristics(mut self, yes: bool) -> Self {
        self.heuristics = yes;
        self
    }

    /// Set the visibility of the generated type (default `pub`), e.g.
    /// `quote! { pub(crate) }`.
    ///
    /// ```
    /// # fn main() -> Result<(), regexity_macros_impl::CompileError> {
    /// use regexity_macros_impl::RegexBuilder;
    /// use regexity_macros_impl::proc_macro2::TokenStream;
    ///
    /// let tokens = RegexBuilder::new("Ident", r"\w{1,32}")
    ///     .visibility(TokenStream::new()) // empty: private to the module
    ///     .build()?;
    /// assert!(tokens.to_string().contains("struct Ident"));
    /// assert!(!tokens.to_string().contains("pub struct Ident"));
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn visibility(mut self, visibility: TokenStream) -> Self {
        self.visibility = visibility;
        self
    }

    /// Set outer attributes to place on the generated type (default none), e.g.
    /// `quote! { #[derive(Clone)] }`.
    ///
    /// The tokens are emitted verbatim immediately before the type, so anything
    /// valid on a unit struct is accepted and anything else is a compile error
    /// at the generated item rather than here.
    ///
    /// ```
    /// # fn main() -> Result<(), regexity_macros_impl::CompileError> {
    /// use regexity_macros_impl::RegexBuilder;
    /// use regexity_macros_impl::proc_macro2::TokenStream;
    ///
    /// let attrs = "#[allow(dead_code)]".parse::<TokenStream>().unwrap();
    /// let tokens = RegexBuilder::new("Ident", r"\w{1,32}")
    ///     .attributes(attrs)
    ///     .build()?;
    /// assert!(tokens.to_string().contains("dead_code"));
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn attributes(mut self, attributes: TokenStream) -> Self {
        self.attributes = attributes;
        self
    }

    /// Set the path the generated code uses to reach the runtime (default
    /// `::regexity`). Only needed when the runtime crate is renamed or re-exported.
    ///
    /// ```
    /// # fn main() -> Result<(), regexity_macros_impl::CompileError> {
    /// use regexity_macros_impl::RegexBuilder;
    /// use regexity_macros_impl::proc_macro2::TokenStream;
    ///
    /// let path = "::my_crate::re".parse::<TokenStream>().unwrap();
    /// let tokens = RegexBuilder::new("Ident", r"\w{1,32}")
    ///     .runtime_path(path)
    ///     .build()?;
    /// let source = tokens.to_string();
    /// assert!(source.contains(":: my_crate :: re"));
    /// assert!(!source.contains(":: regexity"));
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn runtime_path(mut self, runtime_path: TokenStream) -> Self {
        self.runtime_path = runtime_path;
        self
    }

    /// Case-insensitive matching (`i`).
    #[must_use]
    pub fn case_insensitive(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::IGNORE_CASE, yes);
        self
    }

    /// `^` and `$` match at line boundaries (`m`).
    #[must_use]
    pub fn multi_line(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::MULTILINE, yes);
        self
    }

    /// `.` matches any character including `\n` (`s`).
    #[must_use]
    pub fn dot_matches_new_line(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::SINGLELINE, yes);
        self
    }

    /// Ignore unescaped whitespace and allow `#` comments in the pattern (`x`).
    #[must_use]
    pub fn ignore_whitespace(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::IGNORE_PATTERN_WHITESPACE, yes);
        self
    }

    /// Match from right to left.
    #[must_use]
    pub fn right_to_left(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::RIGHT_TO_LEFT, yes);
        self
    }

    /// Use ECMAScript-compliant behavior for `\w`, `\d`, `\s`, and word boundaries.
    ///
    /// # Deprecated
    ///
    /// [`Dialect::JavaScript`] subsumes this flag and models the rest of the
    /// dialect too, so prefer `.dialect(Dialect::JavaScript)`.
    ///
    /// The two are **not** interchangeable: the dialect additionally rejects
    /// `\A`, `\z` and `\Z`, because JavaScript has no such anchors. If a pattern
    /// needs those *and* ASCII word semantics, use
    /// `.dialect(Dialect::Rust).unicode(false)`.
    #[must_use]
    #[deprecated(
        since = "0.1.0",
        note = "use `.dialect(Dialect::JavaScript)` instead. Note that the dialect is stricter: it also rejects `\\A`, `\\z` and `\\Z`, which JavaScript does not have. To keep those anchors, use `.dialect(Dialect::Rust).unicode(false)`."
    )]
    pub fn ecma_script(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::ECMA_SCRIPT, yes);
        self
    }

    /// Swap the meaning of greedy and lazy quantifiers (`(?U)`): `a+` becomes lazy
    /// and `a+?` becomes greedy.
    #[must_use]
    pub fn swap_greed(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::SWAP_GREED, yes);
        self
    }

    /// Treat CRLF (`\r\n`) as a line terminator: in multi-line mode `^`/`$` match at
    /// `\r\n` boundaries (never between the `\r` and `\n`), and `.` (without
    /// dot-matches-new-line) matches neither `\r` nor `\n`.
    #[must_use]
    pub fn crlf(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::CRLF, yes);
        self
    }

    /// Enable or disable Unicode mode (default enabled). When disabled, `\w`/`\d`/
    /// `\s`/`\b` use ASCII definitions, case-insensitivity is ASCII-only, and
    /// `\p{...}` is rejected.
    #[must_use]
    pub fn unicode(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::NON_UNICODE, !yes);
        self
    }

    /// Parse octal escapes (`\141` == `a`). When enabled, `\1`..`\7` that do not
    /// name an existing capture group are read as octal (up to three octal digits);
    /// references to existing groups remain backreferences.
    #[must_use]
    pub fn octal(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::OCTAL, yes);
        self
    }

    /// Match `&[u8]` haystacks instead of `&str`, so the matcher can search data
    /// that is not valid UTF-8. The generated type implements
    /// [`bytes::Regex`](../regexity/bytes/trait.Regex.html) rather than `Regex`.
    ///
    /// This forces Unicode mode off, because a byte haystack has no code points
    /// to test: the matcher reads one byte at a time, `.` matches any byte,
    /// `\w`/`\d`/`\s`/`\b` take their ASCII definitions, and `(?i)` folds ASCII
    /// only. `\p{...}` and non-ASCII characters inside a character class are
    /// rejected; a non-ASCII character elsewhere in the pattern matches the bytes
    /// of its UTF-8 encoding, and `\xNN` matches the single byte `NN`.
    #[must_use]
    pub fn bytes(mut self, yes: bool) -> Self {
        self.opts.set(RegexOptions::BYTES, yes);
        self
    }

    /// Set the byte that terminates a line for `^`/`$`/`.` (default `b'\n'`). Must
    /// be ASCII (`< 0x80`); the matcher operates on UTF-8 `&str`, so a non-ASCII
    /// byte could never appear on a char boundary. Has no effect in `crlf` mode,
    /// which treats `\r\n` as the terminator.
    ///
    /// # Panics
    ///
    /// A non-ASCII byte is reported by [`build`](Self::build) rather than here,
    /// so that every way of misconfiguring the builder surfaces through the same
    /// `Result`.
    ///
    /// ```
    /// use regexity_macros_impl::RegexBuilder;
    ///
    /// assert!(
    ///     RegexBuilder::new("Line", r"^\w{1,32}$")
    ///         .multi_line(true)
    ///         .line_terminator(b'\0')
    ///         .build()
    ///         .is_ok()
    /// );
    ///
    /// // Non-ASCII is refused, but by `build`, not by this setter.
    /// assert!(
    ///     RegexBuilder::new("Line", r"^\w{1,32}$")
    ///         .line_terminator(0x80)
    ///         .build()
    ///         .is_err()
    /// );
    /// ```
    #[must_use]
    pub fn line_terminator(mut self, byte: u8) -> Self {
        self.opts.set_line_terminator(byte);
        self
    }

    /// Select the regex dialect the pattern is written in (default
    /// [`Dialect::Rust`]).
    ///
    /// This decides which constructs exist at all — the default rejects
    /// backreferences, lookaround, atomic groups, possessive quantifiers and
    /// conditionals — as well as the meaning of `$` and `\w`.
    ///
    /// Individual option setters win over the dialect no matter which order
    /// they are called in, so `.dialect(Dialect::JavaScript).unicode(true)` and
    /// `.unicode(true).dialect(Dialect::JavaScript)` behave identically.
    ///
    /// ```
    /// use regexity_macros_impl::RegexBuilder;
    /// use regexity_macros_impl::dialect::Dialect;
    ///
    /// // Lookahead does not exist in the default Rust dialect...
    /// assert!(RegexBuilder::new("Pw", r"(?=.{0,8}\d)\w{1,16}").build().is_err());
    ///
    /// // ...but it does in the .NET one.
    /// assert!(
    ///     RegexBuilder::new("Pw", r"(?=.{0,8}\d)\w{1,16}")
    ///         .dialect(Dialect::DotNet)
    ///         .build()
    ///         .is_ok()
    /// );
    /// ```
    #[must_use]
    pub fn dialect(mut self, dialect: Dialect) -> Self {
        self.opts.set_dialect(dialect);
        self
    }

    /// Reject options this builder cannot honour, on top of the dialect's own.
    fn check_options(&self, options: RegexOptions) -> Result<(), CompileError> {
        crate::builder::builder_options::validate_type_name(&self.type_name)?;
        crate::builder::builder_options::validate_runtime_path(&self.runtime_path)?;
        self.opts.check(options)?;
        if options.contains(RegexOptions::RIGHT_TO_LEFT) && self.push {
            return Err(CompileError::options(
                "`right_to_left` and `push` conflict: a right-to-left matcher \
                 searches backwards from the end of the haystack, which is not \
                 known until the last block has been pushed"
                    .to_string(),
            ));
        }
        Ok(())
    }

    /// Compile the configured pattern, returning the generated matcher source.
    ///
    /// # Errors
    ///
    /// Returns [`CompileErrorKind::Options`] if the builder was configured with
    /// options the selected dialect does not offer, or with a non-ASCII line
    /// terminator; and [`CompileErrorKind::Parse`] if the pattern is not valid
    /// syntax for that dialect. Emission itself cannot fail: every pattern the
    /// parser accepts has a matcher.
    ///
    /// [`CompileErrorKind::Options`]: crate::CompileErrorKind::Options
    /// [`CompileErrorKind::Parse`]: crate::CompileErrorKind::Parse
    pub fn build(&self) -> Result<TokenStream, CompileError> {
        self.build_reporting().map(|(tokens, _)| tokens)
    }

    /// Compile the pattern and report which codegen decisions the emitter took,
    /// discarding the generated tokens.
    ///
    /// The optimisation passes pick between search strategies whose *answers*
    /// are identical and whose costs are not, so no behavioural test can tell
    /// which one a pattern took. A regression test that exists to pin a strategy
    /// therefore reaches it by guessing a pattern shape, and stays green when a
    /// threshold moves and the pattern quietly compiles down some other path --
    /// still correct, by a route the test was not written for. This turns the
    /// guess into an assertion.
    ///
    /// The facts are reported by the sites that make the choices, so they cannot
    /// disagree with the code that was emitted.
    ///
    /// # Errors
    ///
    /// The same errors [`Self::build`] returns, for the same reasons.
    pub fn codegen_facts(&self) -> Result<CodegenFacts, CompileError> {
        let analyzed = self.analyze()?;
        Ok(emit_regex_facts(&analyzed.root, &analyzed.ctx))
    }

    /// Check the direction property of the atomicity passes on this pattern:
    /// run over the reversed tree for a right-to-left matcher, they must give
    /// the reverse of what they give a left-to-right one.
    ///
    /// Returns `Ok(None)` when it holds, and `Ok(Some(report))` naming both
    /// sides when it does not.
    ///
    /// This exists because the defect family that dominates this codebase --
    /// a fact computed for one direction and consumed for the other -- has no
    /// class-level detector. The defence has been one regression file per
    /// incident, so each instance has to be found in the wild first, and the fix
    /// pins the reported input rather than the property it established. See
    /// `reduce::mirror`.
    ///
    /// Hidden because it is a testing seam, not part of compiling a regex. It
    /// lives here rather than in a test because `reduce` and the AST are private
    /// to this crate, and the pattern pool worth running it over lives in
    /// `regexity_fuzz_tests`.
    ///
    /// # Errors
    ///
    /// When the pattern does not parse. The same errors [`Self::build`] returns.
    #[doc(hidden)]
    pub fn direction_property_violation(&self) -> Result<Option<String>, CompileError> {
        let options = self.opts.resolved();
        let profile = self.opts.profile();
        let parsed =
            parser::parse_with(&self.pattern, options, self.opts.line_terminator(), profile)?;
        Ok(reduce::direction_property_violation(parsed.root)
            .map(|report| format!("`{}`: {report}", self.pattern)))
    }

    /// Temporary debugging seam: the reduced AST as a `Debug` string.
    #[doc(hidden)]
    #[must_use]
    pub fn zz_reduced(&self) -> String {
        let options = self.opts.resolved();
        let profile = self.opts.profile();
        let parsed =
            parser::parse_with(&self.pattern, options, self.opts.line_terminator(), profile)
                .expect("parses");
        let reduced = reduce::reduce(
            parsed.root,
            Dir::from(options.contains(RegexOptions::RIGHT_TO_LEFT)),
        );
        format!("{reduced:#?}")
    }

    /// [`Self::build`] and [`Self::codegen_facts`] in one pass.
    ///
    /// # Errors
    ///
    /// The same errors [`Self::build`] returns, for the same reasons.
    pub fn build_reporting(&self) -> Result<(TokenStream, CodegenFacts), CompileError> {
        let analyzed = self.analyze()?;
        Ok(emit_regex_reporting(&analyzed.root, &analyzed.ctx))
    }

    /// Everything this builder decides *before* a token exists: option
    /// resolution, parsing, reduction, fact analysis, DFA construction and push
    /// bounds.
    ///
    /// Split out of [`Self::build_reporting`] so a batch can run it over every
    /// member before any member is lowered. That ordering is the whole point:
    /// a cross-expression pass can only canonicalize plans it has all of, and a
    /// rejected pattern must be reported before a sibling has emitted code that
    /// would have to be thrown away. `build_reporting` is this followed
    /// immediately by lowering, so a one-member batch and a lone `RegexBuilder`
    /// run the same analysis over the same inputs.
    ///
    /// # Errors
    ///
    /// The same errors [`Self::build`] returns, for the same reasons: emission
    /// is what cannot fail, and none of it happens here.
    pub(crate) fn analyze(&self) -> Result<AnalyzedMember, CompileError> {
        self.analyze_with_artifacts(Rc::new(CompiledArtifacts::default()))
    }

    fn analyze_with_artifacts(
        &self,
        artifacts: Rc<CompiledArtifacts>,
    ) -> Result<AnalyzedMember, CompileError> {
        let options = self.opts.resolved();
        let profile = self.opts.profile();
        self.check_options(options)?;
        let parsed =
            parser::parse_with(&self.pattern, options, self.opts.line_terminator(), profile)?;
        let bytes = options.contains(RegexOptions::BYTES);
        let parsed_root =
            (!crate::emit::simple_literal_tree(&parsed.root)).then(|| Rc::new(parsed.root.clone()));
        let reduced = if self.reduce {
            reduce::reduce(
                parsed.root,
                Dir::from(options.contains(RegexOptions::RIGHT_TO_LEFT)),
            )
        } else {
            parsed.root
        };
        let semantic_profile = SemanticProfile::new(profile, options, self.opts.line_terminator());
        let required_facts = RequiredFacts::analyze(&reduced, bytes, self.heuristics);
        let pattern_facts = if !self.push
            && let Some(literals) = required_facts.pure_literals.as_ref()
        {
            PatternFacts::pure_literal(
                literals.sequence.original.len() > 1,
                parsed_root
                    .as_deref()
                    .unwrap_or(&reduced)
                    .static_capture_count(),
            )
        } else if !self.push {
            PatternFacts::matching(parsed_root.as_deref().unwrap_or(&reduced), &reduced)
        } else {
            parsed_root.as_deref().map_or_else(
                || PatternFacts::single(&reduced, &required_facts),
                |parsed| PatternFacts::analyze(parsed, &reduced, &required_facts),
            )
        };
        let dfa_root = if matches!(reduced, Node::Nothing) {
            &reduced
        } else {
            parsed_root.as_deref().unwrap_or(&reduced)
        };
        self.refuse_unbounded_without_a_floor(
            &reduced,
            dfa_root,
            bytes,
            options.contains(RegexOptions::RIGHT_TO_LEFT),
        )?;
        // Forcing may bypass cost gates, not structural eligibility. A language-compatible
        // forced DFA therefore reaches `dfa::compile` even when a literal shortcut is cheaper.
        // Captured patterns remain excluded from this field: their forced-DFA fallback reruns
        // ordinary emission and must see the same cost-gated context as an unforced build.
        let forcing_dfa =
            matches!(self.forced_backend, Some(PlanBackend::Dfa)) && parsed.capture_count == 0;
        // Three refusals, kept apart rather than collapsed into one absent
        // table: the *mode* has no table walk at all, the *language* the
        // pattern describes is not one a table can express, and the table
        // could have run but a cheaper candidate answers the pattern. Only
        // the last is a cost judgement, and only the last is what
        // `BackendDecline::NotCompetitive` means.
        let (dfa, dfa_decline) = if let Some(refusal) = self.dfa_mode_decline(options) {
            (None, Some(refusal))
        } else if let Some(refusal) = pattern_facts.dfa_language_decline() {
            (None, Some(refusal))
        } else if !(forcing_dfa
            || (required_facts.pure_literals.is_none()
                && dfa_beats_the_alternative(dfa_root, bytes, &required_facts)))
        {
            (None, Some(BackendDecline::NotCompetitive))
        } else {
            match artifacts.eager(dfa_root, self.opts.line_terminator(), bytes) {
                Ok(compiled) => (Some(compiled), None),
                Err(refusal) => (None, Some(BackendDecline::from(refusal))),
            }
        };
        // Pike, one-pass, reverse, and lazy-DFA programs compile on first demand through
        // `backend_programs`, avoiding construction of unused matchers. They lower `dfa_root`,
        // the same pre-atomicity tree as the eager table.
        let programs = Rc::new(BackendPrograms::new(
            if matches!(reduced, Node::Nothing) {
                Rc::new(reduced.clone())
            } else {
                parsed_root.unwrap_or_else(|| Rc::new(reduced.clone()))
            },
            semantic_profile,
            self.push,
            parsed.capture_count,
            self.heuristics,
            artifacts,
        ));
        let push = self
            .push
            .then(|| push_bounds(&reduced, pattern_facts, bytes))
            .transpose()?;
        let ctx = EmitContext {
            type_name: self.type_name.clone(),
            pattern: self.pattern.clone(),
            visibility: self.visibility.clone(),
            attributes: self.attributes.clone(),
            runtime_path: crate::emit::private_runtime_path(&self.runtime_path),
            public_runtime_path: self.runtime_path.clone(),
            capture_count: parsed.capture_count,
            capture_names: parsed.capture_names,
            right_to_left: options.contains(RegexOptions::RIGHT_TO_LEFT),
            line_terminator: self.opts.line_terminator(),
            unset_backref: profile.unset_backref,
            bytes,
            heuristics: self.heuristics,
            bounded_cps_start_admission: false,
            specialized_count: true,
            semantic_profile,
            pattern_facts,
            required_facts,
            push,
            dfa,
            dfa_decline,
            dfa_floor_rescue: false,
            programs,
            forced_backend: self.forced_backend,
            internal_span_fallback: false,
            forced_operation: self.forced_operation,
            cps_bound: OnceCell::new(),
        };
        Ok(AnalyzedMember { ctx, root: reduced })
    }

    /// Refuse a pattern whose continuation-passing search has no proven work
    /// bound in a mode the bounded floor beneath it cannot be lowered into
    /// (P8/P14).
    ///
    /// `crate::emit::regex`'s `bounded_floor` is what normally makes this
    /// unreachable: a regular pattern whose CPS matcher is
    /// `CpsWorkBound::Unbounded` -- an unbounded general loop whose body can
    /// match one position in more than one way, the catastrophic-backtracking
    /// shape -- is re-lowered through the Pike-VM floor's `O(bytes × states)`
    /// walk instead of being emitted as a search a haystack can drive
    /// arbitrarily.
    ///
    /// That floor is a *forward, left-to-right* program. A right-to-left
    /// matcher would need a mirrored program walked backward from each
    /// candidate end with leftmost-first priority *and* capture slots -- a
    /// third runtime loop beside `find_span_captures` and `find_start`, since
    /// neither answers that question -- and a `push` matcher would need one
    /// that suspends and resumes mid-haystack across window refills, which
    /// nothing in the tier does. Until one of those exists, `analyze` reports
    /// `BackendDecline::RightToLeftUnsupported` (or the `push` refusal) for
    /// the tier, `bounded_floor` finds no program to lower into, and the
    /// unbounded matcher was emitted anyway.
    ///
    /// Emitting a matcher known to have no work bound is the outcome P8's
    /// acceptance forbids for a regular AST, so this refuses the
    /// configuration instead: the pattern is fine, the mode is fine, and the
    /// pair has no bounded lowering. A caller can rewrite the ambiguous loop
    /// or drop the mode, and either way learns why at build time rather than
    /// discovering it as a hang.
    ///
    /// Backend forcing cannot force a regular CPS implementation with no
    /// proven polynomial bound: that request is declined in favor of the
    /// ordinary bounded decision. It may force a proven polynomial matcher
    /// that automatic selection would replace with a per-byte bounded floor.
    /// Neither forcing nor disabling heuristics bypasses this mode refusal.
    ///
    /// Regularity is asked of `dfa::pike::compile` rather than guessed at.
    /// Non-regular syntax is handled first and always carries the runtime
    /// budget, including when static ambiguity analysis has no polynomial
    /// bound.
    fn refuse_unbounded_without_a_floor(
        &self,
        reduced: &Node,
        dfa_root: &Node,
        bytes: bool,
        right_to_left: bool,
    ) -> Result<(), CompileError> {
        // The classification is of the tree a *production* build emits, which
        // is the reduced one whether or not this build ran the reduction.
        // `reduce(false)` is a parity seam ([`Self::reduce`]): a matcher built
        // with it disabled must agree with one built with it enabled, so it
        // must not decide whether the pattern compiles at all -- and the
        // atomicity pass is exactly what turns an ambiguous unbounded loop
        // into an atomic one with a bound, so classifying the unreduced tree
        // would refuse one build of a pair the other compiles.
        let unreduced;
        let emitted = if self.reduce {
            reduced
        } else {
            unreduced = reduce::reduce(reduced.clone(), Dir::from(right_to_left));
            &unreduced
        };
        if requires_runtime_budget(emitted) {
            return Ok(());
        }
        // The ordinary forward matcher has a bounded portfolio floor, including
        // when a forced CPS request is declined. Avoid traversing an arbitrarily
        // large regular AST when this preflight cannot expose raw CPS.
        if !right_to_left && !self.push {
            return Ok(());
        }
        if !matches!(CpsWorkBound::of(emitted), CpsWorkBound::Unbounded) {
            return Ok(());
        }
        let mode = if right_to_left {
            "right-to-left"
        } else if self.push {
            "push"
        } else {
            return Ok(());
        };
        // Exactly the program `analyze` would have handed the floor for a
        // left-to-right, non-`push` build of this pattern. The Pike runtime
        // evaluates Unicode word boundaries directly, so they remain regular
        // and eligible here.
        let regular = dfa::pike::compile(dfa_root, self.opts.line_terminator(), bytes).is_ok();
        if !regular {
            return Ok(());
        }
        Err(CompileError::options(format!(
            "`{}` contains an unbounded loop whose body can match the same position in \
             more than one way, so its backtracking search has no proven work bound, and \
             the bounded automaton floor that replaces such a search is not available for \
             a {mode} matcher; rewrite the loop so its body matches each position one \
             way, or compile this pattern without the {mode} option",
            self.pattern,
        )))
    }

    /// Whether the DFA tier may claim this pattern (default `true`).
    ///
    /// Turning it off is not an optimisation switch for callers -- the tier is
    /// only ever chosen where it wins -- it is what lets a test ask which
    /// *prefilter* the backtracker would pick for a pattern the table would
    /// otherwise take. The alternative, perturbing the pattern until the tier
    /// declines it, changes the very analysis such a test is pinning: wrapping
    /// `[^a]{1,3}[0-2][a-c]` in a group hides the trailing class pair from its
    /// detector.
    ///
    /// Like every other switch here it is an optimisation only: a matcher built
    /// with it disabled must agree with one built with it enabled on every
    /// haystack.
    #[must_use]
    pub const fn dfa(mut self, on: bool) -> Self {
        self.dfa = on;
        self
    }

    /// Lower this matcher through exactly `backend`, or report why not,
    /// instead of letting cost comparison choose one (default: unset).
    ///
    /// This is the P7/T1 test-only forcing interface: the differential oracle
    /// needs to run every eligible backend against the same pattern, not only
    /// the one selection would ordinarily pick, so that an unselected
    /// candidate's semantics are exercised too and a wrong backend cannot hide
    /// behind never being chosen. It bypasses cost comparison entirely -- a
    /// structurally eligible backend is used regardless of whether it would
    /// ordinarily win -- but never bypasses a structural refusal. Forcing
    /// `Cps` suspends automatic per-byte floor substitution for a matcher with
    /// a proven polynomial work bound, even if its degree exceeds one. Such a
    /// matcher need not report a per-byte worst-case ceiling. A regular CPS
    /// matcher with no proven polynomial bound still declines with
    /// `BackendDecline::UnboundedWorstCase`, and the ordinary bounded decision
    /// is emitted instead. Forcing also retains the build-time refusal for
    /// modes that cannot lower an unbounded regular pattern through a floor.
    ///
    /// A pattern the requested backend cannot accept at all still compiles,
    /// through whatever the *unforced* decision would have produced, rather
    /// than failing the build: [`Self::codegen_facts`]'s
    /// [`CodegenFacts::backends`](crate::CodegenFacts::backends) names the
    /// decline reason, so a forcing test can assert on it directly. Only a
    /// handful of backends have their own forcing route today (`Cps`, `Dfa`,
    /// the P8 Pike-VM floor `Nfa`, the P9 `OnePass` floor, the P10 `Reverse`
    /// walk and the F2 `LazyDfa`); forcing anything else is itself reported
    /// as a decline rather than silently running the ordinary decision -- see
    /// `crate::emit::regex::emit_forced_backend` for exactly which.
    ///
    /// A *count family* -- [`PlanBackend::CountKernel`] or
    /// [`PlanBackend::Span`] -- is forced differently, because counting
    /// selects independently of the primary matcher (P11): the whole matcher
    /// still comes from the ordinary decision and only the count operation's
    /// portfolio is pinned. `CodegenFacts::operations`'s `count` record names
    /// the family that answered, or reports the forced one as declined when
    /// no family for this pattern lowers through it.
    ///
    /// Like every other switch here this is a testing seam, not a production
    /// knob: forcing changes *which engine* answers, never *what* it answers.
    #[must_use]
    pub const fn force_backend(mut self, backend: PlanBackend) -> Self {
        self.forced_backend = Some(backend);
        self
    }

    /// Pin one independently selected public operation to an eligible backend.
    ///
    /// This is the operation-scoped counterpart to [`Self::force_backend`]:
    /// it uses the ordinary P7/P11 portfolio and lowering, but selects the
    /// named member so calibration can measure complete alternatives such as
    /// DFA span search versus one-pass search or capture replay.
    #[must_use]
    pub const fn force_operation_backend(
        mut self,
        operation: crate::emit::RegexOperation,
        backend: PlanBackend,
    ) -> Self {
        self.forced_operation = Some((operation, backend));
        self
    }

    /// Why the DFA tier may not be offered this pattern *at all*, or `None`
    /// when the mode admits it.
    ///
    /// These are the things the tier has no answer for, as opposed to the
    /// things it declines. Captures are eligible: the table finds the span and
    /// the existing matcher resolves groups once inside that span. A table
    /// cannot run right to left or resume mid-match the way a push matcher must.
    /// Byte patterns use a separate one-byte class lowering rather than the
    /// text path's UTF-8 lowering.
    /// `heuristics(false)` disables this optional backend substitution, while
    /// retaining the separate mandatory bounded-work floor.
    ///
    /// Each refusal is *named* rather than reported as a bare absence,
    /// because `force_backend(Dfa)` has to say which of them applied (P7).
    fn dfa_mode_decline(&self, options: RegexOptions) -> Option<BackendDecline> {
        if !self.dfa {
            Some(BackendDecline::Other(
                "the DFA tier is disabled for this build",
            ))
        } else if !self.heuristics {
            Some(BackendDecline::HeuristicsDisabled)
        } else if self.push {
            Some(BackendDecline::Other(
                "a push matcher resumes mid-haystack, which a table walk cannot",
            ))
        } else if options.contains(RegexOptions::RIGHT_TO_LEFT) {
            Some(BackendDecline::RightToLeftUnsupported)
        } else {
            None
        }
    }
}

/// Characters of leading context to retain regardless of what the pattern asks
/// for. `\b` and multiline `^` read the character before the match, and CRLF
/// mode reads two.
const MIN_LEADING_CONTEXT: u32 = 2;

/// The window bounds for a push matcher, in bytes, or a compile error naming the
/// construct that made them unknowable.
fn push_bounds(root: &Node, facts: PatternFacts, bytes: bool) -> Result<PushBounds, CompileError> {
    // Widths are in characters; the buffer is bytes. Over-retaining costs memory,
    // under-retaining is a wrong answer, so round the conversion up.
    //
    // The multiplier is the widest character the *pattern* can match, not the
    // widest character UTF-8 has. An all-ASCII push pattern retains a quarter of
    // what a flat 4x would give it, which is a quarter of the inline window, a
    // quarter of the zeroing `Window::new` does, and a match reportable four
    // times sooner -- `Partial::decided` holds a match back until
    // `start + max_match <= len`.
    let per_char = if bytes {
        1
    } else {
        facts.reduced.max_char_bytes
    };
    let to_bytes = |chars: u32| (chars as usize).saturating_mul(per_char);

    let max_width = facts.reduced.max_chars;
    if max_width == INFINITE {
        let what = root.describe_unbounded().unwrap_or_else(|| {
            "a subexpression whose maximum width is not statically known".to_string()
        });
        return Err(CompileError::options(format!(
            "`push` requires a statically-bounded match width, but this pattern contains {what}. A push matcher sizes its window from the maximum match width, because that is how much already-pushed input it has to keep for a match spanning a block boundary. Either bound the pattern, or match it against a contiguous haystack."
        )));
    }

    let lookbehind = facts.reduced.max_lookbehind_chars;
    if lookbehind == INFINITE {
        return Err(CompileError::options(
            "`push` requires a statically-bounded lookbehind width, but this pattern contains a variable-width lookbehind. The bytes before a match have to still be in the window for the assertion to be decidable, and an unbounded lookbehind gives no bound on how many that is."
                .to_string(),
        ));
    }

    // A lookahead reads past the end of the match without consuming, so
    // `width()` does not count it -- but the window still has to be holding
    // those characters when the match is decided. Retaining only the consumed
    // width discards them, and the failure mode is a silently missed match at a
    // block boundary rather than a wrong one.
    let lookahead = facts.reduced.max_lookahead_chars;
    if lookahead == INFINITE {
        return Err(CompileError::options(
            "`push` requires a statically-bounded lookahead width, but this pattern contains an unbounded one. A lookahead reads past the end of the match, so the window has to hold those characters until the match is decided, and an unbounded lookahead gives no bound on how many that is. Give the quantifier inside the lookahead an upper bound such as `{0,64}`."
                .to_string(),
        ));
    }

    Ok(PushBounds {
        max_match_len: to_bytes(max_width.saturating_add(lookahead)),
        max_lookbehind: to_bytes(lookbehind.max(MIN_LEADING_CONTEXT)),
    })
}
