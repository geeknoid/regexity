//! Generates one Regexity matcher, a `regex`-crate reference matcher, a PCRE2
//! matcher, an RE2 matcher, and a [`Scenario`](../src/lib.rs)/
//! [`ComparisonScenario`](../src/lib.rs) entry pair for each of the 35 curated
//! runtime cases in `fixtures/manifest.rs`.
//!
//! This crate is the sole place that reads the checked-in corpus fixtures
//! (`fixtures/haystacks/**`, `fixtures/regexes/**`; see `PROVENANCE.md`). It
//! applies the complete transform vocabulary these workloads need: literal
//! escaping and per-line
//! `(?:a)|(?:b)|...` alternation for multi-line pattern sources, and
//! UTF-8-lossy conversion plus line-range slicing for haystacks. Nothing here
//! reaches outside the workspace: every source byte is checked in, and every
//! effective input is compiled directly into this crate's generated matchers.
//!
//! Because this crate is a `[dev-dependencies]`-only path dependency of
//! `regexity`, none of this runs for a normal `cargo build` of the published
//! crate — only `cargo test`/`cargo bench` on `regexity` pull it in.
//!
//! ## Comparison engines (PCRE2, RE2)
//!
//! For every case, `fixtures/manifest.rs` records whether PCRE2 and RE2 are
//! each expected to reproduce `expected_count` exactly (`None`) or not
//! (`Some(reason)`, a compile rejection or a genuine semantic gap, never a
//! silent omission). This build script honours that table exactly:
//!
//! - When `pcre2_unsupported` is `None`, a `pcre2_N` function is generated
//!   that lazily compiles the identical pattern with `pcre2::bytes::RegexBuilder`
//!   (`.jit(true)`, matching `unicode`/`case_insensitive`) and runs the
//!   identical [`Model`](../src/lib.rs). When `Some(reason)`, no function is
//!   generated; the case's [`EngineArm`](../src/lib.rs) is `Unsupported(reason)`.
//! - RE2 has no maintained lightweight Rust binding (see `PROVENANCE.md` and
//!   `re2_shim/re2_shim.h`), so this script also attempts to compile
//!   `re2_shim/re2_shim.cpp` against the system RE2 + Abseil C++ libraries.
//!   That attempt is allowed to fail gracefully (missing `libre2-dev`/
//!   `libabsl-dev` must not break `cargo test`/`cargo bench` for anyone
//!   without them installed): on success, `re2_N` functions are generated for
//!   every case with `re2_unsupported: None`, gated behind the `have_re2` cfg
//!   this script emits; on failure, every case's RE2 arm is `Unsupported` with
//!   the library's absence as the reason, regardless of the per-case table.
#![expect(
    clippy::unwrap_used,
    clippy::panic,
    clippy::missing_panics_doc,
    reason = "build script: a panic naming the offending case is the only report available"
)]

use std::collections::HashMap;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use regexity::RegexBuilder;

#[derive(Clone, Copy)]
enum Model {
    Count,
    CountSpans,
    CountCaptures,
    Grep,
    GrepCaptures,
}

impl Model {
    /// The `Model::*` token this case's dispatcher must be called with.
    const fn as_rust(self) -> &'static str {
        match self {
            Self::Count => "Model::Count",
            Self::CountSpans => "Model::CountSpans",
            Self::CountCaptures => "Model::CountCaptures",
            Self::Grep => "Model::Grep",
            Self::GrepCaptures => "Model::GrepCaptures",
        }
    }
}

