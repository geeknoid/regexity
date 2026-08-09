#![allow(missing_docs, reason = "dialect conditional runtime regressions")]

use std::process::Command;

use regexity::{Regex, regex};
use regexity_macros_impl::{PlanBackend, RegexBuilder, dialect::Dialect};

type Slots = Vec<Option<(usize, usize)>>;
type Cases = &'static [(&'static str, &'static str)];

// Each row contains every successful Python 3.12.15 re.match(text, pos),
// including overlaps, with all group spans converted to UTF-8 byte offsets.
// The ignored audit below reruns the real interpreter against these snapshots.
const NUMERIC: Cases = &[
    ("", ""),
    ("ac!ac", "0:2,0:2;3:5,3:5"),
    ("ab!ab", ""),
    ("\u{e9}ac!\u{1f980}ac", "2:4,2:4;9:11,9:11"),
    ("aac", "1:3,1:3"),
    ("a", ""),
    ("acac", "0:2,0:2;2:4,2:4"),
];
const REPEAT: Cases = &[
    ("acab", "0:4,2:4"),
    ("acabab", "0:6,4:6"),
    ("acac", "0:2,0:2;2:4,2:4"),
    ("abac", "2:4,2:4"),
    ("acabac", "0:4,2:4;4:6,4:6"),
    ("acababab", "0:6,4:6"),
    ("\u{e9}acab!ac", "2:6,4:6;7:9,7:9"),
    ("acac!acac", "0:2,0:2;2:4,2:4;5:7,5:7;7:9,7:9"),
];
const LAZY: Cases = &[
    ("acab", "0:2,0:2"),
    ("acabab", "0:2,0:2"),
    ("acac", "0:2,0:2;2:4,2:4"),
    ("abac", "2:4,2:4"),
    ("acabac", "0:2,0:2;4:6,4:6"),
    ("\u{e9}acab!ac", "2:4,2:4;7:9,7:9"),
];
const INNER_CLOSED: Cases = &[
    ("", ""),
    ("abc", "0:3,0:3,1:2"),
    ("abd", ""),
    ("abc!abc", "0:3,0:3,1:2;4:7,4:7,5:6"),
    ("\u{e9}abc!\u{1f980}abc", "2:5,2:5,3:4;10:13,10:13,11:12"),
];
const OUTER_CLOSED: Cases = &[
    ("", ""),
    ("abc", "0:3,0:1,1:3"),
    ("abd", ""),
    ("abc!abc", "0:3,0:1,1:3;4:7,4:5,5:7"),
    ("\u{e9}abc!\u{1f980}abc", "2:5,2:3,3:5;10:13,10:11,11:13"),
];
const BOTH_OPEN: Cases = &[
    ("", ""),
    ("abdf", "0:4,0:4,1:3"),
    ("abce", ""),
    ("abde", ""),
    ("abcdf", ""),
    ("abdf!abdf", "0:4,0:4,1:3;5:9,5:9,6:8"),
    ("\u{e9}abdf!\u{1f980}abdf", "2:6,2:6,3:5;11:15,11:15,12:14"),
];
const MIXED: Cases = &[
    ("", ""),
    ("abcf", "0:4,0:4,1:2"),
    ("abce", ""),
    ("abdf", ""),
    ("abcf!abcf", "0:4,0:4,1:2;5:9,5:9,6:7"),
    ("\u{e9}abcf", "2:6,2:6,3:4"),
];
const EMPTY_CLOSED: Cases = &[
    ("", ""),
    ("ab!ab", "0:2,0:0,0:2;3:5,3:3,3:5"),
    ("ac!ac", ""),
    ("\u{e9}ab!\u{1f980}ab", "2:4,2:2,2:4;9:11,9:9,9:11"),
    ("aab", "1:3,1:1,1:3"),
];
const SELF: Cases = &[
    ("", ""),
    ("c!c", "0:1,0:1;2:3,2:3"),
    ("b", ""),
    ("cc", "0:1,0:1;1:2,1:2"),
    ("\u{e9}c!\u{1f980}c", "2:3,2:3;8:9,8:9"),
];
const IMPLICIT: Cases = &[
    ("", ""),
    ("a", "0:1,0:1"),
    ("ab!ac", "0:1,0:1;3:4,3:4"),
    ("\u{e9}a!\u{1f980}a", "2:3,2:3;8:9,8:9"),
    ("aaa", "0:1,0:1;1:2,1:2;2:3,2:3"),
];
const OPTIONAL: Cases = &[
    ("", ""),
    ("ab!c", "0:2,0:2,0:1;3:4,3:4,_"),
    ("ac", "1:2,1:2,_"),
    ("abc", "0:2,0:2,0:1;2:3,2:3,_"),
    ("\u{e9}ab!\u{1f980}c", "2:4,2:4,2:3;9:10,9:10,_"),
    ("aabcc", "1:3,1:3,1:2;3:4,3:4,_;4:5,4:5,_"),
];
const ROLLBACK: Cases = &[
    ("", ""),
    ("acx!ac", "0:3,0:2;4:6,_"),
    ("ac!ac", "0:2,_;3:5,_"),
    ("abx", ""),
    ("acx!acx", "0:3,0:2;4:7,4:6"),
    ("\u{e9}acx!\u{1f980}ac", "2:5,2:4;10:12,_"),
];
const LOOK: Cases = &[
    ("", ""),
    ("ac!ac", "0:2,0:2;3:5,3:5"),
    ("ab!ab", ""),
    ("\u{e9}ac!\u{1f980}ac", "2:4,2:4;9:11,9:11"),
    ("aac", "1:3,1:3"),
];
const NEGATIVE: Cases = &[
    ("", ""),
    ("ac!ac", ""),
    ("ab!ab", "0:2,_;3:5,_"),
    ("\u{e9}ab!\u{1f980}ac", "2:4,_"),
    ("aac", "0:2,_"),
];
const BACKREF: Cases = &[
    ("", ""),
    ("acac", "0:4,0:2"),
    ("abab", ""),
    ("acac!acac", "0:4,0:2;5:9,5:7"),
    ("\u{e9}acac!\u{1f980}acac", "2:6,2:4;11:15,11:13"),
    ("acacab", "0:4,0:2"),
];
// Independently queried against libpcre2-8 10.48, not inferred from Python.
const RECURSIVE_PCRE: Cases = &[
    ("", ""),
    ("ac!ac", "0:2,0:2;3:5,3:5"),
    ("ab!ab", ""),
    ("acac", "0:4,0:4;2:4,2:4"),
    ("acacac", "0:6,0:6;2:6,2:6;4:6,4:6"),
    ("acab", "0:2,0:2"),
    ("acc", "0:2,0:2"),
    ("acabac", "0:2,0:2;4:6,4:6"),
    ("\u{e9}acac!\u{1f980}ac", "2:6,2:6;4:6,4:6;11:13,11:13"),
];
// Actual .NET 8 RTL: group 1 is not completed when group 2 tests it.
const DOTNET_RTL: Cases = &[
    ("abc!abc", ""),
    ("abd!abd", "0:3,0:1,1:3;4:7,4:5,5:7"),
    ("", ""),
];

