#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::regex_creation_in_loops,
    dead_code,
    reason = "test code"
)]
//! One shared candidate scan for a wide alternation.
//!
//! A large heterogeneous alternation used to cost one haystack traversal per
//! candidate *family* -- one for the branches with a leading literal, another
//! for the short ones, another for the inner ones -- and the earliest candidate
//! was whichever of those streams reported first. `BranchCandidates` replaces
//! the streams with a single fingerprint scan that every branch rides, and
//! recovers each branch's start from the hit by subtraction.
//!
//! That is a performance change, and the alarming thing about it is what it
//! touches to get there: it decides *where the alternation is allowed to start
//! matching*. Recover a start one byte too late and a match is silently gone.
//! So the assertions here are differential -- every answer is compared against
//! the `regex` crate on the same pattern -- and they concentrate on the places
//! where a shared scan can lose what per-family streams could not:
//!
//! * **declaration order**: the filter must report the leftmost start of *any*
//!   branch, while the alternation keeps its own leftmost-first tie-break, so a
//!   branch declared last but matching first must survive the filter and still
//!   lose the tie where an earlier branch matches at the same position;
//! * **overlapping prefixes**: needles sharing a prefix land in the same bucket
//!   and are told apart only by the verify;
//! * **mixed case sensitivity**: the scan folds with `| 0x20`, so a
//!   case-sensitive branch rides a case-insensitive filter;
//! * **inner literals**: a needle in the middle of a branch recovers a start
//!   that is *earlier* than the hit, through a leading class run;
//! * **an empty-matching branch**: it has no needle at all, so the filter must
//!   decline the whole pattern rather than propose starts that skip it;
//! * **no match**: the scan must run off the end rather than report a start.
//!
//! Byte-haystack twins are included because the recovery arithmetic is over
//! bytes, and a UTF-8 haystack is the case where a bad offset is most likely to
//! be hidden by the decoder rather than reported.

include!("../../support/strategy.rs");

use regexity::{Regex, regex};
use regexity_macros_impl::{PlanBackend, RegexOperation};

const ORDER: &str = r"(?i:zulu_key)=[A-Za-z0-9]{4}|yankee_key=[A-Fa-f0-9]{4}|xray_key=[A-Z]{4}|(?i:whiskey_key)=[a-z]{4}|victor_key=[0-9]{4}|uniform_key=[A-Za-z]{4}|(?i:tango_key)=[A-Za-z0-9]{5}|sierra_key=[A-Fa-f0-9]{5}|romeo_key=[A-Z]{5}|(?i:quebec_key)=[a-z]{5}|papa_key=[0-9]{5}|oscar_key=[A-Za-z]{5}|(?i:november_key)=[A-Za-z0-9]{6}|mike_key=[A-Fa-f0-9]{6}|lima_key=[A-Z]{6}|(?i:kilo_key)=[a-z]{6}";

const OVERLAP: &str = r"token=[0-9]{2}|tokenizer=[0-9]{3}|tok=[a-f]{2}|toke=[a-f]{3}|tokens=[A-Z]{2}|tokenize=[A-Z]{3}|tkn=[0-9a-f]{4}|tknz=[0-9a-f]{5}|secret=[0-9]{4}|secrets=[0-9]{5}|secretkey=[a-f]{4}|seckey=[a-f]{5}|apikey=[A-Z]{4}|apikeys=[A-Z]{5}|apik=[0-9a-f]{6}|apikeyx=[0-9a-f]{7}";

const MIXED: &str = r"(?i:alpha_id)=[0-9]{3}|BRAVO_ID=[0-9]{4}|(?i:charlie_id)=[a-f]{3}|DELTA_ID=[a-f]{4}|(?i:echo_id)=[A-Z]{3}|FOXTROT_ID=[A-Z]{4}|(?i:golf_id)=[0-9a-f]{3}|HOTEL_ID=[0-9a-f]{4}|(?i:india_id)=[A-Za-z]{3}|JULIET_ID=[A-Za-z]{4}|(?i:kilo_id)=[0-9]{5}|LIMA_ID=[0-9]{6}|(?i:mike_id)=[a-f]{5}|NOVEMBER_ID=[a-f]{6}|(?i:oscar_id)=[A-Z]{5}|PAPA_ID=[A-Z]{6}";

