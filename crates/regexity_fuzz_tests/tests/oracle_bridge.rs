//! The oracle bridge's error branches, driven by a scripted driver.
//!
//! `evaluate` reports six distinct harness faults -- a driver that will not
//! launch, one that exits non-zero, one that writes something other than the
//! protocol, one that writes nothing, and one that returns the wrong number of
//! rows or of columns. Every one of them was unreachable, because the only
//! driver was the real one and the real one is correct. That is a bad shape for
//! error handling to be in: these branches exist to make a broken oracle loud
//! rather than silently reduce a whole dialect's differential coverage to
//! nothing, and an untested loud path is one `?` away from being a quiet one.
//!
//! So [`Driver`] is a parameter. These tests hand [`evaluate_with`] a shell
//! script that produces exactly the malformed response each branch exists for,
//! and check that the message names both the fault and enough context to
//! diagnose it. The production path takes the same parameter through
//! `Engine::driver`, so this is not a mock: it is the same function, reading the
//! same pipes, with a different process on the other end.
#![cfg(unix)]

use regexity_fuzz_tests::external::{Driver, Engine, evaluate, evaluate_with};
use regexity_fuzz_tests::{Case, JS_CASES, PY_CASES, snap};

#[test]
fn python_nonboundaries_follow_the_dialects_empty_input_contract() {
    if !Engine::Python.available() {
        assert!(
            !regexity_fuzz_tests::external::oracles_required(),
            "Python is required but unavailable"
        );
        return;
    }

    macro_rules! case {
        ($pattern:literal) => {{
            regexity::regex!(Matcher, $pattern, dialect = Python);
            Case {
                pattern: $pattern,
                case_insensitive: false,
                multi_line: false,
                dot_matches_new_line: false,
                eval: |haystack| snap(&Matcher, haystack),
                ..PY_CASES[0]
            }
        }};
    }
    let nonboundary = case!(r"(\B)");
    let cases = [
        Case {
            pattern: r"(?#a\)\B)(\B)",
            ..nonboundary
        },
        Case {
            pattern: "(?x)# \\\n\\B",
            ..case!(r"")
        },
        nonboundary,
        case!(r"(?a)(\B)"),
        case!(r"(?=(\B))"),
        case!(r"(?!\B)()"),
        case!(r"(?<!\B)()"),
        case!(r"()(?(1)\B|x)"),
        case!(r"\\B"),
        case!(r"[\\B]\B"),
        case!(r"(?#\B)(\B)"),
        case!("(?x)# (?#\n(\\B)(?#end)"),
        case!(r"(?x:(?-x:#)(\B))"),
        case!(r"\B(?<!0)(?<!c)((?<!b))"),
    ];
    let haystacks = ["", "!", "a", "aa", r"\B", "B!", "\u{e9}\u{e9}"];
    let observations = evaluate(Engine::Python, &cases, &haystacks)
        .expect("Python compatibility oracle evaluates the fixtures");
    for (case, row) in cases.iter().zip(observations) {
        for (haystack, want) in haystacks.iter().zip(row) {
            assert_eq!(
                Some((case.eval)(haystack).core()),
                want,
                "pattern {:?} on {haystack:?}",
                case.pattern
            );
        }
    }
}

/// A driver that runs `script` under `sh`.
///
/// Every script drains stdin first. The request is written before the child is
/// waited on, so a script that exits without reading would sometimes make the
/// parent's `write_all` fail with `EPIPE` and sometimes not, depending on
/// whether the whole request fitted in the pipe buffer -- which would make these
/// tests report a different branch on a different day.
fn scripted(script: &str) -> Driver {
    Driver::new("sh", &["-c", &format!("cat >/dev/null; {script}")])
}

/// Two haystacks, so a wrong *column* count is distinguishable from a wrong
/// *row* count.
const HAYSTACKS: &[&str] = &["alpha", "beta"];

/// A well-formed response row for one haystack: matched nothing.
const EMPTY_SNAP: &str = r#"{"m":false,"f":null,"i":[],"c":null}"#;

fn err_for(script: &str, cases: usize) -> String {
    evaluate_with(
        &scripted(script),
        Engine::Node,
        &JS_CASES[..cases],
        HAYSTACKS,
    )
    .expect_err("the scripted driver should have produced a fault")
}

/// The scripted driver really does speak the protocol.
///
/// Without this the negative tests below are worthless: a harness in which
/// *every* script fails would pass all of them while proving only that `sh` is
/// not Node.
#[test]
fn a_scripted_driver_that_obeys_the_protocol_is_accepted() {
    let row = format!("[{EMPTY_SNAP},{EMPTY_SNAP}]");
    let out = evaluate_with(
        &scripted(&format!("echo '[{row},{row}]'")),
        Engine::Node,
        &JS_CASES[..2],
        HAYSTACKS,
    )
    .expect("a protocol-conforming response should parse");

    assert_eq!(out.len(), 2, "one row per case");
    assert_eq!(out[0].len(), 2, "one column per haystack");
    assert!(
        out[0][0].as_ref().is_some_and(|c| !c.is_match),
        "the reported verdict should survive the round trip"
    );
}

