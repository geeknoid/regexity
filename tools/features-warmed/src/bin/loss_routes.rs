use regexity_macros_impl::{RegexBuilder, RegexOperation};
use serde_json::{Value, json};
use std::error::Error;
use std::io::{self, Read};

fn text<'a>(row: &'a Value, key: &str) -> Result<&'a str, Box<dyn Error>> {
    row.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string field {key}").into())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let rows: Vec<Value> = serde_json::from_str(&input)?;
    let mut routes = Vec::new();
    for row in rows {
        let Some(reference) = row["current_regex_ir"]
            .as_u64()
            .or_else(|| row["current_regex"]["Ir"].as_u64())
        else {
            continue;
        };
        let baseline = row["baseline_regexity_ir"]
            .as_u64()
            .or_else(|| row["baseline1f"]["Ir"].as_u64())
            .ok_or("missing measured baseline Ir")?;
        if baseline <= reference {
            continue;
        }
        let operation = text(&row, "operation")?;
        let id = row["canonical_id"]
            .as_str()
            .or_else(|| row["id"].as_str())
            .ok_or("missing source contract ID")?;
        let flags = row["flags"].as_str().unwrap_or("");
        if row["dialect"]
            .as_str()
            .is_some_and(|dialect| dialect != "Rust")
        {
            return Err("scalar route inspector requires the original Rust dialect".into());
        }
        let mut route = json!({
            "id": id,
            "name": row["name"].as_str().unwrap_or(id),
            "pattern": text(&row, "pattern")?,
            "operation": operation,
            "flags": flags,
            "input_sha256": text(&row, "input_sha256")?,
            "baseline_regexity_ir": baseline,
            "current_regex_ir": reference,
            "ratio": baseline as f64 / reference as f64,
            "source": row["source"].as_str().unwrap_or("crates/regexity/benches/feature_cases.rs"),
        });
        if operation == "set" {
            route["route"] = json!("native RegexSet operation; no scalar operation portfolio");
            route["patterns"] = row["patterns"].clone();
        } else {
            let mut builder = RegexBuilder::new("FeatureLossPlan", text(&row, "pattern")?);
            for flag in flags
                .split(',')
                .map(str::trim)
                .filter(|flag| !flag.is_empty())
            {
                builder = match flag {
                    "case_insensitive" => builder.case_insensitive(true),
                    "multi_line" => builder.multi_line(true),
                    _ => return Err(format!("unsupported diagnostic planner flag: {flag}").into()),
                };
            }
            let operation = match operation {
                "count" => RegexOperation::Count,
                "is_match" | "validate" => RegexOperation::IsMatch,
                "find" | "find_iter" | "replace" | "split" => RegexOperation::Find,
                "captures" | "captures_by_name" | "captures_read" | "replace_template" => {
                    RegexOperation::Captures
                }
                _ => return Err(format!("unsupported native operation: {operation}").into()),
            };
            let (_, facts) = builder.build_reporting()?;
            let selected = facts.operations.get(operation);
            route["route"] = json!(format!("{:?}", selected.backends.chosen));
            route["operation_work"] = json!(format!("{:?}", selected.work));
            route["primary_backend"] = json!(format!("{:?}", facts.backends.chosen));
        }
        routes.push(route);
    }
    println!("{}", serde_json::to_string(&routes)?);
    Ok(())
}