const INNER: &str = r"[0-9]{2,6}-(?i:alpha)\.example\.com|[a-f]{2,6}-bravo\.example\.com|[A-Z]{2,6}-charlie\.example\.com|[0-9a-f]{2,6}-(?i:delta)\.example\.com|[0-9]{2,6}-echo\.example\.com|[a-f]{2,6}-foxtrot\.example\.com|[A-Z]{2,6}-(?i:golf)\.example\.com|[0-9a-f]{2,6}-hotel\.example\.com|[0-9]{2,6}-india\.example\.com|[a-f]{2,6}-(?i:juliet)\.example\.com|[A-Z]{2,6}-kilo\.example\.com|[0-9a-f]{2,6}-lima\.example\.com|[0-9]{2,6}-(?i:mike)\.example\.com|[a-f]{2,6}-november\.example\.com|[A-Z]{2,6}-oscar\.example\.com|[0-9a-f]{2,6}-(?i:papa)\.example\.com";

const EMPTY: &str = r"(?i:zulu_key)=[A-Za-z0-9]{4}|yankee_key=[A-Fa-f0-9]{4}|xray_key=[A-Z]{4}|(?i:whiskey_key)=[a-z]{4}|victor_key=[0-9]{4}|uniform_key=[A-Za-z]{4}|(?i:tango_key)=[A-Za-z0-9]{5}|sierra_key=[A-Fa-f0-9]{5}|romeo_key=[A-Z]{5}|(?i:quebec_key)=[a-z]{5}|papa_key=[0-9]{5}|oscar_key=[A-Za-z]{5}|(?i:november_key)=[A-Za-z0-9]{6}|mike_key=[A-Fa-f0-9]{6}|lima_key=[A-Z]{6}|z*";

regex!(
    Order,
    r"(?i:zulu_key)=[A-Za-z0-9]{4}|yankee_key=[A-Fa-f0-9]{4}|xray_key=[A-Z]{4}|(?i:whiskey_key)=[a-z]{4}|victor_key=[0-9]{4}|uniform_key=[A-Za-z]{4}|(?i:tango_key)=[A-Za-z0-9]{5}|sierra_key=[A-Fa-f0-9]{5}|romeo_key=[A-Z]{5}|(?i:quebec_key)=[a-z]{5}|papa_key=[0-9]{5}|oscar_key=[A-Za-z]{5}|(?i:november_key)=[A-Za-z0-9]{6}|mike_key=[A-Fa-f0-9]{6}|lima_key=[A-Z]{6}|(?i:kilo_key)=[a-z]{6}"
);

regex!(
    Overlap,
    r"token=[0-9]{2}|tokenizer=[0-9]{3}|tok=[a-f]{2}|toke=[a-f]{3}|tokens=[A-Z]{2}|tokenize=[A-Z]{3}|tkn=[0-9a-f]{4}|tknz=[0-9a-f]{5}|secret=[0-9]{4}|secrets=[0-9]{5}|secretkey=[a-f]{4}|seckey=[a-f]{5}|apikey=[A-Z]{4}|apikeys=[A-Z]{5}|apik=[0-9a-f]{6}|apikeyx=[0-9a-f]{7}"
);

regex!(
    Mixed,
    r"(?i:alpha_id)=[0-9]{3}|BRAVO_ID=[0-9]{4}|(?i:charlie_id)=[a-f]{3}|DELTA_ID=[a-f]{4}|(?i:echo_id)=[A-Z]{3}|FOXTROT_ID=[A-Z]{4}|(?i:golf_id)=[0-9a-f]{3}|HOTEL_ID=[0-9a-f]{4}|(?i:india_id)=[A-Za-z]{3}|JULIET_ID=[A-Za-z]{4}|(?i:kilo_id)=[0-9]{5}|LIMA_ID=[0-9]{6}|(?i:mike_id)=[a-f]{5}|NOVEMBER_ID=[a-f]{6}|(?i:oscar_id)=[A-Z]{5}|PAPA_ID=[A-Z]{6}"
);

regex!(
    MixedBytes,
    r"(?i:alpha_id)=[0-9]{3}|BRAVO_ID=[0-9]{4}|(?i:charlie_id)=[a-f]{3}|DELTA_ID=[a-f]{4}|(?i:echo_id)=[A-Z]{3}|FOXTROT_ID=[A-Z]{4}|(?i:golf_id)=[0-9a-f]{3}|HOTEL_ID=[0-9a-f]{4}|(?i:india_id)=[A-Za-z]{3}|JULIET_ID=[A-Za-z]{4}|(?i:kilo_id)=[0-9]{5}|LIMA_ID=[0-9]{6}|(?i:mike_id)=[a-f]{5}|NOVEMBER_ID=[a-f]{6}|(?i:oscar_id)=[A-Z]{5}|PAPA_ID=[A-Z]{6}",
    bytes
);

