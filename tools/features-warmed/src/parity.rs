//! Untimed, independent operation observables. Offsets always address the original input.

use regexity::{Push, Pushable, Regex, RegexSet};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Why an independent operation snapshot could not be produced.
pub enum OracleFailure {
    /// The original recipe has no semantically equivalent reference operation.
    Unsupported,
    /// A proposed shared recipe failed to compile in the oracle.
    CompileFailure,
}

/// Classify actual values before hashing; a scalar or ordered-content mismatch is a failure.
pub fn classify_operation(
    expected: usize,
    baseline: usize,
    reference: Result<(usize, &Value, &Value), OracleFailure>,
) -> &'static str {
    if baseline != expected {
        return "semantic-mismatch";
    }
    match reference {
        Ok((answer, native, oracle)) if answer == baseline && native == oracle => "parity",
        Ok(_) => "semantic-mismatch",
        Err(OracleFailure::CompileFailure) => "compile-failure",
        Err(OracleFailure::Unsupported) => "unsupported-semantic",
    }
}

pub(crate) fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub(crate) fn signature(value: &Value) -> String {
    digest(&serde_json::to_vec(value).expect("serialize operation snapshot"))
}

fn starts(h: &str) -> Vec<usize> {
    let mut starts = vec![0, h.len()];
    for wanted in [1, h.len() / 2, h.len().saturating_sub(1)] {
        let mut at = wanted;
        while !h.is_char_boundary(at) {
            at -= 1;
        }
        starts.push(at);
    }
    starts.sort_unstable();
    starts.dedup();
    starts
}

fn text_probes(mut probe: impl FnMut(&str, usize) -> Value, h: &str) -> Value {
    // Fixed original-context probes expose final-LF, empty advancement and UTF-8 boundaries.
    let first_line = h.lines().next().unwrap_or("");
    let final_lf = format!("{first_line}\n");
    let inputs = [
        h,
        "",
        "a\n",
        "a\r\n",
        "ab a\n",
        "a\u{e9} a\n",
        "\nA\n",
        first_line,
        final_lf.as_str(),
    ];
    json!(
        inputs
            .iter()
            .map(|input| json!({
                "input_sha256": digest(input.as_bytes()),
                "starts": starts(input).into_iter().map(|at| json!({
                    "start": at, "result": probe(input, at)
                })).collect::<Vec<_>>()
            }))
            .collect::<Vec<_>>()
    )
}

/// Observe the selected native text operation and original-context boundary probes.
pub fn native_text<R: Regex>(re: &R, work: &str, h: &str) -> Value {
    let observable = match work {
        "count" => json!({
            "count": re.count(h),
            "span_bytes": re.count_span_bytes(h),
            "spans": re.find_iter(h).map(|m| (m.start(), m.end())).collect::<Vec<_>>()
        }),
        "is_match" => json!(re.is_match(h)),
        "find_iter" => json!(
            re.find_iter(h)
                .map(|m| (m.start(), m.end()))
                .collect::<Vec<_>>()
        ),
        "captures" | "captures_by_name" => json!({
            "names": re.capture_names().collect::<Vec<_>>(),
            "groups": re.captures_iter(h).map(|c|
                c.iter().map(|m| m.map(|m| (m.start(), m.end()))).collect::<Vec<_>>()
            ).collect::<Vec<_>>(),
            "named": if work == "captures_by_name" {
                Some(re.captures_iter(h).map(|c| {
                    ["id", "status"].map(|name| c.name(name).map(|m| (m.start(), m.end())))
                }).collect::<Vec<_>>())
            } else { None }
        }),
        "captures_read" => {
            let mut locs = re.capture_locations();
            let mut at = 0;
            let mut rows = Vec::new();
            while let Some(m) = re.captures_read_at(&mut locs, h, at) {
                rows.push((0..locs.len()).map(|i| locs.get(i)).collect::<Vec<_>>());
                // This is the source recipe's advancement, not a replacement iterator.
                at = if m.is_empty() { m.end() + 1 } else { m.end() };
                if at > h.len() {
                    break;
                }
            }
            json!(rows)
        }
        "replace" => json!(re.replace_all(h, "<>")),
        "replace_template" => json!(re.replace_all(h, "<$2$1>")),
        "split" => json!(re.split(h).collect::<Vec<_>>()),
        "validate" => json!(h.lines().map(|line| re.is_match(line)).collect::<Vec<_>>()),
        _ => panic!("unknown native text operation: {work}"),
    };
    let probes = text_probes(
        |input, at| {
            json!({
                "is_match": re.is_match_at(input, at),
                "find": re.find_at(input, at).map(|m| (m.start(), m.end())),
                "iteration": (at == 0).then(|| re.find_iter(input)
                    .map(|m| (m.start(), m.end())).collect::<Vec<_>>())
            })
        },
        h,
    );
    json!({"observable": observable, "search_probes": probes})
}

