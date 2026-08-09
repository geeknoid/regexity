//! Fixtures the coverage suites share.

use crate::RegexBuilder;
use crate::ast::Node;
use crate::builder::compile_error::CompileErrorKind;
use crate::char_class::{CharClass, ClassItem};
use crate::dialect::Dialect;
use crate::emit::EmitContext;

/// A builder for coverage patterns.
///
/// PCRE is the default dialect here because it accepts the widest syntax, so a
/// case only has to name a dialect when the point is that dialect's difference.
pub(super) fn builder(pat: &str) -> RegexBuilder {
    RegexBuilder::new("T", pat).dialect(Dialect::Pcre)
}

/// Compile a pattern under a specific dialect; panic with context on failure.
#[track_caller]
pub(super) fn ok_in(dialect: Dialect, pat: &str) {
    if let Err(e) = RegexBuilder::new("T", pat).dialect(dialect).build() {
        panic!("expected `{pat}` to compile under {dialect:?}, got error: {e}");
    }
}

/// Compile a pattern with default options; panic with context on failure.
#[track_caller]
pub(super) fn ok(pat: &str) {
    if let Err(e) = builder(pat).build() {
        panic!("expected `{pat}` to compile, got error: {e}");
    }
}

/// A pattern that must fail to compile, with the diagnostic it must produce.
///
/// Taking the kind and a message fragment is what stops "it failed" from being
/// the whole assertion: a rejection that moves from a parse error to an options
/// error, or that starts blaming a different construct, is a change in what the
/// author is told and has to be visible here.
#[track_caller]
pub(super) fn err(pat: &str, kind: CompileErrorKind, fragment: &str) {
    let e = builder(pat)
        .build()
        .expect_err(&format!("expected `{pat}` to fail compilation"));
    assert_eq!(e.kind(), kind, "`{pat}` was rejected as {e}");
    assert!(
        e.message().contains(fragment),
        "`{pat}` must be rejected for `{fragment}`, but the diagnostic was: {e}"
    );
}

pub(super) fn test_emit_context(name: &str, pattern: &str) -> EmitContext {
    EmitContext::for_test(name, pattern)
}

/// Builds a class of individual characters, as prefix factoring produces.
pub(super) fn class_of(chars: &[char]) -> CharClass {
    let mut cc = CharClass::default();
    for &c in chars {
        cc.items.push(ClassItem::Range(c, c));
    }
    cc
}

/// The two conditional forms over the same pair of branches, so a case that
/// cares about branch handling rather than about which conditional it is can
/// assert on both at once.
pub(super) fn conditionals(yes: Node, no: Node) -> [Node; 2] {
    [
        Node::BackreferenceConditional {
            index: 1,
            yes: Box::new(yes.clone()),
            no: Box::new(no.clone()),
        },
        Node::ExpressionConditional {
            cond: Box::new(Node::Capture {
                number: 1,
                name: None,
                child: Box::new(Node::One('a')),
            }),
            yes: Box::new(yes),
            no: Box::new(no),
        },
    ]
}
