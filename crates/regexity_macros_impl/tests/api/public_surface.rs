//! The published API of `regexity_macros_impl`, exercised the way a `build.rs`
//! consumer sees it.
//!
//! Nearly every other test of this crate lives inside `src/`, where `pub` and
//! `pub(crate)` are indistinguishable. That made a whole class of breakage
//! invisible: narrowing any published item to `pub(crate)` left the in-crate
//! tests compiling and passing, and no gate anywhere noticed that a documented,
//! stable, *published* API had disappeared.
//!
//! So this file's job is not primarily to find matching bugs -- the dialect and
//! parser suites do that far better. Its job is to *name* every published item
//! from outside the crate, so that removing one is a compile error here. Where
//! naming an item and asserting something worthwhile are both possible, it does
//! both; where a field only exists to be read, reading it is the assertion.

#![expect(
    clippy::redundant_type_annotations,
    reason = "naming the type of a published item is the point of this file: \
              the annotation is what fails to compile when the type stops being \
              reachable from outside the crate"
)]

use std::error::Error;

use regexity_macros_impl::dialect::{
    CapitalZAnchor, ClassSetOps, Dialect, DialectProfile, LineTerminators, LookbehindWidth,
    OpenGroupBackref, UnsetBackref, WordCharacters,
};
use regexity_macros_impl::proc_macro2::TokenStream;
use regexity_macros_impl::{
    BatchCodegenFacts, BatchCompileError, BatchMemberFacts, BatchSizeBudget, CompileError,
    CompileErrorKind, PlanSizeEstimate, RegexBatchBuilder, RegexBuilder, RegexSetBuilder,
};

/// Every builder knob, in one chain, ending in code that a consumer could
/// write to a file.
///
/// The setters are deliberately all called on one value rather than in separate
/// tests: the point being defended is that the *chain* type-checks, which is
/// how a `build.rs` uses them, and a chain breaks if any one method stops
/// being public or stops returning `Self`.
#[test]
#[expect(
    deprecated,
    reason = "`ecma_script` is deprecated but still published, so it is still \
              part of the surface this file exists to pin"
)]
fn the_regex_builder_chain_is_callable_from_outside_the_crate() {
    let generated = RegexBuilder::new("Ident", r"[A-Za-z_][A-Za-z0-9_]{0,63}")
        .visibility(syn_tokens("pub"))
        .attributes(syn_tokens("#[derive(Default)]"))
        .runtime_path(syn_tokens("::regexity"))
        .dialect(Dialect::Pcre)
        .push(true)
        .reduce(true)
        .case_insensitive(false)
        .multi_line(false)
        .dot_matches_new_line(false)
        .ignore_whitespace(false)
        .right_to_left(false)
        .ecma_script(false)
        .swap_greed(false)
        .crlf(false)
        .unicode(true)
        .octal(false)
        .bytes(false)
        .line_terminator(b'\n')
        .build()
        .expect("a well-formed pattern with consistent options must compile")
        .to_string();

    assert!(
        generated.contains("struct Ident"),
        "the type name reached the output: {generated}"
    );
    assert!(
        generated.contains("pub struct") || generated.contains("pub  struct"),
        "the visibility reached the output: {generated}"
    );
    assert!(
        generated.contains("Default"),
        "the extra attribute reached the output: {generated}"
    );
    assert!(
        generated.contains(":: regexity"),
        "the runtime path reached the output: {generated}"
    );
}

/// The same for the set builder, which has its own copy of the option surface
/// and no `push`/`reduce`.
#[test]
#[expect(
    deprecated,
    reason = "`ecma_script` is deprecated but still published, so it is still \
              part of the surface this file exists to pin"
)]
fn the_regex_set_builder_chain_is_callable_from_outside_the_crate() {
    let generated = RegexSetBuilder::new("Tokens", [r"\w+", r"\d+"])
        .visibility(syn_tokens("pub(crate)"))
        .attributes(TokenStream::new())
        .runtime_path(syn_tokens("::regexity"))
        .dialect(Dialect::Rust)
        .case_insensitive(false)
        .multi_line(false)
        .dot_matches_new_line(false)
        .ignore_whitespace(false)
        .right_to_left(false)
        .ecma_script(false)
        .swap_greed(false)
        .crlf(false)
        .unicode(true)
        .octal(false)
        .bytes(false)
        .line_terminator(b'\n')
        .build()
        .expect("a two-member set of well-formed patterns must compile")
        .to_string();

    assert!(
        generated.contains("struct Tokens"),
        "the set type name reached the output: {generated}"
    );
}