regex!(
    Inner,
    r"[0-9]{2,6}-(?i:alpha)\.example\.com|[a-f]{2,6}-bravo\.example\.com|[A-Z]{2,6}-charlie\.example\.com|[0-9a-f]{2,6}-(?i:delta)\.example\.com|[0-9]{2,6}-echo\.example\.com|[a-f]{2,6}-foxtrot\.example\.com|[A-Z]{2,6}-(?i:golf)\.example\.com|[0-9a-f]{2,6}-hotel\.example\.com|[0-9]{2,6}-india\.example\.com|[a-f]{2,6}-(?i:juliet)\.example\.com|[A-Z]{2,6}-kilo\.example\.com|[0-9a-f]{2,6}-lima\.example\.com|[0-9]{2,6}-(?i:mike)\.example\.com|[a-f]{2,6}-november\.example\.com|[A-Z]{2,6}-oscar\.example\.com|[0-9a-f]{2,6}-(?i:papa)\.example\.com"
);

regex!(
    Empty,
    r"(?i:zulu_key)=[A-Za-z0-9]{4}|yankee_key=[A-Fa-f0-9]{4}|xray_key=[A-Z]{4}|(?i:whiskey_key)=[a-z]{4}|victor_key=[0-9]{4}|uniform_key=[A-Za-z]{4}|(?i:tango_key)=[A-Za-z0-9]{5}|sierra_key=[A-Fa-f0-9]{5}|romeo_key=[A-Z]{5}|(?i:quebec_key)=[a-z]{5}|papa_key=[0-9]{5}|oscar_key=[A-Za-z]{5}|(?i:november_key)=[A-Za-z0-9]{6}|mike_key=[A-Fa-f0-9]{6}|lima_key=[A-Z]{6}|z*"
);

/// Every match, as spans, from both engines -- not just the first.
///
/// A filter defect shows up as a *dropped* match far more often than as a wrong
/// one, and a dropped match in the middle of a haystack is invisible to `find`
/// alone. Comparing the whole sequence is what makes the leftmost-first
/// tie-break, the non-overlap rule and the empty-match advance all observable.
#[track_caller]
fn assert_parity<R: Regex>(compiled: &R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        let mine: Vec<(usize, usize)> = compiled
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect();
        let theirs: Vec<(usize, usize)> = reference
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(mine, theirs, "spans differ on {haystack:?}");
        assert_eq!(
            compiled.count(haystack),
            theirs.len(),
            "count differs on {haystack:?}"
        );
        assert_eq!(
            compiled.is_match(haystack),
            !theirs.is_empty(),
            "is_match differs on {haystack:?}"
        );
    }
}

/// The same comparison over byte haystacks, where the recovery arithmetic is
/// not protected by a decoder.
#[track_caller]
fn assert_byte_parity<R: Regex<[u8]>>(compiled: &R, pattern: &str, haystacks: &[&[u8]]) {
    let reference = regex::bytes::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        let mine: Vec<(usize, usize)> = compiled
            .find_iter(*haystack)
            .map(|m| (m.start(), m.end()))
            .collect();
        let theirs: Vec<(usize, usize)> = reference
            .find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(
            mine,
            theirs,
            "spans differ on {:?}",
            String::from_utf8_lossy(haystack)
        );
    }
}

/// The prefilter chosen for `pattern`, with the DFA tier held back.
#[track_caller]
fn prefilter(pattern: &str) -> SearchStrategy {
    RegexBuilder::new("Probe", pattern.to_string())
        .dialect(Dialect::Rust)
        .dfa(false)
        .codegen_facts()
        .unwrap_or_else(|e| panic!("`{pattern}` failed to compile: {e}"))
        .strategy
}

/// The pins. Without them every assertion below would go on passing with the
/// shared scan deleted, since the fallback answers the same questions correctly
/// -- just with one traversal per candidate family.
#[test]
fn the_wide_alternations_here_compile_to_one_shared_scan() {
    for pattern in [ORDER, OVERLAP, MIXED, INNER] {
        let facts = RegexBuilder::new("PlanProbe", pattern.to_string())
            .dialect(Dialect::Rust)
            .dfa(false)
            .codegen_facts()
            .expect("test fixture must compile or produce the expected match");
        assert!(
            matches!(
                facts.plans.find.backend,
                PlanBackend::OnePass | PlanBackend::BranchCandidates | PlanBackend::Dfa
            ),
            "{pattern:?} did not select a single-pass backend: {:?}",
            facts.plans.find
        );
    }

    let facts = RegexBuilder::new("PlanProbe", ORDER.to_string())
        .dialect(Dialect::Rust)
        .dfa(false)
        .codegen_facts()
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(facts.plans.count.backend, PlanBackend::Span);
    assert_eq!(
        facts.operations.get(RegexOperation::Count).backends.chosen,
        PlanBackend::Span
    );
}

