//! Standalone source inspection, not an instruction collector or benchmark.

use regexity_macros_impl::RegexBuilder;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pattern = std::env::args()
        .nth(1)
        .ok_or("supply the original pattern as one argument")?;
    let (tokens, facts) = RegexBuilder::new("ColdLiteralSourceProbe", pattern).build_reporting()?;
    eprintln!("{facts:?}");
    println!("{tokens}");
    Ok(())
}
