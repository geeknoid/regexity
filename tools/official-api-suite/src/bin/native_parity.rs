fn main() {
    println!(
        "API_SUITE_PARITY {}",
        serde_json::json!({
            "input": regexity_official_api_suite::input_certificate(),
            "parity": regexity_official_api_suite::check(),
        })
    );
}