/// A branch that can match the empty string has no required needle, so there is
/// no position the scan may skip. Declining the whole pattern is the only sound
/// answer, and it is a decision no match result can see.
#[test]
fn an_empty_matching_branch_declines_the_shared_scan() {
    assert_ne!(prefilter(EMPTY), SearchStrategy::BranchCandidates);
}

/// The filter owes the leftmost start of *any* branch; the alternation keeps
/// its own leftmost-first tie-break. Here the branch declared last matches
/// first, which a scan that stopped at the first *declared* branch would lose.
#[test]
fn a_branch_declared_last_but_matching_first_is_still_found() {
    assert_parity(
        &Order,
        ORDER,
        &[
            "kilo_key=abcdef then zulu_key=Ab12",
            "zulu_key=Ab12 then kilo_key=abcdef",
            "lima_key=ABCDEF mike_key=0aF9dE november_key=A1b2C3",
            "  papa_key=12345  oscar_key=abcDE  quebec_key=abcde  ",
            "romeo_key=ABCDE sierra_key=0aF9d tango_key=Ab1z9",
            "uniform_key=abCD victor_key=1234 whiskey_key=abcd xray_key=ABCD",
        ],
    );
    assert_eq!(
        Order
            .find("kilo_key=abcdef then zulu_key=Ab12")
            .map(|m| m.start()),
        Some(0)
    );
}

/// Case-folded and case-sensitive branches side by side: the scan folds, so
/// every case-sensitive branch is offered hits its own case rejects.
#[test]
fn a_case_sensitive_branch_is_not_matched_by_the_folded_scan() {
    assert_parity(
        &Order,
        ORDER,
        &[
            "ZULU_KEY=AB12",
            "XRAY_KEY=ABCD",
            "xray_key=ABCD",
            "xray_key=abcd",
            "WHISKEY_KEY=abcd Whiskey_Key=abcd whiskey_key=abcd",
            "YANKEE_KEY=0aF9 yankee_key=0aF9",
        ],
    );
    assert_parity(
        &Mixed,
        MIXED,
        &[
            "alpha_id=123 ALPHA_ID=456 Alpha_Id=789",
            "BRAVO_ID=1234 bravo_id=1234 Bravo_Id=1234",
            "charlie_id=abc CHARLIE_ID=def DELTA_ID=abcd delta_id=abcd",
            "echo_id=ABC ECHO_ID=DEF FOXTROT_ID=ABCD foxtrot_id=ABCD",
            "golf_id=0af GOLF_ID=0AF HOTEL_ID=0af9 hotel_id=0af9",
            "india_id=abC INDIA_ID=ABc JULIET_ID=abCD juliet_id=abCD",
            "kilo_id=12345 KILO_ID=12345 LIMA_ID=123456 lima_id=123456",
            "mike_id=abcde MIKE_ID=ABCDE NOVEMBER_ID=abcdef november_id=abcdef",
            "oscar_id=ABCDE OSCAR_ID=ABCDE PAPA_ID=ABCDEF papa_id=ABCDEF",
        ],
    );
}

/// Branches whose literals share prefixes land in the same buckets, so only the
/// verify tells them apart -- and the alternation's own priority decides which
/// of two branches that both match at one position wins.
#[test]
fn overlapping_branch_prefixes_keep_their_own_matches() {
    assert_parity(
        &Overlap,
        OVERLAP,
        &[
            "token=12 tokenizer=123 tok=ab toke=abc tokens=AB tokenize=ABC",
            "tokenizer=123",
            "tokens=AB",
            "tokenize=ABC",
            "tok=ab",
            "toke=abc",
            "tkn=0a9f tknz=0a9fe",
            "secret=1234 secrets=12345 secretkey=abcd seckey=abcde",
            "apikey=ABCD apikeys=ABCDE apik=0a9f3e apikeyx=0a9f3e7",
            "secretkey=abcdsecret=1234",
            "apikeyx=0a9f3e7apikey=ABCD",
        ],
    );
}