fn decode(snapshot: &str) -> Vec<Slots> {
    if snapshot.is_empty() {
        return Vec::new();
    }
    snapshot
        .split(';')
        .map(|matched| {
            matched
                .split(',')
                .map(|slot| {
                    if slot == "_" {
                        None
                    } else {
                        let (start, end) = slot.split_once(':').expect("oracle span");
                        Some((
                            start.parse().expect("oracle start"),
                            end.parse().expect("oracle end"),
                        ))
                    }
                })
                .collect()
        })
        .collect()
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn slots(captures: regexity::Captures<'_, str>) -> Slots {
    captures
        .iter()
        .map(|m| m.map(|m| (m.start(), m.end())))
        .collect()
}

fn overall(captures: &Slots) -> (usize, usize) {
    captures[0].expect("oracle whole match")
}

fn nonoverlapping(candidates: &[Slots]) -> Vec<Slots> {
    let mut end = 0;
    candidates
        .iter()
        .filter(|candidate| {
            let (start, next_end) = overall(candidate);
            assert!(start < next_end, "these oracle fixtures must consume input");
            if start < end {
                false
            } else {
                end = next_end;
                true
            }
        })
        .cloned()
        .collect()
}

fn selected(matches: &[Slots], limit: usize, rtl: bool) -> &[Slots] {
    if rtl {
        &matches[matches.len().saturating_sub(limit)..]
    } else {
        &matches[..matches.len().min(limit)]
    }
}

fn replacement(text: &str, matches: &[Slots], limit: usize, rtl: bool) -> String {
    let mut output = String::new();
    let mut end = 0;
    for captures in selected(matches, limit, rtl) {
        let (start, next_end) = overall(captures);
        output.push_str(&text[end..start]);
        output.push('<');
        for slot in 0..4 {
            if slot > 0 {
                output.push('|');
            }
            if let Some(Some((start, end))) = captures.get(slot) {
                output.push_str(&text[*start..*end]);
            }
        }
        output.push('>');
        end = next_end;
    }
    output.push_str(&text[end..]);
    output
}

fn split<'h>(text: &'h str, matches: &[Slots], limit: usize) -> Vec<&'h str> {
    if limit == 0 {
        return Vec::new();
    }
    let mut output = Vec::new();
    let mut end = 0;
    // Regexity splits its normal left-to-right public match iterator.
    for captures in selected(matches, limit - 1, false) {
        let (start, next_end) = overall(captures);
        output.push(&text[end..start]);
        end = next_end;
    }
    output.push(&text[end..]);
    output
}