/// `CompileError`'s accessors, and the reason it has a `kind` at all: telling a
/// malformed pattern from an impossible configuration without parsing prose.
#[test]
fn compile_error_distinguishes_its_two_stages_without_string_matching() {
    let parse: CompileError = RegexBuilder::new("Bad", "(unclosed")
        .build()
        .expect_err("an unclosed group must be rejected");
    assert_eq!(parse.kind(), CompileErrorKind::Parse);
    // The exact offset, not merely `is_some`: this is the number a caller would
    // use to point a caret at the pattern, and an off-by-one in it is a caret
    // under the wrong character. `"(unclosed"` is nine characters, and the
    // parser reaches the end of them still owing a `)`.
    assert_eq!(
        parse.pos(),
        Some(9),
        "a parse error must locate itself exactly: {parse}"
    );
    assert!(!parse.message().is_empty());
    assert!(
        parse.to_string().contains(" at 9: "),
        "and `Display` must show that offset, since it is the only way a proc \
         macro's `compile_error!` text can carry it: {parse}"
    );

    // Right-to-left is a .NET-only mode, so asking for it in the default
    // dialect is rejected before the pattern is looked at.
    let options: CompileError = RegexBuilder::new("Bad", "a")
        .right_to_left(true)
        .build()
        .expect_err("right-to-left outside .NET must be rejected");
    assert_eq!(options.kind(), CompileErrorKind::Options);
    assert_eq!(
        options.pos(),
        None,
        "an options error has no position in the pattern: {options}"
    );

    assert_ne!(
        parse.kind(),
        options.kind(),
        "the two stages must be distinguishable, which is the whole point of \
         exposing `kind`"
    );
    assert_eq!(CompileErrorKind::Parse.to_string(), "parse error");
    assert_eq!(CompileErrorKind::Options.to_string(), "invalid options");

    // The trait impls are part of the surface too: a consumer's `build.rs`
    // typically returns `Box<dyn Error>`.
    let boxed: Box<dyn Error> = Box::new(parse.clone());
    assert!(boxed.to_string().contains(parse.message()));
    assert_eq!(parse, parse.clone());
    assert!(format!("{parse:?}").contains("Parse"));
}

/// The enum-valued axes of a profile, checking every published variant from
/// outside the crate (with wildcards because the enums are `#[non_exhaustive]`).
///
/// Split out of the caller only because it grew past the line limit; it is part
/// of the same "every published field is named from outside the crate" check.
fn assert_enum_axes(profile: DialectProfile) {
    let width = match profile.lookbehind_width {
        LookbehindWidth::Fixed | LookbehindWidth::Bounded | LookbehindWidth::Unbounded => {
            profile.lookbehind_width
        }
        other => unreachable!("unexpected LookbehindWidth variant: {other:?}"),
    };
    assert!(
        profile.lookbehind || width == LookbehindWidth::Fixed,
        "a dialect without lookbehind must not advertise a wider regime"
    );

    match profile.word_characters {
        WordCharacters::Unicode
        | WordCharacters::Python
        | WordCharacters::DotNet
        | WordCharacters::Ascii => {}
        other => unreachable!("unexpected WordCharacters variant: {other:?}"),
    }
    match profile.open_group_backref {
        OpenGroupBackref::MatchEmpty | OpenGroupBackref::Fail | OpenGroupBackref::Reject => {}
        other => unreachable!("unexpected OpenGroupBackref variant: {other:?}"),
    }
    match profile.capital_z {
        CapitalZAnchor::Unsupported
        | CapitalZAnchor::EndOfText
        | CapitalZAnchor::BeforeFinalTerminator => {}
        other => unreachable!("unexpected CapitalZAnchor variant: {other:?}"),
    }
    match profile.class_set_ops {
        ClassSetOps::None
        | ClassSetOps::Intersection
        | ClassSetOps::Full
        | ClassSetOps::DotNetSubtraction => {}
        other => unreachable!("unexpected ClassSetOps variant: {other:?}"),
    }
    match profile.unset_backref {
        UnsetBackref::Fail | UnsetBackref::MatchEmpty => {}
        other => unreachable!("unexpected UnsetBackref variant: {other:?}"),
    }
}