/// Independently observe the same operation through the linked `regex` crate.
pub fn reference_text(re: &regex::Regex, work: &str, h: &str) -> Value {
    let observable = match work {
        "count" => json!({
            "count": re.find_iter(h).count(),
            "span_bytes": re.find_iter(h).map(|m| m.len()).sum::<usize>(),
            "spans": re.find_iter(h).map(|m| (m.start(), m.end())).collect::<Vec<_>>()
        }),
        "is_match" => json!(re.is_match(h)),
        "find_iter" => json!(
            re.find_iter(h)
                .map(|m| (m.start(), m.end()))
                .collect::<Vec<_>>()
        ),
        "captures" | "captures_by_name" => json!({
            "names": re.capture_names().collect::<Vec<_>>(),
            "groups": re.captures_iter(h).map(|c|
                c.iter().map(|m| m.map(|m| (m.start(), m.end()))).collect::<Vec<_>>()
            ).collect::<Vec<_>>(),
            "named": if work == "captures_by_name" {
                Some(re.captures_iter(h).map(|c| {
                    ["id", "status"].map(|name| c.name(name).map(|m| (m.start(), m.end())))
                }).collect::<Vec<_>>())
            } else { None }
        }),
        "captures_read" => {
            let mut locs = re.capture_locations();
            let mut at = 0;
            let mut rows = Vec::new();
            while let Some(m) = re.captures_read_at(&mut locs, h, at) {
                rows.push((0..locs.len()).map(|i| locs.get(i)).collect::<Vec<_>>());
                at = if m.is_empty() { m.end() + 1 } else { m.end() };
                if at > h.len() {
                    break;
                }
            }
            json!(rows)
        }
        "replace" => json!(re.replace_all(h, "<>")),
        "replace_template" => json!(re.replace_all(h, "<$2$1>")),
        "split" => json!(re.split(h).collect::<Vec<_>>()),
        "validate" => json!(h.lines().map(|line| re.is_match(line)).collect::<Vec<_>>()),
        _ => panic!("unknown reference text operation: {work}"),
    };
    let probes = text_probes(
        |input, at| {
            json!({
                "is_match": re.is_match_at(input, at),
                "find": re.find_at(input, at).map(|m| (m.start(), m.end())),
                "iteration": (at == 0).then(|| re.find_iter(input)
                    .map(|m| (m.start(), m.end())).collect::<Vec<_>>())
            })
        },
        h,
    );
    json!({"observable": observable, "search_probes": probes})
}

fn byte_probes(mut probe: impl FnMut(&[u8], usize) -> Value, h: &[u8]) -> Value {
    [h, b"", b"\xffa\0b\x80\n", b"a\n"]
        .iter()
        .map(|input| {
            let mut starts = vec![0, 1.min(input.len()), input.len() / 2, input.len()];
            starts.sort_unstable();
            starts.dedup();
            json!({
                "input_sha256": digest(input),
                "starts": starts.into_iter().map(|at| json!({
                    "start": at, "result": probe(input, at)
                })).collect::<Vec<_>>()
            })
        })
        .collect()
}

/// Observe Count, spans and raw-byte probes without requiring UTF-8.
pub fn native_bytes<R: Regex<[u8]>>(re: &R, h: &[u8]) -> Value {
    json!({
        "observable": {
            "count": re.count(h), "span_bytes": re.count_span_bytes(h),
            "spans": re.find_iter(h).map(|m| (m.start(), m.end())).collect::<Vec<_>>()
        },
        "search_probes": byte_probes(|input, at| json!({
            "is_match": re.is_match_at(input, at),
            "find": re.find_at(input, at).map(|m| (m.start(), m.end())),
            "iteration": (at == 0).then(|| re.find_iter(input)
                .map(|m| (m.start(), m.end())).collect::<Vec<_>>())
        }), h)
    })
}