fn route<R: Regex>(ours: &R, dialect: Dialect) {
    let (tokens, facts) = RegexBuilder::new("ConditionalRoute", ours.as_str())
        .dialect(dialect)
        .right_to_left(R::RIGHT_TO_LEFT)
        .force_backend(PlanBackend::Cps)
        .build_reporting()
        .expect("conditional fixture compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps, "{}", ours.as_str());
    assert_eq!(facts.plans.captures.backend, PlanBackend::Cps);
    assert!(tokens.to_string().contains("capopen"));
}

#[expect(
    clippy::too_many_lines,
    reason = "the test keeps its table fixture and all dependent assertions together"
)]
#[track_caller]
fn check<R: Regex>(ours: &R, text: &str, snapshot: &str) {
    let candidates = decode(snapshot);
    let matches = nonoverlapping(&candidates);
    let first = if R::RIGHT_TO_LEFT {
        matches.last()
    } else {
        matches.first()
    };
    let context = format!("{}/{text:?}", ours.as_str());
    assert_eq!(
        ours.captures_iter(text).map(slots).collect::<Vec<_>>(),
        matches,
        "{context}"
    );
    assert_eq!(
        ours.find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        matches.iter().map(overall).collect::<Vec<_>>(),
        "{context}"
    );
    assert_eq!(ours.count(text), matches.len(), "{context}");
    assert_eq!(
        ours.count_span_bytes(text),
        matches
            .iter()
            .map(|m| {
                let (s, e) = overall(m);
                e - s
            })
            .sum::<usize>(),
        "{context}"
    );
    assert_eq!(ours.is_match(text), !matches.is_empty(), "{context}");
    assert_eq!(ours.captures(text).map(slots), first.cloned(), "{context}");
    assert_eq!(
        ours.find(text).map(|m| (m.start(), m.end())),
        first.map(overall),
        "{context}"
    );
    let mut locations = ours.capture_locations();
    assert_eq!(
        ours.captures_read(&mut locations, text)
            .map(|m| (m.start(), m.end())),
        first.map(overall),
        "{context}"
    );
    let offsets = text
        .char_indices()
        .map(|(at, _)| at)
        .chain([text.len()])
        .collect::<Vec<_>>();
    for at in offsets.iter().chain(offsets.iter().rev()).copied() {
        let expected = if R::RIGHT_TO_LEFT {
            candidates.iter().rev().find(|m| overall(m).1 <= at)
        } else {
            candidates.iter().find(|m| overall(m).0 >= at)
        };
        assert_eq!(
            ours.captures_at(text, at).map(slots).as_ref(),
            expected,
            "{context}/{at}"
        );
        assert_eq!(
            ours.find_at(text, at).map(|m| (m.start(), m.end())),
            expected.map(overall),
            "{context}/{at}"
        );
        assert_eq!(
            ours.is_match_at(text, at),
            expected.is_some(),
            "{context}/{at}"
        );
        assert_eq!(
            ours.captures_read_at(&mut locations, text, at)
                .map(|m| (m.start(), m.end())),
            expected.map(overall),
            "{context}/{at}"
        );
        if let Some(expected) = expected {
            assert_eq!(locations.len(), expected.len(), "{context}/{at}");
            for (slot, expected) in expected.iter().enumerate() {
                assert_eq!(locations.get(slot), *expected, "{context}/{at}/slot={slot}");
            }
        }
    }
    let template = "<${0}|${1}|${2}|${3}>";
    assert_eq!(
        ours.replace(text, template),
        replacement(text, &matches, 1, R::RIGHT_TO_LEFT),
        "{context}"
    );
    assert_eq!(
        ours.replace_all(text, template),
        replacement(text, &matches, usize::MAX, R::RIGHT_TO_LEFT),
        "{context}"
    );
    assert_eq!(
        ours.split(text).collect::<Vec<_>>(),
        split(text, &matches, usize::MAX),
        "{context}"
    );
    for limit in [0, 1, 2, 4] {
        assert_eq!(
            ours.replacen(text, limit, template),
            replacement(text, &matches, limit, R::RIGHT_TO_LEFT),
            "{context}/limit={limit}"
        );
        assert_eq!(
            ours.splitn(text, limit).collect::<Vec<_>>(),
            split(text, &matches, limit),
            "{context}/limit={limit}"
        );
    }
}

