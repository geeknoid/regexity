//! A check on the checker: pins the parse of `mutants.toml`'s `exclude_re` array.
//!
//! `.cargo/validate-exclusions.sh` is the only thing standing between a rotted
//! exclusion and a false "clean" mutation run. It embeds a Python parser of the
//! `exclude_re` array, and that parser has a failure mode it does not guard: it
//! bails out on a *total* failure (`no exclude_re entries found`) but says
//! nothing about a *partial* one. An entry that loses its trailing comma, gets
//! wrapped across two lines, or picks up a trailing comment simply stops being
//! seen -- and an exclusion that is never checked is exactly the silent dead
//! weight the script exists to find. The check would still print
//! "Every exclusion still suppresses something."
//!
//! Nothing else can notice, because `cargo mutants` applies `exclude_re`
//! silently and never reports an entry that matched nothing.
//!
//! So this test parses the same array with the same grammar and asserts three
//! things the shell script cannot assert about itself: that the count matches a
//! committed number, that the parse is *total* (every content line inside the
//! array is accounted for), and that every entry is a regex the script will be
//! able to compile when it runs. The last one matters because the script
//! discovers a bad pattern only at `re.search` time, in CI, after a full
//! `cargo mutants --list`.
//!
//! Written in Rust rather than as a shell fixture so it runs under plain
//! `cargo test` on every machine, including ones with no `cargo mutants`
//! installed -- which is every developer machine until someone runs the nightly
//! job by hand.

#![allow(clippy::panic, reason = "test code: a panic is the intended report")]

use std::fs;
use std::path::PathBuf;

use regex::Regex;

/// The number of `exclude_re` entries the repository is committed to.
///
/// Deliberately a hard-coded number and not a lower bound. Both directions are
/// interesting: an entry silently lost to a formatting slip is the bug this file
/// exists for, and an entry *added* without updating this constant is a claim
/// that some mutant is equivalent, which is exactly the kind of claim that
/// should not land without someone looking at it.
const EXPECTED_EXCLUSIONS: usize = 18;

fn config() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.cargo/mutants.toml")
        .canonicalize()
        .expect("the workspace's mutants.toml must exist");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
}

/// The body of the `exclude_re` array, sliced exactly as the shell script slices
/// it: from the opening `exclude_re = [` to the first line that is a bare `]`.
fn array_body(text: &str) -> &str {
    let (_, rest) = text
        .split_once("exclude_re = [")
        .expect("mutants.toml must declare an `exclude_re` array");
    rest.split_once("\n]")
        .expect("the `exclude_re` array must be closed by a `]` on its own line")
        .0
}

/// The shell script's entry grammar, transcribed.
///
/// The Python original is `^\s*(['"])(.*)\1,\s*$` -- a backreference, so that a
/// single-quoted entry must close with a single quote. The `regex` crate has no
/// backreferences by design, so the two quote styles are written out, which is
/// precisely what that backreference enumerates. A change to either side that is
/// not made to the other shows up as a count mismatch here.
fn entry_grammar() -> Regex {
    Regex::new(r#"(?m)^[^\S\n]*(?:'(.*)'|"(.*)"),[^\S\n]*$"#)
        .expect("the transcribed grammar must compile")
}

/// The pattern text of one matched entry, from whichever quote style matched.
fn entry_pattern<'h>(caps: &regex::Captures<'h>) -> &'h str {
    caps.get(1)
        .or_else(|| caps.get(2))
        .expect("one of the two quote styles must have matched")
        .as_str()
}

/// Lines inside the array that are neither blank nor a comment, i.e. the lines
/// that are *supposed* to be entries.
fn content_lines(body: &str) -> Vec<&str> {
    body.lines()
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .collect()
}

#[test]
fn the_exclusion_array_parses_to_the_committed_number_of_entries() {
    let text = config();
    let body = array_body(&text);
    let found = entry_grammar().captures_iter(body).count();
    assert_eq!(
        found, EXPECTED_EXCLUSIONS,
        "`.cargo/validate-exclusions.sh` will check {found} exclusions, not \
         {EXPECTED_EXCLUSIONS}. If an exclusion was deliberately added or \
         removed, update EXPECTED_EXCLUSIONS in the same commit and say why in \
         the message; if not, an entry has been reformatted into invisibility."
    );
}

#[test]
fn every_content_line_in_the_exclusion_array_is_parsed_as_an_entry() {
    let text = config();
    let body = array_body(&text);
    let grammar = entry_grammar();
    let unparsed: Vec<&str> = content_lines(body)
        .into_iter()
        .filter(|line| !grammar.is_match(line))
        .collect();
    assert!(
        unparsed.is_empty(),
        "these lines sit inside `exclude_re` but do not match the grammar \
         `.cargo/validate-exclusions.sh` parses with, so the script will skip \
         them silently and report the remaining exclusions as healthy:\n{}",
        unparsed.join("\n")
    );
}

#[test]
fn every_exclusion_is_a_regex_the_validator_can_compile() {
    let text = config();
    let body = array_body(&text);
    for caps in entry_grammar().captures_iter(body) {
        let pattern = entry_pattern(&caps);
        assert!(
            Regex::new(pattern).is_ok(),
            "`{pattern}` is not a valid regex; validate-exclusions.sh would fail \
             at `re.search` time, after a full `cargo mutants --list`"
        );
        // An exclusion is a claim about a specific mutant. An empty or
        // whitespace-only pattern matches every mutant listed and would silence
        // the entire run.
        assert!(
            !pattern.trim().is_empty(),
            "an empty exclusion pattern matches every mutant"
        );
    }
}

#[test]
fn the_config_still_carries_the_settings_the_exclusions_are_scoped_against() {
    let text = config();
    // Each exclusion was justified against a *workspace* mutation run: the
    // reasoning for several of them is that the differential corpus in
    // `regexity_tests` cannot distinguish the mutant. Drop `test_workspace` and
    // those justifications no longer describe what runs.
    assert!(
        text.contains("test_workspace = true"),
        "the exclusions are justified against a workspace-wide run"
    );
    // `validate-exclusions.sh` strips `exclude_re` and keeps these, so that the
    // unfiltered listing is the set cargo-mutants would otherwise consider
    // rather than every mutant in the tree.
    for glob in ["crates/regexity_tests/**", "crates/regexity_nostd_tests/**"] {
        assert!(
            text.contains(glob),
            "`{glob}` is missing from `exclude_globs`; the unfiltered listing \
             validate-exclusions.sh builds would grow the test crates' own \
             mutants and the exclusion counts it prints would change meaning"
        );
    }
}