/// Independently observe byte operations through `regex::bytes`.
pub fn reference_bytes(re: &regex::bytes::Regex, h: &[u8]) -> Value {
    json!({
        "observable": {
            "count": re.find_iter(h).count(),
            "span_bytes": re.find_iter(h).map(|m| m.len()).sum::<usize>(),
            "spans": re.find_iter(h).map(|m| (m.start(), m.end())).collect::<Vec<_>>()
        },
        "search_probes": byte_probes(|input, at| json!({
            "is_match": re.is_match_at(input, at),
            "find": re.find_at(input, at).map(|m| (m.start(), m.end())),
            "iteration": (at == 0).then(|| re.find_iter(input)
                .map(|m| (m.start(), m.end())).collect::<Vec<_>>())
        }), h)
    })
}

/// Observe pattern identities, not only the number of matching set members.
pub fn native_set<R: RegexSet>(re: &R, h: &str) -> Value {
    json!({"is_match": re.is_match(h), "pattern_ids": re.matches(h).iter().collect::<Vec<_>>()})
}

/// Independently observe the reference set's pattern identities.
pub fn reference_set(re: &regex::RegexSet, h: &str) -> Value {
    json!({"is_match": re.is_match(h), "pattern_ids": re.matches(h).iter().collect::<Vec<_>>()})
}

pub(crate) fn native_stream<R: Pushable>(work: &str, h: &str, block: usize) -> Value {
    let mut p = R::pusher();
    let mut spans = Vec::new();
    let mut output = String::with_capacity(h.len());
    let mut replacement = "<>";
    let mut at = 0;
    while at < h.len() {
        let mut end = (at + block).min(h.len());
        while !h.is_char_boundary(end) {
            end -= 1;
        }
        assert!(end > at, "stream block cannot fit next character");
        match work {
            "push_blocks" => p.push(&h[at..end], |m| {
                let start = usize::try_from(m.start()).expect("in-memory stream offset");
                let end = usize::try_from(m.end()).expect("in-memory stream offset");
                assert_eq!(m.as_bytes(), &h.as_bytes()[start..end]);
                spans.push((m.start(), m.end()));
            }),
            "push_replace" => p.push_replace(&h[at..end], &mut replacement, &mut output),
            "push_split" => p.push_split(&h[at..end], &mut output),
            _ => panic!("unknown push operation: {work}"),
        }
        at = end;
    }
    match work {
        "push_blocks" => {
            p.finish(|m| {
                let start = usize::try_from(m.start()).expect("in-memory stream offset");
                let end = usize::try_from(m.end()).expect("in-memory stream offset");
                assert_eq!(m.as_bytes(), &h.as_bytes()[start..end]);
                spans.push((m.start(), m.end()));
            });
            json!(spans)
        }
        "push_replace" => {
            p.finish_replace(&mut replacement, &mut output);
            json!(output)
        }
        "push_split" => {
            p.finish_split(&mut output);
            json!(output)
        }
        _ => unreachable!("validated push operation"),
    }
}

pub(crate) fn native_io<R: Pushable>(work: &str, h: &str, block: usize) -> Value {
    let mut p = R::pusher();
    let mut out = Vec::new();
    match work {
        "io_replace" => {
            regexity::io::replace_all(&mut p, std::io::Cursor::new(h.as_bytes()), &mut out, "<>")
        }
        "io_split" => regexity::io::split(
            &mut p,
            super::original::ChunkedReader::new(h.as_bytes(), block),
            &mut out,
        ),
        _ => panic!("unknown io operation: {work}"),
    }
    .expect("in-memory stream oracle cannot fail");
    json!(String::from_utf8(out).expect("text stream output is UTF-8"))
}

pub(crate) fn reference_stream(re: &regex::Regex, work: &str, h: &str) -> Value {
    match work {
        "push_blocks" => json!(
            re.find_iter(h)
                .map(|m| (m.start(), m.end()))
                .collect::<Vec<_>>()
        ),
        "push_replace_4k" | "push_replace_64k" | "push_replace_256k" | "io_replace" => {
            json!(re.replace_all(h, "<>"))
        }
        "push_split_4k" | "push_split_64k" | "io_split_4k" | "io_split_64k" => {
            json!(re.split(h).collect::<String>())
        }
        _ => panic!("unknown reference stream operation: {work}"),
    }
}