macro_rules! fixture {
    ($test:ident, $matcher:ident, $pattern:literal, $cases:ident) => {
        regex!($matcher, $pattern, dialect = Python, force_backend = Cps);
        impl $matcher {
            const CASES: Cases = $cases;
        }
        #[test]
        fn $test() {
            route(&$matcher, Dialect::Python);
            for &(text, snapshot) in $matcher::CASES {
                check(&$matcher, text, snapshot);
            }
        }
    };
}

fixture!(
    numeric_open_group_is_not_completed,
    Numeric,
    r"(a(?(1)b|c))",
    NUMERIC
);
fixture!(
    named_open_group_is_not_completed,
    Named,
    r"(?P<g>a(?(g)b|c))",
    NUMERIC
);
fixture!(
    previous_iteration_completed_group_remains_visible,
    Repeat,
    r"(a(?(1)b|c)){1,3}",
    REPEAT
);
fixture!(
    named_previous_iteration_completed_group_remains_visible,
    NamedRepeat,
    r"(?P<g>a(?(g)b|c)){1,3}",
    REPEAT
);
fixture!(
    lazy_iteration_does_not_reuse_another_search_capture,
    Lazy,
    r"(a(?(1)b|c)){1,3}?",
    LAZY
);
fixture!(
    completed_inner_group_selects_yes,
    InnerClosed,
    r"(a(b)(?(2)c|d))",
    INNER_CLOSED
);
fixture!(
    completed_outer_group_selects_yes_inside_open_inner,
    OuterClosed,
    r"(a)(b(?(1)c|d))",
    OUTER_CLOSED
);
fixture!(
    both_open_groups_select_no,
    BothOpen,
    r"(a(b(?(2)c|d))(?(1)e|f))",
    BOTH_OPEN
);
fixture!(
    named_closed_inner_and_open_outer_are_distinct,
    Mixed,
    r"(?P<g>a(?P<inner>b)(?(inner)c|d)(?(g)e|f))",
    MIXED
);
fixture!(
    completed_empty_group_still_participates,
    EmptyClosed,
    r"()(a(?(1)b|c))",
    EMPTY_CLOSED
);
fixture!(
    opening_group_before_any_consumption_is_unset,
    SelfOpen,
    r"((?(1)b|c))",
    SELF
);
fixture!(
    implicit_no_branch_is_empty,
    Implicit,
    r"(a(?(1)b))",
    IMPLICIT
);
fixture!(
    optional_completed_capture_rolls_back,
    Optional,
    r"((a)?(?(2)b|c))",
    OPTIONAL
);
fixture!(
    failed_continuation_rolls_back_open_conditional_capture,
    Rollback,
    r"(?:(a(?(1)b|c))x|ac)",
    ROLLBACK
);
fixture!(
    positive_assertion_publishes_only_completed_capture,
    Look,
    r"(?=(a(?(1)b|c)))a.",
    LOOK
);
fixture!(
    negative_assertion_restores_abandoned_capture,
    Negative,
    r"(?!(a(?(1)b|c)))a.",
    NEGATIVE
);
fixture!(
    backreference_reads_capture_after_it_closes,
    Backref,
    r"(a(?(1)b|c))\1",
    BACKREF
);

