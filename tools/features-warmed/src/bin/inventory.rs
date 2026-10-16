fn main() {
    println!(
        "{}",
        serde_json::to_string_pretty(&regexity_features_warmed::inventory())
            .expect("serialize inventory")
    );
}
