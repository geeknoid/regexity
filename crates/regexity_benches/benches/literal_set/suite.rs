use regexity::_private::LiteralSet;
use std::sync::OnceLock;

fn dictionary_word(mut value: usize) -> String {
    let mut bytes = [b'a'; 15];
    for byte in &mut bytes {
        *byte = b'a' + u8::try_from(value % 26).unwrap();
        value /= 26;
    }
    String::from_utf8(bytes.to_vec()).unwrap()
}

struct LiteralSetInput {
    set: LiteralSet,
    haystack: String,
}

fn literal_set_patterns() -> Vec<String> {
    (0..2_663)
        .map(|index| dictionary_word(index * 7_919))
        .collect()
}

fn literal_set_input() -> LiteralSetInput {
    let patterns = literal_set_patterns();
    let mut haystack =
        "ordinary subtitle prose has many short words but no long random token ".repeat(1_000);
    haystack.push_str(&patterns[1_337]);
    let references = patterns.iter().map(String::as_str).collect::<Vec<_>>();
    LiteralSetInput {
        set: LiteralSet::new(&references, false),
        haystack,
    }
}

fn shared_literal_set_input() -> &'static LiteralSetInput {
    static INPUT: OnceLock<LiteralSetInput> = OnceLock::new();
    INPUT.get_or_init(literal_set_input)
}

fn run_literal_set(input: &LiteralSetInput) -> usize {
    input.set.count(input.haystack.as_bytes())
}