enum Pattern {
    /// The pattern text, verbatim.
    Literal(&'static str),
    /// A path (relative to this crate) to a file holding the pattern text,
    /// trimmed of surrounding whitespace.
    FromFile(&'static str),
    /// A path to a file with one pattern per line, combined into a single
    /// `(?:line1)|(?:line2)|...` alternation; `literal` escapes each line as
    /// a literal string first.
    Alternate { path: &'static str, literal: bool },
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum Haystack {
    /// The haystack text, verbatim.
    Inline(&'static str),
    /// A path (relative to this crate) to a haystack file. `utf8_lossy`
    /// replaces invalid UTF-8 with U+FFFD;
    /// `line_start`/`line_end` slice by line, terminators included, matching
    /// `lines_with_terminator().take(end).skip(start)`.
    File {
        path: &'static str,
        utf8_lossy: bool,
        line_start: Option<usize>,
        line_end: Option<usize>,
    },
    /// `contents` repeated `n` times back to back.
    Repeat { contents: &'static str, n: usize },
}

struct CaseSpec {
    name: &'static str,
    group: &'static str,
    about: &'static str,
    model: Model,
    pattern: Pattern,
    case_insensitive: bool,
    unicode: bool,
    /// `Some(reason)` if PCRE2 cannot execute this case correctly (a compile
    /// rejection or a semantic gap versus the recorded answer); `None` if
    /// PCRE2 is expected to reproduce `expected_count` exactly.
    pcre2_unsupported: Option<&'static str>,
    /// `Some(reason)` if RE2 cannot execute this case correctly (a compile
    /// rejection or a semantic gap versus the recorded answer); `None` if RE2
    /// is expected to reproduce `expected_count` exactly.
    re2_unsupported: Option<&'static str>,
    expected_count: usize,
    haystack: Haystack,
}

include!("fixtures/manifest.rs");

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read_fixture(relative: &str) -> Vec<u8> {
    let path = crate_dir().join("fixtures").join(relative);
    fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Split on `\n` while retaining terminators, take `end`, then skip `start`.
fn slice_lines(bytes: &[u8], start: Option<usize>, end: Option<usize>) -> Vec<u8> {
    if start.is_none() && end.is_none() {
        return bytes.to_vec();
    }
    let mut lines = Vec::new();
    let mut rest = bytes;
    while !rest.is_empty() {
        if let Some(pos) = rest.iter().position(|&b| b == b'\n') {
            lines.push(&rest[..=pos]);
            rest = &rest[pos + 1..];
        } else {
            lines.push(rest);
            rest = &[];
        }
    }
    let end = end.unwrap_or(lines.len());
    let taken = lines.into_iter().take(end);
    let skipped: Vec<&[u8]> = match start {
        Some(s) => taken.skip(s).collect(),
        None => taken.collect(),
    };
    skipped.concat()
}

/// Returns the exact effective haystack bytes, guaranteed valid UTF-8 (either
/// the fixture already is, or `utf8_lossy` makes it so).
fn resolve_haystack(haystack: &Haystack) -> Vec<u8> {
    match haystack {
        Haystack::Inline(text) => text.as_bytes().to_vec(),
        Haystack::File {
            path,
            utf8_lossy,
            line_start,
            line_end,
        } => {
            let mut raw = read_fixture(path);
            if *utf8_lossy {
                raw = String::from_utf8_lossy(&raw).into_owned().into_bytes();
            }
            slice_lines(&raw, *line_start, *line_end)
        }
        Haystack::Repeat { contents, n } => contents.as_bytes().repeat(*n),
    }
}

/// Applies literal escaping and per-line alternation and returns the final
/// single-pattern expression.
fn resolve_pattern(pattern: &Pattern) -> String {
    match pattern {
        Pattern::Literal(text) => (*text).to_owned(),
        Pattern::FromFile(path) => String::from_utf8(read_fixture(path))
            .unwrap()
            .trim()
            .to_owned(),
        Pattern::Alternate { path, literal } => {
            let contents = String::from_utf8(read_fixture(path)).unwrap();
            contents
                .lines()
                .map(|line| {
                    let line = if *literal {
                        regex_lite::escape(line)
                    } else {
                        line.to_owned()
                    };
                    format!("(?:{line})")
                })
                .collect::<Vec<_>>()
                .join("|")
        }
    }
}

fn format_bytes(len: usize) -> String {
    const KB: f64 = 1024.0;
    let len_f = len as f64;
    if len_f < KB {
        format!("{len} B")
    } else if len_f < KB * KB {
        format!("{:.1} KB", len_f / KB)
    } else {
        format!("{:.1} MB", len_f / (KB * KB))
    }
}

/// Attempts to compile and link `re2_shim/re2_shim.cpp` against the system
/// RE2 + Abseil C++ libraries. Returns `true` on success.
///
/// Never panics: RE2's system C++ libraries are a genuine, and unusually
/// heavy, system requirement for a Rust dev-dependency (`libre2-dev` and
/// `libabsl-dev`, or equivalent, Debian/Ubuntu package names), and a missing
/// compiler/headers here must not break `cargo test`/`cargo bench` for the
/// entire `regexity` crate for anyone who lacks them. `RE2_INCLUDE_DIR` and
/// `RE2_LIB_DIR` are an escape hatch for non-standard installs (including
/// this crate's own CI/dev validation against extracted, non-system-wide
/// packages); a normal install needs neither; the compiler and linker find
/// standard system paths on their own.
fn try_compile_re2_shim() -> bool {
    println!("cargo:rerun-if-changed=re2_shim/re2_shim.cpp");
    println!("cargo:rerun-if-changed=re2_shim/re2_shim.h");
    println!("cargo:rerun-if-env-changed=RE2_INCLUDE_DIR");
    println!("cargo:rerun-if-env-changed=RE2_LIB_DIR");

    let mut build = cc::Build::new();
    build.cpp(true).std("c++17").file("re2_shim/re2_shim.cpp");
    if let Ok(dir) = env::var("RE2_INCLUDE_DIR") {
        build.include(dir);
    }
    if build.try_compile("regexity_bench_corpus_re2_shim").is_err() {
        println!(
            "cargo:warning=regexity_bench_corpus: RE2 comparison arm disabled (failed to compile \
re2_shim/re2_shim.cpp against the system RE2/Abseil C++ headers). Install `libre2-dev` and \
`libabsl-dev` (Debian/Ubuntu) or the equivalent for your distribution to enable it, or point \
RE2_INCLUDE_DIR/RE2_LIB_DIR at a non-standard install."
        );
        return false;
    }

    if let Ok(dir) = env::var("RE2_LIB_DIR") {
        println!("cargo:rustc-link-search=native={dir}");
    }
    println!("cargo:rustc-link-lib=dylib=re2");
    println!("cargo:rustc-link-lib=dylib=stdc++");
    true
}

fn main() {
    println!("cargo:rerun-if-changed=fixtures");
    println!("cargo::rustc-check-cfg=cfg(have_re2)");

    let have_re2 = try_compile_re2_shim();
    if have_re2 {
        println!("cargo:rustc-cfg=have_re2");
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR is always set by cargo"));

    let mut matchers = String::new();
    let mut functions = String::new();
    let mut scenarios = String::new();
    let mut comparisons = String::new();
    let mut expected = String::new();

    // Distinct haystacks are written to `OUT_DIR` once and shared by every
    // case that specifies the identical source and transform, rather than
    // once per case: several cases (e.g. the two `03-date` variants, or the
    // five cases scanning the CPython source) share the same effective bytes.
    let mut haystack_ids: HashMap<Haystack, (usize, usize)> = HashMap::new();
    let mut next_haystack_id = 0usize;
    let mut haystack_loaders = String::new();

    for (index, case) in CASES.iter().enumerate() {
        let (haystack_id, haystack_len) =
            *haystack_ids.entry(case.haystack.clone()).or_insert_with(|| {
                let id = next_haystack_id;
                next_haystack_id += 1;
                let bytes = resolve_haystack(&case.haystack);
                let text = String::from_utf8(bytes.clone()).unwrap_or_else(|error| {
                    panic!(
                        "{}: effective haystack is not valid UTF-8 after transforms: {error}",
                        case.name
                    )
                });
                let out_path = out_dir.join(format!("haystack_{id}.txt"));
                fs::write(&out_path, &text)
                    .unwrap_or_else(|error| panic!("{}: {error}", out_path.display()));
                let _ = writeln!(
                    haystack_loaders,
                    "fn haystack_{id}() -> &'static str {{ include_str!(concat!(env!(\"OUT_DIR\"), \"/haystack_{id}.txt\")) }}"
                );
                (id, bytes.len())
            });

        let pattern = resolve_pattern(&case.pattern);
        let identifier = format!("Case{index}");
        let tokens = RegexBuilder::new(identifier.clone(), pattern.clone())
            .bytes(!case.unicode)
            .unicode(case.unicode)
            .case_insensitive(case.case_insensitive)
            .build()
            .unwrap_or_else(|error| panic!("{}: {error}", case.name));
        let _ = writeln!(matchers, "{tokens}");

        let model = case.model.as_rust();
        let (ours_call, hay_expr) = if case.unicode {
            (format!("run_str({model}, &{identifier}, h)"), "h")
        } else {
            (
                format!("run_bytes({model}, &{identifier}, h.as_bytes())"),
                "h.as_bytes()",
            )
        };
        let _ = hay_expr;
        let _ = writeln!(
            functions,
            "fn ours_{index}(h: &str) -> usize {{ {ours_call} }}"
        );

        let pattern_literal = format!("{pattern:?}");
        let _ = writeln!(
            functions,
            "fn theirs_{index}(h: &str) -> usize {{
    static RE: ::std::sync::OnceLock<::regex::bytes::Regex> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {{
        ::regex::bytes::RegexBuilder::new({pattern_literal})
            .case_insensitive({ci})
            .unicode({unicode})
            .size_limit(100 * (1 << 20))
            .dfa_size_limit(100 * (1 << 20))
            .build()
            .expect(\"a benchmark pattern must compile with the reference engine\")
    }});
    run_reference({model}, re, h.as_bytes())
}}",
            ci = case.case_insensitive,
            unicode = case.unicode,
        );

        // PCRE2 arm: `pcre2` is a required dependency (statically vendored,
        // JIT always on), so a case marked supported must actually compile.
        let pcre2_arm = match case.pcre2_unsupported {
            Some(reason) => format!("EngineArm::Unsupported({reason:?})"),
            None => {
                let _ = writeln!(
                    functions,
                    "fn pcre2_{index}(h: &str) -> usize {{
    static RE: ::std::sync::OnceLock<::pcre2::bytes::Regex> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {{
        ::pcre2::bytes::RegexBuilder::new()
            .jit(true)
            .utf({unicode})
            .ucp({unicode})
            .caseless({ci})
            .build({pattern_literal})
            .expect(\"pcre2_unsupported: None in fixtures/manifest.rs must mean PCRE2 compiles this pattern\")
    }});
    run_pcre2({model}, re, h.as_bytes())
}}",
                    ci = case.case_insensitive,
                    unicode = case.unicode,
                );
                format!("EngineArm::Supported(pcre2_{index})")
            }
        };

        // RE2 arm: only generated when both the shim actually linked
        // (`have_re2`) and this case's own table entry says RE2 should
        // handle it; otherwise the exact reason (library absence takes
        // precedence, since it makes the per-case reason untestable here)
        // is recorded instead of a function reference.
        let re2_arm = match (have_re2, case.re2_unsupported) {
            (true, None) => {
                let _ = writeln!(
                    functions,
                    "#[cfg(have_re2)]
fn re2_{index}(h: &str) -> usize {{
    static RE: ::std::sync::OnceLock<Re2> = ::std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {{
        Re2::compile({pattern_literal}, {ci}, {unicode})
            .expect(\"re2_unsupported: None in fixtures/manifest.rs must mean RE2 compiles this pattern\")
    }});
    run_re2({model}, re, h)
}}",
                    ci = case.case_insensitive,
                    unicode = case.unicode,
                );
                format!("EngineArm::Supported(re2_{index})")
            }
            (false, _) => format!(
                "EngineArm::Unsupported({:?})",
                "RE2 comparison engine not available in this build: the re2_shim/ C++ shim did \
not compile/link against the system RE2/Abseil libraries (install libre2-dev and libabsl-dev, \
Debian/Ubuntu names, or the equivalent for your distribution)."
            ),
            (true, Some(reason)) => format!("EngineArm::Unsupported({reason:?})"),
        };

        let _ = writeln!(
            comparisons,
            "ComparisonScenario {{ name: {name:?}, pcre2: {pcre2_arm}, re2: {re2_arm} }},",
            name = case.name,
        );

        let size = format_bytes(haystack_len);
        let _ = writeln!(
            scenarios,
            "Scenario {{ name: {name:?}, group: {group:?}, about: {about:?}, size: {size:?}, input: haystack_{haystack_id}, ours: ours_{index}, theirs: theirs_{index} }},",
            name = case.name,
            group = case.group,
            about = case.about,
        );

        let _ = writeln!(
            expected,
            "({name:?}, {count}),",
            name = case.name,
            count = case.expected_count
        );
    }

    let mut generated = String::new();
    generated.push_str("// @generated by build.rs from fixtures/manifest.rs. Do not edit.\n\n");
    generated.push_str(&haystack_loaders);
    generated.push('\n');
    generated.push_str(&matchers);
    generated.push('\n');
    generated.push_str(&functions);
    generated.push('\n');
    let _ = writeln!(
        generated,
        "pub static SCENARIOS: &[Scenario] = &[\n{scenarios}];\n"
    );
    let _ = writeln!(
        generated,
        "/// The PCRE2/RE2 comparison arm for every case above, in the same order, matched by name."
    );
    let _ = writeln!(
        generated,
        "pub static COMPARISON_SCENARIOS: &[ComparisonScenario] = &[\n{comparisons}];\n"
    );
    let _ = writeln!(
        generated,
        "/// `(scenario name, expected count)` for every case above, checked by `tests/expected_counts.rs`."
    );
    let _ = writeln!(
        generated,
        "pub static EXPECTED_COUNTS: &[(&str, usize)] = &[\n{expected}];"
    );

    let out_path = out_dir.join("generated.rs");
    fs::write(&out_path, generated)
        .unwrap_or_else(|error| panic!("{}: {error}", out_path.display()));
}
