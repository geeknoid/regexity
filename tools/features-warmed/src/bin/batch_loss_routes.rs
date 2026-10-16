use regexity_macros_impl::{RegexBatchBuilder, RegexBuilder, RegexOperation};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::error::Error;
use std::io::{self, Read};
use std::path::PathBuf;

fn text<'a>(row: &'a Value, key: &str) -> Result<&'a str, Box<dyn Error>> {
    row[key]
        .as_str()
        .ok_or_else(|| format!("missing string field {key}").into())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let rows: Vec<Value> = serde_json::from_str(&input)?;
    let mut groups = BTreeMap::new();
    for row in rows {
        let cohort = text(&row, "cohort")?.to_owned();
        let mode = text(&row, "mode")?.to_owned();
        let size = row["size"].as_u64().ok_or("missing batch size")?;
        groups
            .entry((cohort, size, mode))
            .or_insert_with(Vec::new)
            .push(row);
    }
    let mut routes = Vec::new();
    let mut independent_cache = BTreeMap::new();
    let checkpoint = std::env::args_os().nth(1).map(PathBuf::from);
    for ((cohort, size, mode), mut members) in groups {
        if !members
            .iter()
            .any(|row| row["baseline_regexity_ir"].as_u64() > row["current_regex_ir"].as_u64())
        {
            continue;
        }
        eprintln!("Inspecting {cohort}/{size}/{mode}");
        members.sort_by_key(|row| row["member"].as_u64());
        if u64::try_from(members.len())? != size {
            return Err("batch route inspection requires every original member".into());
        }
        let builders = members
            .iter()
            .enumerate()
            .map(|(index, row)| {
                if row["member"].as_u64() != Some(u64::try_from(index)?) {
                    return Err("batch member indices are not contiguous".into());
                }
                Ok(RegexBuilder::new(
                    format!("Member{index}"),
                    text(row, "pattern")?,
                ))
            })
            .collect::<Result<Vec<_>, Box<dyn Error>>>()?;
        let facts = match mode.as_str() {
            "independent" => builders
                .iter()
                .zip(&members)
                .map(|(builder, row)| {
                    let key = (text(row, "pattern")?.to_owned(), row["member"].as_u64());
                    if let Some(facts) = independent_cache.get(&key).copied() {
                        return Ok(facts);
                    }
                    let (_, facts) = builder.build_reporting()?;
                    independent_cache.insert(key, facts);
                    Ok(facts)
                })
                .collect::<Result<Vec<_>, Box<dyn Error>>>()?,
            "batch" => RegexBatchBuilder::new()
                .members(builders)
                .build_reporting()?
                .1
                .members
                .into_iter()
                .map(|member| member.facts)
                .collect(),
            _ => return Err(format!("unknown native batch mode: {mode}").into()),
        };
        for (row, facts) in members.iter().zip(facts) {
            let baseline = row["baseline_regexity_ir"]
                .as_u64()
                .ok_or("missing baseline Ir")?;
            let reference = row["current_regex_ir"]
                .as_u64()
                .ok_or("missing reference Ir")?;
            if baseline <= reference {
                continue;
            }
            let operation = facts.operations.get(RegexOperation::Count);
            let operation_backend = format!("{:?}", operation.backends.chosen);
            let primary_backend = format!("{:?}", facts.backends.chosen);
            let route = if operation_backend == "NotGenerated" {
                &primary_backend
            } else {
                &operation_backend
            };
            routes.push(json!({
                "id": text(row, "key")?,
                "operation": "count",
                "pattern": text(row, "pattern")?,
                "input_sha256": text(row, "input_sha256")?,
                "route": route,
                "operation_backend": operation_backend,
                "primary_backend": primary_backend,
                "operation_work": format!("{:?}", operation.work),
                "cohort": row["cohort"],
                "size": size,
                "mode": mode,
                "member": row["member"],
            }));
        }
        if let Some(path) = &checkpoint {
            let temporary = path.with_extension("json.tmp");
            std::fs::write(&temporary, serde_json::to_vec(&routes)?)?;
            std::fs::rename(temporary, path)?;
        }
        eprintln!("Checkpointed {} exact losing routes", routes.len());
    }
    println!("{}", serde_json::to_string(&routes)?);
    Ok(())
}
