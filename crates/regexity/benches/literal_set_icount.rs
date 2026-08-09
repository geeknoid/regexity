#![allow(
    missing_docs,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use regexity::LiteralSet;

const CASE: &str = "literal-set/dictionary";

fn dictionary_word(mut value: usize) -> String {
    let mut bytes = [b'a'; 15];
    for byte in &mut bytes {
        *byte = b'a' + u8::try_from(value % 26).unwrap();
        value /= 26;
    }
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn fixture() -> (Vec<String>, String) {
    let patterns: Vec<String> = (0..2_663).map(|i| dictionary_word(i * 7_919)).collect();
    let mut haystack =
        "ordinary subtitle prose has many short words but no long random token ".repeat(1_000);
    haystack.push_str(&patterns[1_337]);
    (patterns, haystack)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(want) = args.first().map(String::as_str) else {
        eprintln!("usage: literal_set_icount <case-name> | --list");
        std::process::exit(2);
    };
    if want == "--list" {
        println!("{CASE}");
        return;
    }

    let (patterns, haystack) = fixture();
    let refs: Vec<&str> = patterns.iter().map(String::as_str).collect();
    let set = LiteralSet::new(&refs, false);
    if want == "--empty" {
        assert_eq!(args.get(1).map(String::as_str), Some(CASE));
        println!("{CASE} {}", haystack.len());
        return;
    }
    assert_eq!(want, CASE);
    let got = set.count(std::hint::black_box(haystack.as_bytes()));
    assert_eq!(got, 1);
    println!("{CASE} {got}");
}