/// Every published field of `DialectProfile`, and every published constructor
/// and accessor of `Dialect`.
///
/// The profile is a table a consumer is expected to *read* -- that is what it
/// is public for -- so reading all of it is the gate. The assertions on top of
/// that are the ones that would still be true after any refactor: the profile
/// knows which dialect it came from, round-trips through its name, and the two
/// linear-time dialects are exactly the two that reject backtracking.
#[test]
fn every_dialect_profile_field_is_readable_from_outside_the_crate() {
    for &dialect in Dialect::all() {
        let profile: DialectProfile = dialect.profile();

        assert_eq!(
            profile.dialect, dialect,
            "a profile must name the dialect it came from"
        );
        assert_eq!(
            Dialect::from_name(dialect.name()),
            Some(dialect),
            "`{}` must round-trip through its name",
            dialect.name()
        );

        assert_eq!(
            profile.is_linear_time(),
            !profile.backreferences && !profile.lookahead && !profile.lookbehind,
            "linear time is exactly the absence of the backtracking constructs, \
             for {}",
            dialect.name()
        );

        // Reading is the assertion for the rest: each of these is a published
        // field, and this is the only place outside the crate that names it.
        let flags = [
            profile.backreferences,
            profile.lookahead,
            profile.lookbehind,
            profile.atomic_groups,
            profile.possessive_quantifiers,
            profile.literal_quoting,
            profile.conditionals,
            profile.shared_duplicate_names,
            profile.supports_right_to_left,
            profile.dollar_before_final_terminator,
            profile.text_anchors,
            profile.posix_classes,
            profile.vertical_whitespace_class,
            profile.explicit_capture_flag,
            profile.caret_at_end_of_input,
            profile.combining_marks_extend_words,
        ];
        assert!(
            flags.iter().any(|&f| !f),
            "no dialect supports literally everything, so {} reading all-true \
             means the fields were misread",
            dialect.name()
        );

        assert_enum_axes(profile);

        // `chars()` is the published accessor of `LineTerminators`, and its
        // contract is that `Configured` is the only variant without a set.
        let terminators: Option<&'static [char]> = profile.line_terminators.chars();
        assert_eq!(
            terminators.is_none(),
            profile.line_terminators == LineTerminators::Configured,
            "only the configured-terminator dialects have no terminator set, \
             for {}",
            dialect.name()
        );
        if let Some(chars) = terminators {
            assert!(chars.contains(&'\n'));
        }

        // `pairs_crlf` is the other published accessor, and only a dialect with
        // a terminator set can pair anything.
        assert!(
            terminators.is_some() || !profile.line_terminators.pairs_crlf(),
            "a configured-terminator dialect has no `\\r\\n` pair to fuse, for {}",
            dialect.name()
        );
        // The two Java-only rules travel together: pairing `\r\n` and refusing
        // the end of input are both `java.util.regex` line semantics.
        assert_eq!(
            profile.line_terminators.pairs_crlf(),
            !profile.caret_at_end_of_input,
            "for {}",
            dialect.name()
        );
    }

    assert_eq!(Dialect::from_name("no such dialect"), None);
    assert_eq!(Dialect::default(), Dialect::Rust);
    assert!(Dialect::all().len() >= 7);
}

/// The `proc_macro2` re-export is the crate's own copy, not a same-named type
/// from an independently resolved version.
///
/// This test is the reason the re-export exists. `Cargo.toml` here does not
/// depend on `proc_macro2` at all, so the only way to name the type is through
/// `regexity_macros_impl::proc_macro2` -- and the fact that a value made that
/// way is accepted by `visibility` is the identity check.
#[test]
fn the_proc_macro2_re_export_is_the_same_type_the_builders_take() {
    let empty = TokenStream::new();
    let generated = RegexBuilder::new("Anon", "a")
        .visibility(empty)
        .build()
        .expect("a one-character pattern must compile")
        .to_string();
    assert!(generated.contains("struct Anon"));
}

