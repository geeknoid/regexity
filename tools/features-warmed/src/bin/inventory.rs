fn main() -> Result<(), Box<dyn std::error::Error>> {
    let indices = std::env::args()
        .skip(1)
        .map(|argument| argument.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?;
    let inventory = if indices.is_empty() {
        regexity_features_warmed::inventory()
    } else {
        regexity_features_warmed::inventory_for_indices(indices)
    };
    println!(
        "{}",
        serde_json::to_string_pretty(&inventory)?
    );
    Ok(())
}
