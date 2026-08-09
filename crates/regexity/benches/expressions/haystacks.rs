fn capped(text: &str, bytes: usize) -> String {
    let mut end = text.len().min(bytes);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

fn longest_literal(expression: &str) -> String {
    expression
        .split(|character: char| !character.is_ascii_alphanumeric())
        .max_by_key(|literal| literal.len())
        .filter(|literal| literal.len() >= 2)
        .unwrap_or("match")
        .chars()
        .take(64)
        .collect()
}

pub(crate) fn haystacks(expression: &str) -> Vec<(&'static str, String)> {
    let literal = longest_literal(expression);
    let sparse = format!("{}{}{}", "x".repeat(4096), literal, "y".repeat(4096));
    let dense = literal.repeat((8192 / literal.len()).max(1));
    vec![
        ("empty", String::new()),
        ("pattern-text", capped(expression, 65_536)),
        (
            "ascii-prose",
            "The quick brown fox jumps over 13 lazy dogs. status=200 path=/api/v1/users\n"
                .repeat(256),
        ),
        (
            "unicode-prose",
            "Шерлок Холмс 世界 αβγ café naïve 12345 — ordinary text.\n".repeat(256),
        ),
        ("a-run-256", "a".repeat(256)),
        ("a-run-4096", "a".repeat(4096)),
        ("a-run-65536", "a".repeat(65_536)),
        ("zero-run", "0".repeat(8192)),
        ("space-run", " ".repeat(8192)),
        ("newline-run", "\n".repeat(8192)),
        ("alternating", "ab01_- ".repeat(4096)),
        ("literal-sparse", sparse),
        ("literal-dense", dense),
    ]
}
