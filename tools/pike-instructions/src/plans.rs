use regexity_pike_instructions::{Cell, input, plan};

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let cells: Vec<Cell> = serde_json::from_str(
        &std::fs::read_to_string(&args[1]).expect("read manifest"),
    ).expect("decode manifest");
    for cell in cells {
        let (text, pattern) = input(&cell);
        println!("{}", serde_json::json!({
            "family": cell.family, "bytes": cell.bytes, "regime": cell.regime,
            "pattern": pattern, "text": text
        }));
    }
    if args.len() > 2 {
        for family in args[2].split(',') {
            for variant in ["selected", "nfa", "cps", "count-cps"] {
                if variant == "count-cps" && !matches!(family,
                    "user-agent" | "scanner-short" | "scanner-nullable" | "scanner-positive") {
                    continue;
                }
                println!("{}", serde_json::json!({
                    "kind": "static_codegen", "family": family, "variant": variant,
                    "runtime_ir": null, "runtime_status": "N/A: static compilation/source cost",
                    "result": plan(family, variant)
                }));
            }
        }
    }
}
