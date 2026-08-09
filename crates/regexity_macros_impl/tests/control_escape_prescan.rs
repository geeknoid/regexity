//! Control operands must not acquire regex syntax during capture discovery.

#![allow(clippy::panic, reason = "test failures report the dialect and pattern")]

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{CompileErrorKind, RegexBuilder};

fn accepts(pattern: &str, dialect: Dialect) {
    RegexBuilder::new("ControlOperand", pattern)
        .dialect(dialect)
        .build()
        .unwrap_or_else(|error| panic!("{dialect:?} {pattern:?}: {error}"));
}

fn rejects_reference(pattern: &str, dialect: Dialect) {
    let error = RegexBuilder::new("ControlOperand", pattern)
        .dialect(dialect)
        .build()
        .expect_err("a control operand must not invent a capture");
    assert_eq!(error.kind(), CompileErrorKind::Parse, "{pattern:?}");
    assert!(
        error.to_string().contains("reference"),
        "{dialect:?} {pattern:?}: {error}"
    );
}

#[test]
fn punctuation_operands_leave_the_following_capture_visible() {
    for dialect in [Dialect::Pcre, Dialect::DotNet, Dialect::Java] {
        for pattern in [
            r"^\c((a)$",
            r"^\c[(a)$",
            r"^\c)(a)$",
            r"^\c|(a)$",
            r"^\c#(a)$",
        ] {
            accepts(pattern, dialect);
        }
    }
}

#[test]
fn extended_mode_does_not_reinterpret_the_control_operand() {
    for pattern in [
        r"(?x)^\c#(a)$",
        r"(?x)^\c)(a)$",
        r"(?x)^\c((a)$",
        r"(?x:^\c#(a)$)",
        r"(?x:^\c)(a)$)",
    ] {
        accepts(pattern, Dialect::Pcre);
    }
    RegexBuilder::new("ExternalExtendedMode", r"^\c#(a)$")
        .dialect(Dialect::Pcre)
        .ignore_whitespace(true)
        .build()
        .expect("builder x mode also leaves the capture visible");
}

#[test]
fn forward_references_count_only_real_groups() {
    for pattern in [r"^\1\c((a)$", r"(?x)^\1\c#(a)$", r"^\1\c[(a)$"] {
        accepts(pattern, Dialect::Pcre);
    }
    for pattern in [r"^\2\c((a)$", r"(?x)^\2\c#(a)$", r"^\2\c[(a)$"] {
        rejects_reference(pattern, Dialect::Pcre);
    }
}

#[test]
fn branch_reset_reuses_the_real_capture_number() {
    accepts(r"^(?|\c((a)|\c[(b))\1$", Dialect::Pcre);
    accepts(r"(?x)^(?|\c)(a)|\c#(b))\1$", Dialect::Pcre);
    rejects_reference(r"^(?|\c((a)|\c[(b))\2$", Dialect::Pcre);
    rejects_reference(r"(?x)^(?|\c)(a)|\c#(b))\2$", Dialect::Pcre);
}

#[test]
fn escaped_backslash_is_not_a_control_escape() {
    for dialect in [Dialect::Pcre, Dialect::DotNet, Dialect::Java] {
        accepts(r"^\\c(a)$", dialect);
        rejects_reference(r"^\\c(a)\2$", dialect);
    }
    accepts(r"(?x)^\\c\#(a)$", Dialect::Pcre);
}

#[test]
fn truncated_control_escape_is_a_parse_error() {
    for dialect in [Dialect::Pcre, Dialect::DotNet, Dialect::Java] {
        let error = RegexBuilder::new("MissingOperand", r"\c")
            .dialect(dialect)
            .build()
            .expect_err("a control escape requires an operand");
        assert_eq!(error.kind(), CompileErrorKind::Parse, "{dialect:?}");
    }
}
