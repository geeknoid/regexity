enum FeatureReference {
    Text(regex::Regex),
    Bytes(regex::bytes::Regex),
}

struct CompetitiveFeatureInput {
    case: &'static Feature,
    reference: FeatureReference,
}

fn setup_competitive_feature(index: usize) -> &'static CompetitiveFeatureInput {
    use std::sync::OnceLock;

    static INPUTS: OnceLock<Vec<OnceLock<CompetitiveFeatureInput>>> =
        OnceLock::new();
    benchmark_case::prepared(&INPUTS, index, FEATURES.len(), || {
        prepare_competitive_feature(index)
    })
}

fn prepare_competitive_feature(index: usize) -> CompetitiveFeatureInput {
    let case = &FEATURES[index];
    record_instruction_label(
        "feature_competitive",
        &format!("{}_competitive", FEATURE_CASE_IDS[index]),
        case.name,
    );
    let _ = case.corpus.materialize();
    let case_insensitive = case.flags.contains("case_insensitive");
    let multi_line = case.flags.contains("multi_line");
    let reference = if case.operation == "byte_count" {
        FeatureReference::Bytes(
            regex::bytes::RegexBuilder::new(case.pattern)
                .unicode(false)
                .case_insensitive(case_insensitive)
                .multi_line(multi_line)
                .build()
                .expect("competitive byte feature compiles"),
        )
    } else {
        FeatureReference::Text(
            regex::RegexBuilder::new(case.pattern)
                .case_insensitive(case_insensitive)
                .multi_line(multi_line)
                .build()
                .expect("competitive text feature compiles"),
        )
    };
    let prepared = CompetitiveFeatureInput { case, reference };
    assert_eq!(
        run_competitive_feature(&prepared),
        case.expected,
        "{}",
        case.name
    );
    prepared
}

#[expect(clippy::panic, reason = "reject unsupported benchmark declarations")]
fn run_competitive_feature(input: &CompetitiveFeatureInput) -> usize {
    let case = input.case;
    match &input.reference {
        FeatureReference::Bytes(reference) => {
            reference.find_iter(black_box(case.corpus.bytes())).count()
        }
        FeatureReference::Text(reference) => {
            let text = black_box(case.corpus.text());
            match case.operation {
                "count" | "push_blocks" => reference.find_iter(text).count(),
                "is_match" => usize::from(reference.is_match(text)),
                "find_iter" => reference.find_iter(text).map(|matched| matched.len()).sum(),
                "captures" => reference
                    .captures_iter(text)
                    .map(|captures| captures.iter().flatten().count())
                    .sum(),
                "captures_by_name" => reference
                    .captures_iter(text)
                    .map(|captures| {
                        captures.name("id").map_or(0, |matched| matched.len())
                            + captures.name("status").map_or(0, |matched| matched.len())
                    })
                    .sum(),
                "captures_read" => {
                    let mut locations = reference.capture_locations();
                    let mut at = 0;
                    let mut total = 0;
                    while let Some(matched) = reference.captures_read_at(&mut locations, text, at) {
                        total += locations.len();
                        at = if matched.end() == matched.start() {
                            matched.end() + 1
                        } else {
                            matched.end()
                        };
                        if at > text.len() {
                            break;
                        }
                    }
                    total
                }
                "replace" | "push_replace_4k" | "push_replace_64k" | "push_replace_256k" => {
                    reference.replace_all(text, "<>").len()
                }
                "replace_template" => reference.replace_all(text, "<$2$1>").len(),
                "split" => reference.split(text).count(),
                "push_split_4k" | "push_split_64k" => reference.split(text).map(str::len).sum(),
                "validate" => text.lines().filter(|line| reference.is_match(line)).count(),
                "io_replace" => {
                    use std::io::{Cursor, Read as _, Write as _};
                    let mut reader = Cursor::new(text.as_bytes());
                    let mut buffered = String::new();
                    reader
                        .read_to_string(&mut buffered)
                        .expect("read competitive input");
                    let mut output = Vec::new();
                    output
                        .write_all(reference.replace_all(&buffered, "<>").as_bytes())
                        .expect("write competitive output");
                    output.len()
                }
                "io_split_4k" | "io_split_64k" => {
                    use std::io::{Read as _, Write as _};
                    let mut reader = Chunked {
                        bytes: text.as_bytes(),
                        at: 0,
                        chunk: if case.operation == "io_split_4k" {
                            4096
                        } else {
                            65536
                        },
                    };
                    let mut buffered = String::new();
                    reader
                        .read_to_string(&mut buffered)
                        .expect("read competitive input");
                    let mut output = Vec::with_capacity(text.len());
                    for segment in reference.split(&buffered) {
                        output
                            .write_all(segment.as_bytes())
                            .expect("write competitive output");
                    }
                    output.len()
                }
                other => panic!("unknown competitive feature operation {other}"),
            }
        }
    }
}

struct CompetitiveSetInput {
    case: &'static SetFeature,
    reference: regex::RegexSet,
}

fn setup_competitive_set(index: usize) -> &'static CompetitiveSetInput {
    use std::sync::OnceLock;

    static INPUTS: OnceLock<Vec<OnceLock<CompetitiveSetInput>>> =
        OnceLock::new();
    benchmark_case::prepared(&INPUTS, index, SET_FEATURES.len(), || {
        prepare_competitive_set(index)
    })
}

fn prepare_competitive_set(index: usize) -> CompetitiveSetInput {
    let case = &SET_FEATURES[index];
    record_instruction_label(
        "set_competitive",
        &format!("{}_competitive", SET_CASE_IDS[index]),
        case.name,
    );
    let patterns: &[&str] = if case.name.contains("literal-poor") {
        &[
            r"[a-z]{6}",
            r"[A-Z][a-z]+",
            r"\d+",
            r"[aeiou]{3}",
            r"[^ ]{9}",
        ]
    } else if case.name.contains("literal-dense") {
        &["the", "and", "of", "to", "in"]
    } else {
        &["Sherlock", "Watson", "Baker", "Adler", "Lestrade"]
    };
    let reference = regex::RegexSet::new(patterns).expect("competitive set compiles");
    CompetitiveSetInput { case, reference }
}

fn run_competitive_set(input: &CompetitiveSetInput) -> usize {
    if input.case.name == "set/is-match" {
        usize::from(
            input
                .reference
                .is_match(black_box(input.case.corpus.text())),
        )
    } else {
        input
            .reference
            .matches(black_box(input.case.corpus.text()))
            .iter()
            .count()
    }
}
