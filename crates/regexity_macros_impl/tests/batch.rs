//! Batch compilation: what a batch guarantees, and what it shares.
//!
//! A batch exists for exactly one reason -- to let the compiler see every
//! member's plan before it lowers any of them, so that an immutable artifact
//! two members would each have emitted separately is emitted once. Everything
//! here defends one of the two halves of that bargain: that the sharing is
//! real, and that it costs a caller nothing.

use quote::quote;
use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::proc_macro2::TokenStream;
use regexity_macros_impl::{CompileErrorKind, PlanSizeEstimate, RegexBatchBuilder, RegexBuilder};

/// The pattern used wherever the test needs a matcher that is compiled to a
/// DFA whose tables are large enough to be worth sharing.
const DFA_PATTERN: &str = r"(?:a|aa){16,32}b";

/// A batch of one is the same compilation as the declaration on its own.
///
/// This is the property that makes a batch safe to reach for: moving a
/// declaration into or out of one must not oblige anybody to re-check what the
/// matcher does. Token equality states that far more strongly than any
/// behavioural sampling could -- it is not "equivalent code", it is the same
/// code -- and it holds across the configuration knobs precisely because the
/// batch lowers a lone member through the very same path `build` does.
#[test]
fn a_batch_of_one_generates_exactly_what_the_builder_generates() {
    /// A named way of configuring one member, so that the same configuration
    /// can be built twice: once alone and once inside a batch.
    type Configuration = (&'static str, fn() -> RegexBuilder);

    let configurations: [Configuration; 3] = [
        ("bare", || RegexBuilder::new("Digits", r"\d+")),
        ("flags and visibility", || {
            RegexBuilder::new("Word", r"\w+")
                .visibility(quote! { pub })
                .case_insensitive(true)
        }),
        ("attributes and dialect", || {
            RegexBuilder::new("Tag", r"(?<=<)\w+")
                .visibility(quote! { pub(crate) })
                .attributes(quote! { #[derive(Clone)] })
                .dialect(Dialect::DotNet)
        }),
    ];

    for (label, configure) in configurations {
        let alone = configure().build().expect("fixture compiles").to_string();
        let batched = RegexBatchBuilder::new()
            .member(configure())
            .build()
            .expect("fixture compiles")
            .to_string();
        assert_eq!(batched, alone, "for the {label} configuration");
    }
}

/// The plan a member gets is the plan it would have got alone.
///
/// Token identity above covers a batch of one. This covers the case sharing
/// actually applies to, where the generated tokens legitimately differ: the
/// *decisions* -- backend, candidate source, validator -- must still be the
/// ones the member's own pattern earns, because sharing is a code-size
/// question and must never become a planning one.
#[test]
fn batching_does_not_change_any_members_plan() {
    let patterns = [DFA_PATTERN, DFA_PATTERN, "needle", r"\d{4}"];

    let mut batch = RegexBatchBuilder::new();
    for (index, pattern) in patterns.iter().enumerate() {
        batch = batch.member(RegexBuilder::new(format!("M{index}"), *pattern));
    }
    let batched = batch.codegen_facts().expect("fixtures compile");

    for (index, pattern) in patterns.iter().enumerate() {
        let alone = RegexBuilder::new(format!("M{index}"), *pattern)
            .codegen_facts()
            .expect("fixture compiles");
        let member = &batched.members[index];
        assert_eq!(member.facts.strategy, alone.strategy, "for `{pattern}`");
        assert_eq!(member.facts.plans, alone.plans, "for `{pattern}`");
    }
}

/// Two members that compile to the same automaton emit its tables once.
///
/// The claim P6 makes is not "we noticed a duplicate" but "we removed one", so
/// the assertion is on the emitted code: one table module, borrowed twice, and
/// the byte estimate that justified it non-zero.
#[test]
fn identical_artifacts_are_emitted_once_and_borrowed_twice() {
    let (tokens, facts) = RegexBatchBuilder::new()
        .member(RegexBuilder::new("A", DFA_PATTERN))
        .member(RegexBuilder::new("B", DFA_PATTERN))
        .build_reporting()
        .expect("fixtures compile");

    assert_eq!(facts.shared_artifacts, 1);
    assert_eq!(facts.sharing_members, 2);
    assert!(facts.shared_bytes > 0);
    assert_eq!(facts.members.len(), 2);
    assert_eq!(
        facts.member("A").expect("member A").shared_artifact,
        Some(0)
    );
    assert_eq!(
        facts.member("B").expect("member B").shared_artifact,
        Some(0)
    );

    let generated = tokens.to_string();
    assert_eq!(
        generated.matches("__regexity_shared_dfa_0").count(),
        3,
        "one definition and one borrow per member, in: {generated}"
    );
    // Both matchers survive sharing as independently named types.
    assert!(generated.contains("struct A") && generated.contains("struct B"));
}

/// Nothing is shared between members that have nothing in common.
///
/// The failure this guards against is the tempting one: a canonicalizer that
/// reports savings it did not make, or that wraps every batch in the machinery
/// sharing needs whether or not anything is shared.
#[test]
fn unrelated_members_share_nothing_and_pay_nothing() {
    let (tokens, facts) = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Digits", r"\d{4}"))
        .member(RegexBuilder::new("Address", r"[a-z]+@[a-z]+"))
        .build_reporting()
        .expect("fixtures compile");

    assert_eq!(facts.shared_artifacts, 0);
    assert_eq!(facts.sharing_members, 0);
    assert_eq!(facts.shared_bytes, 0);
    assert!(facts.members.iter().all(|m| m.shared_artifact.is_none()));

    let generated = tokens.to_string();
    assert!(
        !generated.contains("__regexity_batch_"),
        "an unshared batch should generate no enclosing module, in: {generated}"
    );
}

#[test]
fn unshared_members_keep_exact_standalone_tokens_and_facts() {
    let configure = || {
        [
            RegexBuilder::new("Digits", r"\d{4}")
                .visibility(quote! { pub(crate) })
                .attributes(quote! { #[derive(Clone)] }),
            RegexBuilder::new("Address", r"[a-z]+@[a-z]+").visibility(TokenStream::new()),
        ]
    };
    let mut expected = TokenStream::new();
    let standalone: Vec<_> = configure()
        .into_iter()
        .map(|builder| {
            let (tokens, facts) = builder.build_reporting().expect("fixture compiles");
            expected.extend(tokens);
            facts
        })
        .collect();
    let batch = configure()
        .into_iter()
        .fold(RegexBatchBuilder::new(), |batch, member| {
            batch.member(member)
        });
    let (tokens, facts) = batch.build_reporting().expect("fixtures compile");
    assert_eq!(facts.shared_artifacts, 0);
    assert_eq!(tokens.to_string(), expected.to_string());
    assert_eq!(
        facts
            .members
            .iter()
            .map(|member| member.facts)
            .collect::<Vec<_>>(),
        standalone,
    );
}

/// The artifact key is the artifact, not the name of whoever emitted it.
///
/// Keying on anything derived from a member's identity -- its type name, its
/// position -- would make sharing depend on how the batch happens to be
/// written. Two batches whose members differ only in name and order must reach
/// the same conclusion.
#[test]
fn sharing_is_decided_by_the_artifact_not_by_names_or_order() {
    let facts_of = |names: [&str; 3], patterns: [&str; 3]| {
        let mut batch = RegexBatchBuilder::new();
        for (name, pattern) in names.into_iter().zip(patterns) {
            batch = batch.member(RegexBuilder::new(name, pattern));
        }
        batch.codegen_facts().expect("fixtures compile")
    };

    let first = facts_of(["A", "B", "C"], [DFA_PATTERN, r"\d{4}", DFA_PATTERN]);
    let second = facts_of(
        ["Zebra", "Yak", "Xerus"],
        [DFA_PATTERN, DFA_PATTERN, r"\d{4}"],
    );

    assert_eq!(first.shared_artifacts, second.shared_artifacts);
    assert_eq!(first.sharing_members, second.sharing_members);
    assert_eq!(first.shared_bytes, second.shared_bytes);
    // The duplicated automaton, and the capture-name list all three emit.
    assert_eq!(first.shared_artifacts, 2);
    // The two members holding the duplicated pattern are the sharers, whatever
    // they are called and wherever they sit.
    assert_eq!(first.member("A").expect("A").shared_artifact, Some(0));
    assert_eq!(first.member("C").expect("C").shared_artifact, Some(0));
    assert_eq!(first.member("B").expect("B").shared_artifact, None);
    assert_eq!(
        second.member("Zebra").expect("Zebra").shared_artifact,
        Some(0)
    );
    assert_eq!(second.member("Yak").expect("Yak").shared_artifact, Some(0));
    assert_eq!(second.member("Xerus").expect("Xerus").shared_artifact, None);
}

/// Members that differ only in a mode that changes the automaton do not share
/// the automaton.
///
/// Case folding changes every table, so the plan-level key must tell the folded
/// matcher apart from the plain one over the same spelling. Byte mode changes
/// nothing for a pattern of ASCII literals: both modes compile to the same
/// automaton, and the whole-artifact key shares it, as it should.
///
/// What the token-level pass finds is not a key collision but the opposite:
/// it compares one table at a time. A Unicode word boundary makes the text
/// matcher quit on non-ASCII input, so its automaton differs from the byte
/// matcher's, but every table is the same. The whole-automaton key cannot see
/// that. Sharing those tables is as sound as sharing any other byte-identical
/// table, and it is a saving the plan-level pass had to leave on the floor.
#[test]
fn members_sharing_a_pattern_but_not_an_automaton_do_not_share_it() {
    let facts = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Text", DFA_PATTERN))
        .member(RegexBuilder::new("Bytes", DFA_PATTERN).bytes(true))
        .member(RegexBuilder::new("Folded", DFA_PATTERN).case_insensitive(true))
        .codegen_facts()
        .expect("fixtures compile");

    let text = facts.member("Text").expect("Text").shared_artifact;
    assert!(
        text.is_some(),
        "an ASCII pattern compiles the same in both modes"
    );
    assert_eq!(facts.member("Bytes").expect("Bytes").shared_artifact, text);
    let folded = facts.member("Folded").expect("Folded");
    assert_eq!(
        folded.shared_artifact, None,
        "no member borrows a whole automaton it did not compile"
    );
    assert!(
        !folded
            .shared_data
            .iter()
            .any(|(_, name)| name.starts_with("F_") || name.starts_with("R_")),
        "case folding changes every table, in {:?}",
        folded.shared_data
    );

    let bounded = format!(r"\b{DFA_PATTERN}");
    let facts = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Text", &bounded))
        .member(RegexBuilder::new("Bytes", &bounded).bytes(true))
        .codegen_facts()
        .expect("fixtures compile");
    assert!(
        facts.members.iter().all(|m| m.shared_artifact.is_none()),
        "the automata differ in whether they quit on non-ASCII input"
    );
    let borrowed: Vec<&str> = facts
        .members
        .iter()
        .flat_map(|member| member.shared_data.iter())
        .map(|(_, name)| name.as_str())
        .collect();
    for table in ["F_TRANS", "R_TRANS"] {
        assert!(
            borrowed.iter().filter(|name| **name == table).count() == 2,
            "the {table} tables agree, so they are shared, not {borrowed:?}"
        );
    }
}

/// Every member keeps its own options; a batch is not a set.
#[test]
fn members_are_configured_independently_of_each_other() {
    let generated = RegexBatchBuilder::new()
        .member(
            RegexBuilder::new("Loud", "hi")
                .visibility(quote! { pub })
                .case_insensitive(true),
        )
        .member(
            RegexBuilder::new("Raw", r"(?-u)[\x80-\xff]")
                .visibility(TokenStream::new())
                .attributes(quote! { #[derive(Clone)] })
                .bytes(true),
        )
        .member(
            RegexBuilder::new("Tag", r"(?<=<)\w+")
                .visibility(quote! { pub(crate) })
                .dialect(Dialect::DotNet),
        )
        .build()
        .expect("fixtures compile")
        .to_string();

    assert!(generated.contains("pub struct Loud"), "in: {generated}");
    assert!(generated.contains("derive (Clone)"), "in: {generated}");
    assert!(generated.contains("struct Raw"), "in: {generated}");
    assert!(generated.contains("struct Tag"), "in: {generated}");
}

/// A member's visibility survives being moved inside a shared batch module.
///
/// Sharing relocates the member's own definition into a private module, so the
/// visibility the caller asked for has to be re-applied to the re-export. Get
/// that wrong and a `pub` matcher silently stops being reachable.
#[test]
fn visibility_survives_relocation_into_the_batch_module() {
    let generated = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Public", DFA_PATTERN).visibility(quote! { pub }))
        .member(RegexBuilder::new("Crate", DFA_PATTERN).visibility(quote! { pub(crate) }))
        .member(RegexBuilder::new("Private", DFA_PATTERN).visibility(TokenStream::new()))
        .build()
        .expect("fixtures compile")
        .to_string();

    for (name, vis) in [
        ("Public", "pub use"),
        ("Crate", "pub (crate) use"),
        ("Private", "use"),
    ] {
        let marker = format!(":: {name} ;");
        // The re-export runs from the last `]` of its lint attribute to the
        // module path, so what sits between the two is exactly its visibility.
        let exports: Vec<&str> = generated
            .match_indices(&marker)
            .map(|(at, _)| {
                let statement = &generated[..at];
                let module = statement
                    .rfind("__regexity_batch_")
                    .expect("a relocated member is re-exported from the batch module");
                statement[..module]
                    .trim_end()
                    .rsplit(']')
                    .next()
                    .unwrap_or_default()
                    .trim()
            })
            .collect();
        assert_eq!(
            exports.len(),
            1,
            "one re-export of `{name}` in: {generated}"
        );
        assert_eq!(exports[0], vis, "the re-exported visibility of `{name}`");
    }
}

/// An empty batch generates nothing rather than failing.
///
/// A batch is a plausible target for another macro to generate, and such a
/// generator will sooner or later produce no declarations at all. Rejecting
/// that would push a special case onto every caller for no gain.
#[test]
fn an_empty_batch_is_legal_and_generates_nothing() {
    let batch = RegexBatchBuilder::new();
    assert!(batch.is_empty());
    assert_eq!(batch.len(), 0);

    let (tokens, facts) = batch.build_reporting().expect("an empty batch compiles");
    assert!(tokens.is_empty());
    assert!(facts.members.is_empty());
    assert_eq!(facts.shared_artifacts, 0);
    assert_eq!(facts.shared_bytes, 0);
}

/// A rejected pattern is reported as the member that wrote it.
///
/// The index is what a proc macro turns back into a span, so it is the part of
/// the error that has to be right; the name is what a `build.rs` prints.
#[test]
fn a_failing_member_is_identified_by_index_and_name() {
    let error = RegexBatchBuilder::new()
        .member(RegexBuilder::new("First", r"a+"))
        .member(RegexBuilder::new("Second", r"b+"))
        .member(RegexBuilder::new("Broken", r"a("))
        .member(RegexBuilder::new("Fourth", r"c+"))
        .build()
        .expect_err("an unbalanced group cannot compile");

    assert_eq!(error.index(), 2);
    assert_eq!(error.type_name(), "Broken");
    assert_eq!(error.kind(), CompileErrorKind::Parse);
    assert!(error.pos().is_some());

    let rendered = error.to_string();
    assert!(rendered.contains("member 2"), "in: {rendered}");
    assert!(rendered.contains("Broken"), "in: {rendered}");
    assert!(
        rendered.contains(&error.error().to_string()),
        "the underlying error is quoted verbatim, in: {rendered}"
    );

    // The single-expression error is recoverable for callers that only want it.
    assert_eq!(error.into_error().kind(), CompileErrorKind::Parse);
}

/// The first failing member is the one reported, and no later member is
/// lowered.
///
/// Analysing every member before lowering any is what makes this possible: an
/// invalid pattern anywhere in the batch aborts before a single line of code
/// is generated, so one bad expression yields one error rather than a cascade
/// from half-generated siblings.
#[test]
fn analysis_of_the_whole_batch_precedes_lowering_of_any_of_it() {
    let error = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Good", r"a+"))
        .member(RegexBuilder::new("FirstBad", r"a("))
        .member(RegexBuilder::new("SecondBad", r"[z-a]"))
        .build()
        .expect_err("the batch cannot compile");

    assert_eq!(error.index(), 1);
    assert_eq!(error.type_name(), "FirstBad");

    // `codegen_facts` reaches the same verdict, having done no lowering at all.
    let facts_error = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Good", r"a+"))
        .member(RegexBuilder::new("FirstBad", r"a("))
        .member(RegexBuilder::new("SecondBad", r"[z-a]"))
        .codegen_facts()
        .expect_err("the batch cannot compile");
    assert_eq!(facts_error.index(), 1);
}

/// `members` adds a whole iterator, and the accessors count what it added.
#[test]
fn the_builder_accepts_members_one_at_a_time_or_all_at_once() {
    let batch = RegexBatchBuilder::new()
        .member(RegexBuilder::new("One", "a"))
        .members([
            RegexBuilder::new("Two", "b"),
            RegexBuilder::new("Three", "c"),
        ]);

    assert_eq!(batch.len(), 3);
    assert!(!batch.is_empty());

    let facts = batch.codegen_facts().expect("fixtures compile");
    let names: Vec<&str> = facts
        .members
        .iter()
        .map(|member| member.type_name.as_str())
        .collect();
    assert_eq!(names, ["One", "Two", "Three"]);
    assert!(facts.member("Nonexistent").is_none());
}

/// A pair of patterns that build the same 256-byte class membership table, so
/// that the token-level pass has something to find that the plan-level one
/// cannot. The bounded-class route retains this table; a literal suffix can
/// select a different route with no membership table.
const TABLE_PATTERNS: [&str; 2] = [r"[0-9]{4}[a-z]{2}", r"[0-9]{4}[A-Z]{2}"];

/// The tokens of one member's module, as generated inside a batch.
fn member_module(generated: &str, name: &str) -> String {
    let module = format!("mod __regexity_{}", name.to_lowercase());
    let at = generated
        .find(&module)
        .expect("a member declares a module named after it");
    let open = generated[at..].find('{').expect("a module has a body") + at;
    let mut depth = 0_i32;
    let end = generated[open..]
        .char_indices()
        .find(|&(_, character)| {
            match character {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            depth == 0
        })
        .expect("a generated module is balanced")
        .0;
    generated[open..=open + end].to_string()
}

/// An immutable table two members would each have emitted is emitted once.
///
/// The plan-level pass cannot see this one: a class membership table is derived
/// during lowering, so the first moment two copies can be compared is after
/// they exist as tokens. The assertion is on the emitted code rather than on
/// the count, because the count is what a fabricated saving would also report.
#[test]
fn an_immutable_table_found_in_the_tokens_is_emitted_once() {
    let (tokens, facts) = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Left", TABLE_PATTERNS[0]))
        .member(RegexBuilder::new("Right", TABLE_PATTERNS[1]))
        .build_reporting()
        .expect("fixtures compile");

    for name in ["Left", "Right"] {
        assert_eq!(
            facts.member(name).expect(name).shared_data,
            [(0, "MEMBER".to_string())],
            "`{name}` borrows the table rather than declaring it"
        );
    }
    assert_eq!(facts.shared_artifacts, 1);
    assert_eq!(facts.sharing_members, 2);
    assert_eq!(facts.shared_bytes, 256);

    let generated = tokens.to_string();
    assert_eq!(
        generated.matches("static MEMBER").count(),
        1,
        "one declaration for the two members, in: {generated}"
    );
    assert_eq!(
        generated
            .matches("use super :: __regexity_shared_data_0 :: MEMBER")
            .count(),
        2,
        "one import per member, in: {generated}"
    );
}

/// Relocation moves an item and changes nothing else about it.
///
/// This is the property the whole pass rests on, and it is checkable exactly:
/// put every relocated item back where it came from, and what is left has to be
/// the member's module *verbatim* as compiling it alone would have produced it.
/// Anything the pass got wrong -- a dropped attribute, a rewritten initializer,
/// a mislaid neighbour -- shows up as a mismatch here, whereas a behavioural
/// test would only find the subset that changes an answer.
#[test]
fn putting_every_relocation_back_gives_the_lone_members_module() {
    let generated = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Left", TABLE_PATTERNS[0]))
        .member(RegexBuilder::new("Right", TABLE_PATTERNS[1]))
        .build()
        .expect("fixtures compile")
        .to_string();

    let shared = {
        let module = "mod __regexity_shared_data_0";
        let at = generated.find(module).expect("a shared module exists");
        let body = &generated[at + module.len()..];
        let open = body.find('{').expect("a module has a body");
        let close = body.find('}').expect("a module has a body");
        body[open + 1..close]
            .trim()
            .strip_prefix("pub ")
            .expect("a shared item is declared public inside its module")
            .trim()
            .to_string()
    };

    for (name, pattern) in ["Left", "Right"].into_iter().zip(TABLE_PATTERNS) {
        let batched = member_module(&generated, name)
            .replace("use super :: __regexity_shared_data_0 :: MEMBER ;", &shared);
        let alone = RegexBuilder::new(name, pattern)
            .build()
            .expect("fixture compiles")
            .to_string();
        assert_eq!(
            batched,
            member_module(&alone, name),
            "`{name}`'s module is not what it would have been alone"
        );
    }
}

/// A lazily-built engine is left where it is, however identical two copies are.
///
/// The refused class, and the one that would pay best: two members with the
/// same literals build the same `Substring`, `RangeScanner` or `LiteralSet`,
/// and each allocates for it. It is refused because a `OnceLock` is not
/// immutable data. Sharing one would let a member's first call block on an
/// unrelated member's initialization and would move where a failure during that
/// initialization is attributed -- a run-time coupling between matchers
/// documented to have none.
#[test]
fn a_lazily_built_engine_is_not_shared() {
    let generated = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Left", r"^[a-z]+/[a-z]+$"))
        .member(RegexBuilder::new("Right", r"^[a-z]+/[a-z]+$"))
        .build()
        .expect("fixtures compile")
        .to_string();

    // The two members really do emit the same cells; that is what makes this a
    // refusal rather than a case that never arises.
    for cell in ["SCANNER_2_CELL", "SCANNER_5_CELL"] {
        assert_eq!(
            generated.matches(&format!("static {cell}")).count(),
            2,
            "`{cell}` stays with each member, in: {generated}"
        );
    }
    for (_, tail) in generated
        .match_indices("mod __regexity_shared_data_")
        .map(|(at, _)| {
            let tail = &generated[at + "mod __regexity_".len()..];
            (at, tail)
        })
    {
        let name = tail.split_whitespace().next().expect("shared module name");
        let shared = member_module(&generated, name);
        assert!(!shared.contains("OnceLock"), "{name}: {shared}");
        assert!(!shared.contains("get_or_init"), "{name}: {shared}");
    }
    for name in ["Left", "Right"] {
        assert!(
            member_module(&generated, name).contains("OnceLock"),
            "`{name}` keeps its own cells, in: {generated}"
        );
    }
}

/// A `const` is left where it is, because relocating it would save nothing.
///
/// A `const` has no storage: it is substituted at each use. Moving one would
/// add a `use` to the generated source and take no bytes out of the object
/// file, so it is refused on the grounds that the saving is not real -- which
/// is a different reason from the engines above, and worth stating separately.
#[test]
fn a_const_is_not_shared() {
    let generated = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Left", TABLE_PATTERNS[0]))
        .member(RegexBuilder::new("Right", TABLE_PATTERNS[1]))
        .build()
        .expect("fixtures compile")
        .to_string();

    for name in ["Left", "Right"] {
        let module = member_module(&generated, name);
        for item in ["const NCAPS", "const PATTERN", "const MIN_LEN"] {
            assert!(
                module.contains(item),
                "`{name}` keeps `{item}`, in: {generated}"
            );
        }
    }
    assert_eq!(
        generated.matches("mod __regexity_shared_data_").count(),
        1,
        "the table is the only thing shared, in: {generated}"
    );
}

/// An item declared inside a generated function stays inside it.
///
/// Such an item is not a top-level item of the module and cannot be named from
/// another one, so hoisting it would mean rewriting a function body. That is a
/// code transformation rather than a relocation, and this pass does not do
/// those -- it only ever replaces a whole item with an import of the same name.
#[test]
fn an_item_inside_a_function_body_is_not_shared() {
    let generated = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Left", TABLE_PATTERNS[0]))
        .member(RegexBuilder::new("Right", TABLE_PATTERNS[1]))
        .build()
        .expect("fixtures compile")
        .to_string();

    // Every import the pass generated replaced an item at module level: it
    // appears before the module's first `fn`, never inside a body.
    for name in ["Left", "Right"] {
        let module = member_module(&generated, name);
        let import = module
            .find("use super :: __regexity_shared_data_")
            .expect("the member borrows the shared table");
        let mut depth = 0_i32;
        for character in module[..import].chars() {
            match character {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
        }
        assert_eq!(
            depth, 1,
            "`{name}`'s import sits at module level, in: {generated}"
        );
    }
}

/// Unicode property tables are shared already, by not being emitted.
///
/// The class looks like the richest thing a batch could deduplicate and is
/// actually empty: generated code calls the runtime crate, so one copy serves
/// every matcher in every batch, whether or not they were compiled together.
/// Claiming a saving here would be claiming one that predates the batch.
#[test]
fn unicode_property_tables_are_not_emitted_to_be_shared() {
    // A backreference keeps both members off the DFA, which would encode the
    // class in its own transition tables instead.
    let (tokens, _facts) = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Left", r"(\w+)\s\1").dialect(Dialect::Pcre))
        .member(RegexBuilder::new("Right", r"(\w+)-\1").dialect(Dialect::Pcre))
        .build_reporting()
        .expect("fixtures compile");

    let generated = tokens.to_string();
    assert!(
        generated.contains("regexity :: is_word_char") || generated.contains("is_word_char"),
        "the members call the runtime's predicate, in: {generated}"
    );
    assert!(
        !generated.contains("static MEMBER"),
        "there is no generated Unicode property membership table to relocate, in: {generated}"
    );
}

/// The budget adds up what the members cost and what sharing took off.
///
/// The deduction lands on `descriptor_bytes` alone, and that is not a
/// simplification: both passes relocate data and neither rewrites a function
/// body, so the function and generated-unit counts have to come out the same as
/// they do apart. A budget claiming a `.text` saving would be claiming one that
/// was explicitly refused.
#[test]
fn the_budget_accounts_for_the_members_and_the_deduction() {
    let facts = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Left", DFA_PATTERN))
        .member(RegexBuilder::new("Right", DFA_PATTERN))
        .codegen_facts()
        .expect("fixtures compile");

    let alone = RegexBuilder::new("Left", DFA_PATTERN)
        .codegen_facts()
        .expect("fixture compiles")
        .plans
        .size_estimate();
    let budget = facts.budget;

    assert_eq!(
        budget.members.emitted_functions,
        alone.emitted_functions * 2
    );
    assert_eq!(budget.members.generated_units, alone.generated_units * 2);
    assert_eq!(budget.members.descriptor_bytes, alone.descriptor_bytes * 2);

    assert_eq!(budget.deduplicated_bytes as usize, facts.shared_bytes);
    assert!(budget.deduplicated_items > 0);
    assert_eq!(
        budget.net.emitted_functions,
        budget.members.emitted_functions
    );
    assert_eq!(budget.net.generated_units, budget.members.generated_units);
    assert_eq!(
        budget.net.descriptor_bytes,
        budget
            .members
            .descriptor_bytes
            .saturating_sub(budget.deduplicated_bytes)
    );
}

/// A batch that shares nothing reports a budget with nothing taken off.
#[test]
fn an_unshared_batch_reports_an_undeducted_budget() {
    let facts = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Digits", r"\d{4}"))
        .member(RegexBuilder::new("Address", r"[a-z]+@[a-z]+"))
        .codegen_facts()
        .expect("fixtures compile");

    assert_eq!(facts.budget.deduplicated_bytes, 0);
    assert_eq!(facts.budget.deduplicated_items, 0);
    assert_eq!(facts.budget.net, facts.budget.members);
    assert_ne!(facts.budget.members, PlanSizeEstimate::default());
}

/// The budget is a report: it does not feed back into what is emitted.
///
/// Acting on it would mean choosing a plan from a structural estimate as though
/// it were a `.text` measurement, and P6's contract is that batching changes no
/// member's plan. The way to state that as a test is that a batch large enough
/// for any threshold to have fired emits exactly what its members emit apart.
#[test]
fn the_budget_does_not_change_what_is_emitted() {
    let patterns: Vec<String> = (0..24).map(|n| format!(r"[a-z]{{3,8}}{n}xyz")).collect();

    let mut batch = RegexBatchBuilder::new();
    for (index, pattern) in patterns.iter().enumerate() {
        batch = batch.member(RegexBuilder::new(format!("M{index}"), pattern));
    }
    let facts = batch.codegen_facts().expect("fixtures compile");
    assert!(facts.budget.members.emitted_functions > 0);

    for (index, pattern) in patterns.iter().enumerate() {
        let alone = RegexBuilder::new(format!("M{index}"), pattern)
            .codegen_facts()
            .expect("fixture compiles");
        assert_eq!(
            facts.members[index].facts.plans, alone.plans,
            "for `{pattern}`"
        );
    }
}

/// Sharing too little to notice is not worth restructuring the batch for.
///
/// Almost every matcher emits a capture-name list, and for a pattern with no
/// named groups it is one `None` behind a fat pointer. Relocating that is a
/// real saving and a pointless one: it would put every batch of two inside a
/// module and re-export its members to take thirty-two bytes off. The bar is a
/// cache line, and this is the test that says a saving below it leaves the flat
/// layout alone.
#[test]
fn a_saving_too_small_to_matter_is_left_alone() {
    let (tokens, facts) = RegexBatchBuilder::new()
        .member(RegexBuilder::new("Digits", r"\d{4}"))
        .member(RegexBuilder::new("Letters", r"[a-z]{4}"))
        .build_reporting()
        .expect("fixtures compile");

    let generated = tokens.to_string();
    assert_eq!(
        generated.matches("static CAPTURE_NAMES").count(),
        2,
        "both members keep their own list, in: {generated}"
    );
    assert_eq!(facts.shared_artifacts, 0);
    assert!(
        !generated.contains("__regexity_batch_"),
        "and the batch stays flat, in: {generated}"
    );
}