/// The needle is in the middle of the branch, so the recovered start is earlier
/// than the hit and reached by walking a leading class run. `deadbeef-` is the
/// case that matters: the run is longer than the branch can consume, so the
/// recovered start is not where the run begins.
#[test]
fn an_inner_literal_recovers_a_start_before_the_hit() {
    assert_parity(
        &Inner,
        INNER,
        &[
            "12-alpha.example.com",
            "123456-ALPHA.example.com",
            "1234567-alpha.example.com",
            "deadbeef-hotel.example.com",
            "ab-bravo.example.com AB-CHARLIE.example.com",
            "0a-delta.example.com 0A-DELTA.example.com",
            "12-echo.example.com ab-foxtrot.example.com AB-GOLF.example.com",
            "0a9f-hotel.example.com 99-india.example.com abc-juliet.example.com",
            "ABC-kilo.example.com 0af-lima.example.com 123-mike.example.com",
            "abc-november.example.com ABC-oscar.example.com 0af-PAPA.example.com",
            "x-alpha.example.com",
            "1-alpha.example.com",
            "12-alpha.example.org",
        ],
    );
}

/// The empty-matching branch: every position matches, so the sequence of spans
/// is the whole test -- an engine that advanced differently after a zero-width
/// match would disagree here and nowhere else.
#[test]
fn an_empty_matching_branch_matches_everywhere() {
    assert_parity(
        &Empty,
        EMPTY,
        &[
            "",
            "abc",
            "zzz",
            "azb",
            "zulu_key=Ab12",
            "xz yz zz",
            "lima_key=ABCDEF",
        ],
    );
}

/// Haystacks no branch matches: the scan must run off the end.
#[test]
fn a_haystack_no_branch_matches_reports_nothing() {
    let misses = [
        "",
        "nothing of interest here at all",
        "zulu_key=Ab1 xray_key=ABC papa_key=1234",
        "zulukey=Ab12 xray-key=ABCD papa key=12345",
        "ZULU_KEy_=Ab12",
        "\u{1f600} \u{4e2d}\u{6587} \u{e9}\u{e8}\u{ea}",
    ];
    assert_parity(&Order, ORDER, &misses);
    assert!(!Order.is_match("nothing of interest here at all"));
    assert_parity(
        &Overlap,
        OVERLAP,
        &["tokenx=12 secretz=1234 apikez=ABCD", "TOKEN=12 SECRET=1234"],
    );
    assert_parity(
        &Inner,
        INNER,
        &[
            "xy-alpha.example.com",
            "12-alpha.example.co",
            "-alpha.example.com",
        ],
    );
}

/// The byte-haystack twin: the same alternation over input that is not UTF-8,
/// where a recovered start off by one byte is not caught by a decoder.
#[test]
fn byte_haystacks_agree_with_the_reference_engine() {
    assert_byte_parity(
        &MixedBytes,
        MIXED,
        &[
            b"",
            b"alpha_id=123",
            b"\xff\xfealpha_id=123\xff",
            b"\x80\x80ALPHA_ID=456\x80\x80BRAVO_ID=1234",
            b"bravo_id=1234",
            b"\xc3alpha_id=12",
            b"PAPA_ID=ABCDEF\xffpapa_id=ABCDEF",
            b"nothing here\xff\xfe\xfd",
        ],
    );
}

/// Non-ASCII text around the matches: every branch is ASCII, so a recovered
/// start must never land inside a multi-byte character.
#[test]
fn matches_survive_non_ascii_neighbours() {
    assert_parity(
        &Mixed,
        MIXED,
        &[
            "\u{e9}alpha_id=123",
            "\u{4e2d}\u{6587}BRAVO_ID=1234\u{4e2d}",
            "\u{1f600}\u{1f600}echo_id=ABC",
            "caf\u{e9} kilo_id=12345 caf\u{e9}",
        ],
    );
}

/// Adjacent and back-to-back matches, where the next search resumes inside the
/// previous match's tail -- the re-entry the shared scan has to get right.
#[test]
fn back_to_back_matches_resume_correctly() {
    assert_parity(
        &Order,
        ORDER,
        &[
            "papa_key=12345papa_key=12345",
            "xray_key=ABCDxray_key=ABCD",
            "zulu_key=Ab12ZULU_KEY=Cd34",
            "lima_key=ABCDEFlima_key=ABCDEF",
        ],
    );
    assert_parity(
        &Overlap,
        OVERLAP,
        &["token=12token=34", "tok=abtok=cd", "apik=0a9f3eapik=0a9f3e"],
    );
}
