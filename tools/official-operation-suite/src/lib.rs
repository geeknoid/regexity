#![allow(dead_code, unused_imports, unused_macros, long_running_const_eval)]

use regexity::{Haystack, Regex};
use sha2::{Digest, Sha256};

#[allow(
    clippy::int_plus_one,
    reason = "preserve the original benchmark materializer AST"
)]
mod original {
    include!(concat!(env!("OUT_DIR"), "/original.rs"));
    #[cfg(feature = "performance")]
    include!("customer_oracle.rs");
}

pub use original::{Input, parity, run, setup_native};

pub fn engine() -> String {
    let engine = std::env::var("REGEXITY_OPERATION_ENGINE").expect("explicit engine");
    assert!(engine == "ours" || engine == "regex");
    engine
}

pub fn attest(selector: &str, bytes: &[u8]) {
    assert_eq!(
        std::env::var("REGEXITY_OPERATION_INDEX").expect("explicit index"),
        env!("REGEXITY_OPERATION_COMPILED_INDEX"),
        "runtime case must match actual compiled source shard",
    );
    if let Some(path) = std::env::var_os("REGEXITY_OPERATION_INPUT") {
        std::fs::write(path, bytes).expect("retain actual native input");
    }
    eprintln!(
        "OPERATION_INPUT {}",
        serde_json::json!({
            "target": env!("REGEXITY_OPERATION_TARGET"),
            "index": env!("REGEXITY_OPERATION_COMPILED_INDEX"),
            "selector": selector,
            "input_bytes": bytes.len(),
            "input_sha256": format!("{:x}", Sha256::digest(bytes)),
            "repetitions": 1,
        })
    );
}

fn snapshot<R, T>(regex: &R, text: &T) -> serde_json::Value
where
    R: Regex<T>,
    T: Haystack + AsRef<T> + ?Sized,
{
    let spans: Vec<_> = regex
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    let captures: Vec<Vec<_>> = regex
        .captures_iter(text)
        .map(|capture| {
            (0..capture.len())
                .map(|slot| capture.get(slot).map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    serde_json::json!({
        "spans": spans, "captures": captures, "count": regex.count(text),
        "span_bytes": regex.count_span_bytes(text),
    })
}

fn reference_snapshot(regex: &regex::bytes::Regex, text: &[u8]) -> serde_json::Value {
    let spans: Vec<_> = regex
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    let captures: Vec<Vec<_>> = regex
        .captures_iter(text)
        .map(|capture| {
            (0..capture.len())
                .map(|slot| capture.get(slot).map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    serde_json::json!({
        "count": spans.len(),
        "span_bytes": spans.iter().map(|(start, end)| end - start).sum::<usize>(),
        "spans": spans, "captures": captures,
    })
}

fn compare<R, T>(
    ours: &R,
    reference: &regex::bytes::Regex,
    text: &T,
    reference_text: &[u8],
) -> serde_json::Value
where
    R: Regex<T>,
    T: Haystack + AsRef<T> + ?Sized,
{
    let actual = snapshot(ours, text);
    let expected = reference_snapshot(reference, reference_text);
    assert_eq!(actual, expected, "full ordered spans, captures and Count");
    serde_json::json!({"actual": actual, "reference": expected})
}

pub fn compare_str<R: Regex<str>>(
    ours: &R,
    reference: &regex::bytes::Regex,
    text: &str,
) -> serde_json::Value {
    compare_str_at(ours, reference, text, text.as_bytes())
}

pub fn compare_bytes<R: Regex<[u8]>>(
    ours: &R,
    reference: &regex::bytes::Regex,
    text: &[u8],
) -> serde_json::Value {
    compare_bytes_at(ours, reference, text, text)
}

pub fn compare_str_at<R: Regex<str>>(
    ours: &R,
    reference: &regex::bytes::Regex,
    text: &str,
    reference_text: &[u8],
) -> serde_json::Value {
    compare(ours, reference, text, reference_text)
}

pub fn compare_bytes_at<R: Regex<[u8]>>(
    ours: &R,
    reference: &regex::bytes::Regex,
    text: &[u8],
    reference_text: &[u8],
) -> serde_json::Value {
    compare(ours, reference, text, reference_text)
}