/// The rule that the response is the *last* non-empty line, not the only line.
///
/// It is load-bearing history: `dotnet run` used to put `MSBuild` diagnostics on
/// stdout ahead of the program's output, so a single new compiler warning in the
/// driver turned a passing sweep into an unparseable one. Running a built
/// assembly removed that source, but the rule stayed -- and nothing checked it.
#[test]
fn noise_before_the_response_is_ignored() {
    let row = format!("[{EMPTY_SNAP},{EMPTY_SNAP}]");
    let out = evaluate_with(
        &scripted(&format!("echo 'warning: something'; echo; echo '[{row}]'")),
        Engine::Node,
        &JS_CASES[..1],
        HAYSTACKS,
    )
    .expect("chatter before the response should be ignored");
    assert_eq!(out.len(), 1);
}

#[test]
fn a_driver_that_will_not_launch_is_reported() {
    let err = evaluate_with(
        &Driver::new("regexity-no-such-oracle-binary", &[]),
        Engine::Node,
        &JS_CASES[..1],
        HAYSTACKS,
    )
    .expect_err("a missing program cannot be spawned");
    assert!(
        err.contains("spawning") && err.contains("regexity-no-such-oracle-binary"),
        "the spawn failure should name the program it tried, got {err}"
    );
}

/// A non-zero exit must carry the child's stderr.
///
/// The diagnosis is always in stderr -- a stack trace, a syntax error in the
/// driver -- and an exit status alone says only that something went wrong.
#[test]
fn a_driver_that_exits_non_zero_reports_its_stderr() {
    let err = err_for("echo 'driver blew up' >&2; exit 3", 1);
    assert!(
        err.contains("exited with"),
        "the failure should name the exit, got {err}"
    );
    assert!(
        err.contains("driver blew up"),
        "the failure should carry the child's stderr, got {err}"
    );
}

#[test]
fn a_driver_that_writes_something_other_than_the_protocol_is_reported() {
    let err = err_for("echo 'this is not json'", 1);
    assert!(
        err.contains("parsing"),
        "the failure should name the parse, got {err}"
    );
    assert!(
        err.contains("this is not json"),
        "the failure should quote the stdout it could not parse, got {err}"
    );
}

/// A truncated response -- valid JSON as far as it goes, and cut off.
///
/// Distinct from the case above because it is what a driver killed mid-write
/// actually produces, and because it is the one a "does it start with `[`" check
/// would let through.
#[test]
fn a_truncated_response_is_reported() {
    let err = err_for(&format!("printf '[[{EMPTY_SNAP},'"), 1);
    assert!(
        err.contains("parsing"),
        "a truncated response should fail to parse, got {err}"
    );
}

/// A driver that writes nothing at all but exits cleanly.
///
/// This is the branch behind `response.unwrap_or_default()`: with no non-empty
/// line there is nothing to parse, and the empty string must be reported as a
/// protocol fault rather than silently deserialising to an empty result.
#[test]
fn a_silent_driver_is_reported_rather_than_read_as_an_empty_answer() {
    let err = err_for("exit 0", 1);
    assert!(
        err.contains("parsing"),
        "silence should be a protocol fault, got {err}"
    );
}

#[test]
fn a_response_with_the_wrong_number_of_rows_is_reported() {
    let row = format!("[{EMPTY_SNAP},{EMPTY_SNAP}]");
    let err = err_for(&format!("echo '[{row}]'"), 3);
    assert!(
        err.contains("1 case rows, expected 3"),
        "the failure should name both counts, got {err}"
    );
}

#[test]
fn a_response_with_the_wrong_number_of_columns_is_reported() {
    let err = err_for(&format!("echo '[[{EMPTY_SNAP}]]'"), 1);
    assert!(
        err.contains("1 haystack columns, expected 2"),
        "the failure should name both counts, got {err}"
    );
}

/// The seam must not have changed what the real sweeps run.
///
/// `evaluate` is `evaluate_with(&engine.driver()?, ...)`, so if `driver()`
/// returned something other than the interpreter and its script, every external
/// sweep would quietly stop testing what it says it tests -- and on a machine
/// without the interpreter it would skip instead of failing, so nothing would
/// say so.
#[test]
fn the_real_drivers_are_the_interpreters_they_claim_to_be() {
    for (engine, program, flag) in [
        (Engine::Node, "node", "-e"),
        (Engine::Python, "python3", "-c"),
    ] {
        let driver = engine.driver().expect("no build step for this engine");
        assert_eq!(driver.program, program);
        assert_eq!(
            driver.args.first().map(String::as_str),
            Some(flag),
            "{program}'s driver should arrive on the command line, not on stdin, \
             which both interpreters would read as source"
        );
        assert!(
            driver.args.len() == 2 && !driver.args[1].is_empty(),
            "{program}'s driver script should be the second argument"
        );
    }
    assert_eq!(
        Engine::Java
            .driver()
            .expect("java needs no build")
            .args
            .len(),
        1,
        "the Java driver is a single source file run by the source launcher"
    );
}