macro_rules! dialect_control {
    ($test:ident, $matcher:ident, $pattern:literal, $dialect:ident, $cases:ident $(, $flag:ident)?) => {
        regex!($matcher, $pattern, dialect = $dialect, force_backend = Cps $(, $flag)?);
        #[test]
        fn $test() {
            route(&$matcher, Dialect::$dialect);
            for &(text, snapshot) in $cases {
                check(&$matcher, text, snapshot);
            }
        }
    };
}

dialect_control!(
    pcre_open_capture_reference_control,
    PcreOpen,
    r"(a(?(1)b|c))",
    Pcre,
    NUMERIC
);
dialect_control!(
    pcre_reopened_capture_reference_control,
    PcreRepeat,
    r"(a(?(1)b|c)){1,3}",
    Pcre,
    REPEAT
);
dialect_control!(
    pcre_recursive_reentrant_reference_control,
    PcreRecursive,
    r"(?<g>a(?(g)b|c)(?1)?)",
    Pcre,
    RECURSIVE_PCRE
);
dialect_control!(
    dotnet_open_capture_reference_control,
    DotNetOpen,
    r"(a(?(1)b|c))",
    DotNet,
    NUMERIC
);
dialect_control!(
    dotnet_reopened_capture_reference_control,
    DotNetRepeat,
    r"(a(?(1)b|c)){1,3}",
    DotNet,
    REPEAT
);
dialect_control!(
    dotnet_rtl_open_capture_reference_control,
    DotNetRtlOpen,
    r"(a(?(1)b|c))",
    DotNet,
    NUMERIC,
    right_to_left
);
dialect_control!(
    dotnet_rtl_uncompleted_outer_selects_no,
    DotNetRtlClosed,
    r"(a)(b(?(1)c|d))",
    DotNet,
    DOTNET_RTL,
    right_to_left
);

const PYTHON_ORACLE: &str = r"
import re, sys
assert sys.version_info[:2] == (3, 12), sys.version
pattern, text = sys.argv[1:]
r = re.compile(pattern)
byte = [len(text[:i].encode('utf-8')) for i in range(len(text) + 1)]
matches = []
for at in range(len(text) + 1):
    m = r.match(text, at)
    if m is not None:
        matches.append(','.join(
            '_' if m.start(i) < 0 else f'{byte[m.start(i)]}:{byte[m.end(i)]}'
            for i in range(r.groups + 1)))
print(';'.join(matches))
";

fn audit_with(script: &str, pattern: &str, cases: Cases) {
    for &(text, expected) in cases {
        let output = Command::new("python3.12")
            .args(["-c", script, pattern, text])
            .output()
            .expect("install Python 3.12 to audit these independent oracle snapshots");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8(output.stdout)
                .expect("ASCII oracle spans")
                .trim(),
            expected,
            "{pattern}/{text:?}"
        );
    }
}