/// The batch builder and everything it hands back, named from outside.
///
/// A batch is reached through its own type and reports through its own facts,
/// so narrowing any of them to `pub(crate)` would take the whole feature out of
/// a `build.rs`'s reach while leaving every in-crate test happy.
#[test]
fn the_batch_builder_and_its_facts_are_reachable_from_outside_the_crate() {
    let batch: RegexBatchBuilder = RegexBatchBuilder::new()
        .member(RegexBuilder::new("First", r"(?:a|aa){16,32}b"))
        .members([
            RegexBuilder::new("Second", r"(?:a|aa){16,32}b"),
            RegexBuilder::new("Third", r"\d{4}"),
        ]);
    let count: usize = batch.len();
    assert_eq!(count, 3);
    assert!(!batch.is_empty());

    let generated: TokenStream = batch.build().expect("the fixtures compile");
    assert!(generated.to_string().contains("struct First"));

    let facts: BatchCodegenFacts = batch.codegen_facts().expect("the fixtures compile");
    let shared_artifacts: usize = facts.shared_artifacts;
    let sharing_members: usize = facts.sharing_members;
    let shared_bytes: usize = facts.shared_bytes;
    assert!(shared_artifacts >= 1);
    assert!(sharing_members >= 2);
    assert!(shared_bytes > 0);

    let budget: BatchSizeBudget = facts.budget;
    let members_estimate: PlanSizeEstimate = budget.members;
    let net: PlanSizeEstimate = budget.net;
    let deduplicated_bytes: u32 = budget.deduplicated_bytes;
    let deduplicated_items: u32 = budget.deduplicated_items;
    assert_eq!(deduplicated_bytes as usize, shared_bytes);
    assert!(deduplicated_items > 0);
    assert_eq!(net.emitted_functions, members_estimate.emitted_functions);
    assert!(net.descriptor_bytes <= members_estimate.descriptor_bytes);

    let member: &BatchMemberFacts = facts.member("First").expect("the first member");
    let type_name: &str = member.type_name.as_str();
    let shared_artifact: Option<usize> = member.shared_artifact;
    assert_eq!(type_name, "First");
    assert_eq!(shared_artifact, Some(0));

    // The other half of sharing: an immutable table found in the emitted
    // tokens rather than in the plan, reported by the name it is imported
    // under.
    let table = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Left", r"[0-9]{4}[a-z]{2}"))
        .member(RegexBuilder::new("Right", r"[0-9]{4}[A-Z]{2}"))
        .codegen_facts()
        .expect("the fixtures compile");
    let shared_data: &[(usize, String)] = &table.member("Left").expect("Left").shared_data;
    assert_eq!(shared_data, [(0, "MEMBER".to_string())]);
    // `facts` is the per-member report a lone `RegexBuilder` would have given.
    assert_eq!(
        member.facts.strategy,
        RegexBuilder::new("First", r"(?:a|aa){16,32}b")
            .codegen_facts()
            .expect("the fixture compiles")
            .strategy
    );

    let all: &[BatchMemberFacts] = &facts.members;
    assert_eq!(all.len(), 3);

    let (tokens, reported) = batch.build_reporting().expect("the fixtures compile");
    assert_eq!(tokens.to_string(), generated.to_string());
    assert_eq!(reported.shared_bytes, shared_bytes);
}

/// The batch error names its member, and is a `std::error::Error`.
#[test]
fn the_batch_error_is_reachable_and_reports_its_member() {
    let error: BatchCompileError = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Fine", r"a+"))
        .member(RegexBuilder::new("Broken", r"a("))
        .build()
        .expect_err("an unbalanced group cannot compile");

    let index: usize = error.index();
    let type_name: &str = error.type_name();
    let kind: CompileErrorKind = error.kind();
    assert_eq!(index, 1);
    assert_eq!(type_name, "Broken");
    assert_eq!(kind, CompileErrorKind::Parse);
    assert!(error.pos().is_some());

    let inner: &CompileError = error.error();
    assert_eq!(inner.kind(), CompileErrorKind::Parse);
    let source: &dyn Error = &error;
    assert!(source.source().is_some());
    assert!(error.to_string().contains("Broken"));

    let owned: CompileError = error.into_error();
    assert_eq!(owned.kind(), CompileErrorKind::Parse);
}

/// Parse `src` as tokens, using only the re-exported `proc_macro2`.
fn syn_tokens(src: &str) -> TokenStream {
    src.parse()
        .expect("the test's own token sources must be well-formed")
}