fn require_oracles() -> bool {
    std::env::var("REGEXITY_REQUIRE_ORACLES").is_ok_and(|value| value == "1")
}

#[test]
fn actual_python312_confirms_all_conditional_oracle_snapshots() {
    if !require_oracles() {
        return;
    }
    for (pattern, cases) in [
        (Numeric.as_str(), Numeric::CASES),
        (Named.as_str(), Named::CASES),
        (Repeat.as_str(), Repeat::CASES),
        (NamedRepeat.as_str(), NamedRepeat::CASES),
        (Lazy.as_str(), Lazy::CASES),
        (InnerClosed.as_str(), InnerClosed::CASES),
        (OuterClosed.as_str(), OuterClosed::CASES),
        (BothOpen.as_str(), BothOpen::CASES),
        (Mixed.as_str(), Mixed::CASES),
        (EmptyClosed.as_str(), EmptyClosed::CASES),
        (SelfOpen.as_str(), SelfOpen::CASES),
        (Implicit.as_str(), Implicit::CASES),
        (Optional.as_str(), Optional::CASES),
        (Rollback.as_str(), Rollback::CASES),
        (Look.as_str(), Look::CASES),
        (Negative.as_str(), Negative::CASES),
        (Backref.as_str(), Backref::CASES),
    ] {
        audit_with(PYTHON_ORACLE, pattern, cases);
    }
}

const PCRE_ORACLE: &str = r"
import ctypes as c, sys
p = c.CDLL('libpcre2-8.so.0')
size, ptr = c.c_size_t, c.c_void_p
p.pcre2_compile_8.argtypes = [c.c_char_p, size, c.c_uint32, c.POINTER(c.c_int), c.POINTER(size), ptr]
p.pcre2_compile_8.restype = ptr
p.pcre2_match_data_create_from_pattern_8.argtypes = [ptr, ptr]
p.pcre2_match_data_create_from_pattern_8.restype = ptr
p.pcre2_match_8.argtypes = [ptr, c.c_char_p, size, size, c.c_uint32, ptr, ptr]
p.pcre2_match_8.restype = c.c_int
p.pcre2_get_ovector_pointer_8.argtypes = [ptr]
p.pcre2_get_ovector_pointer_8.restype = c.POINTER(size)
p.pcre2_get_ovector_count_8.argtypes = [ptr]
p.pcre2_get_ovector_count_8.restype = c.c_uint32
p.pcre2_match_data_free_8.argtypes = [ptr]
p.pcre2_code_free_8.argtypes = [ptr]
pattern, text = sys.argv[1:]
raw = pattern.encode('utf-8')
error, offset = c.c_int(), size()
code = p.pcre2_compile_8(raw, len(raw), 0x80000, c.byref(error), c.byref(offset), None)
assert code, (error.value, offset.value)
data = p.pcre2_match_data_create_from_pattern_8(code, None)
assert data
count = p.pcre2_get_ovector_count_8(data)
raw = text.encode('utf-8')
matches = []
for at in [len(text[:i].encode('utf-8')) for i in range(len(text) + 1)]:
    rc = p.pcre2_match_8(code, raw, len(raw), at, 0x80000000, data, None)
    assert rc >= 0 or rc == -1, rc
    if rc >= 0:
        vector = p.pcre2_get_ovector_pointer_8(data)
        matches.append(','.join(
            '_' if vector[2*i] == size(-1).value else f'{vector[2*i]}:{vector[2*i+1]}'
            for i in range(count)))
print(';'.join(matches))
p.pcre2_match_data_free_8(data)
p.pcre2_code_free_8(code)
";

#[test]
fn actual_pcre2_confirms_dialect_and_reentrant_oracle_snapshots() {
    if !require_oracles() {
        return;
    }
    audit_with(PCRE_ORACLE, PcreOpen.as_str(), NUMERIC);
    audit_with(PCRE_ORACLE, PcreRepeat.as_str(), REPEAT);
    audit_with(PCRE_ORACLE, PcreRecursive.as_str(), RECURSIVE_PCRE);
}
