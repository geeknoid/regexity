use std::{
    env, fs,
    path::{Path, PathBuf},
};

use regexity::RegexBuilder;

fn full_name(path: &Path, name: &str) -> String {
    let group = path
        .parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str())
        .expect("a definition path must have a UTF-8 group directory");
    let file = path
        .file_stem()
        .and_then(|name| name.to_str())
        .expect("a definition path must have a UTF-8 file stem");
    format!("{group}/{file}/{name}")
}

fn expected_count(value: Option<&toml::Value>) -> Result<usize, String> {
    match value {
        Some(toml::Value::Integer(count)) => usize::try_from(*count)
            .map_err(|_| format!("expected count {count} does not fit usize")),
        Some(toml::Value::Array(counts)) => {
            for entry in counts {
                let Some(pattern) = entry.get("engine").and_then(toml::Value::as_str) else {
                    continue;
                };
                let regex = regex_lite::Regex::new(pattern)
                    .map_err(|error| format!("invalid count engine regex {pattern:?}: {error}"))?;
                if regex.is_match("regexity") {
                    let count = entry
                        .get("count")
                        .and_then(toml::Value::as_integer)
                        .ok_or_else(|| {
                            format!("count for engine regex {pattern:?} is not an integer")
                        })?;
                    return usize::try_from(count)
                        .map_err(|_| format!("expected count {count} does not fit usize"));
                }
            }
            Err("no expected count applies to regexity".to_owned())
        }
        _ => Err("missing expected count".to_owned()),
    }
}

fn transform(mut patterns: Vec<String>, options: &toml::Value) -> Vec<String> {
    if options
        .get("literal")
        .and_then(toml::Value::as_bool)
        .unwrap_or(false)
    {
        for pattern in &mut patterns {
            *pattern = regex_lite::escape(pattern);
        }
    }
    if let Some(prepend) = options.get("prepend").and_then(toml::Value::as_str) {
        for pattern in &mut patterns {
            *pattern = format!("{prepend}{pattern}");
        }
    }
    if let Some(append) = options.get("append").and_then(toml::Value::as_str) {
        for pattern in &mut patterns {
            pattern.push_str(append);
        }
    }
    patterns
}

fn resolve_patterns(value: Option<&toml::Value>, regexes_dir: &Path) -> Option<Vec<String>> {
    match value {
        Some(toml::Value::String(pattern)) => Some(vec![pattern.clone()]),
        Some(toml::Value::Array(patterns)) => patterns
            .iter()
            .map(|pattern| pattern.as_str().map(str::to_owned))
            .collect(),
        Some(options @ toml::Value::Table(_)) => {
            let path = options.get("path")?.as_str()?;
            let full_path = regexes_dir.join(path);
            println!("cargo:rerun-if-changed={}", full_path.display());
            let contents = fs::read_to_string(&full_path)
                .unwrap_or_else(|error| panic!("{}: {error}", full_path.display()));
            match options
                .get("per-line")
                .and_then(toml::Value::as_str)
                .unwrap_or("none")
            {
                "none" => Some(transform(vec![contents.trim().to_owned()], options)),
                "alternate" => {
                    let patterns =
                        transform(contents.lines().map(str::to_owned).collect(), options);
                    Some(vec![
                        patterns
                            .into_iter()
                            .map(|pattern| format!("(?:{pattern})"))
                            .collect::<Vec<_>>()
                            .join("|"),
                    ])
                }
                "pattern" => None,
                mode => panic!("unsupported per-line mode {mode:?}"),
            }
        }
        _ => None,
    }
}

fn unsupported(rows: &mut String, name: &str, model: &str, reason: impl std::fmt::Display) {
    rows.push_str(&format!("{name}\t{model}\t{reason}\n"));
}

fn main() {
    let definitions = env::var("REBAR_DEFS").expect("REBAR_DEFS must list definition TOML paths");
    let selected = env::var("REBAR_BENCH_NAME").ok();
    let regexes_dir = PathBuf::from(
        env::var("REBAR_REGEXES_DIR").expect("REBAR_REGEXES_DIR must name rebar's regexes"),
    );
    println!("cargo:rerun-if-env-changed=REBAR_DEFS");
    println!("cargo:rerun-if-env-changed=REBAR_BENCH_NAME");
    println!("cargo:rerun-if-env-changed=REBAR_REGEXES_DIR");

    let mut generated = String::new();
    let mut entries = String::new();
    let mut rejected = String::from("benchmark\tmodel\treason\n");
    let mut index = 0usize;
    for path in definitions.split(':').filter(|path| !path.is_empty()) {
        let path = Path::new(path);
        println!("cargo:rerun-if-changed={}", path.display());
        let contents =
            fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let document: toml::Value = contents
            .parse()
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let Some(benches) = document.get("bench").and_then(toml::Value::as_array) else {
            continue;
        };
        for bench in benches {
            let name = bench
                .get("name")
                .and_then(toml::Value::as_str)
                .unwrap_or("");
            let name = full_name(path, name);
            if selected.as_deref().is_some_and(|selected| selected != name) {
                continue;
            }
            let model = bench
                .get("model")
                .and_then(toml::Value::as_str)
                .unwrap_or("");
            if model == "compile" {
                unsupported(&mut rejected, &name, model, "build-time engine");
                continue;
            }
            let Some(patterns) = resolve_patterns(bench.get("regex"), &regexes_dir) else {
                unsupported(&mut rejected, &name, model, "dynamic per-line patterns");
                continue;
            };
            if patterns.len() != 1 {
                unsupported(&mut rejected, &name, model, "multiple patterns");
                continue;
            }
            let expected_count = match expected_count(bench.get("count")) {
                Ok(count) => count,
                Err(error) => {
                    unsupported(&mut rejected, &name, model, error);
                    continue;
                }
            };
            if model == "regex-redux" {
                unsupported(&mut rejected, &name, model, "multi-pattern model");
                continue;
            }
            let case_insensitive = bench
                .get("case-insensitive")
                .and_then(toml::Value::as_bool)
                .unwrap_or(false);
            let unicode = bench
                .get("unicode")
                .and_then(toml::Value::as_bool)
                .unwrap_or(false);
            let identifier = format!("B{index}");
            let builder = RegexBuilder::new(identifier.clone(), patterns[0].clone())
                .bytes(!unicode)
                .unicode(unicode)
                .case_insensitive(case_insensitive);
            let (tokens, facts) = match builder.build_reporting() {
                Ok(compiled) => compiled,
                Err(error) => {
                    unsupported(&mut rejected, &name, model, error);
                    continue;
                }
            };
            let source = tokens.to_string();
            let wrapper = if unicode {
                format!("&StrRe({identifier})")
            } else {
                format!("&BytesRe({identifier})")
            };
            generated.push_str(&source);
            generated.push('\n');
            entries.push_str(&format!(
                "Entry {{ name: {name:?}, model: {model:?}, pattern: {:?}, case_insensitive: {case_insensitive}, unicode: {unicode}, expected_count: {expected_count}, strategy: {:?}, generated_bytes: {}, memoized: {}, fused_leading_run: {}, emitted_funcs: {}, alternation_switches: {}, regex: {wrapper} }},\n",
                patterns[0],
                format!("{:?}", facts.strategy),
                source.len(),
                facts.memoized,
                facts.fused_leading_run,
                facts.emitted_funcs,
                facts.alternation_switches,
            ));
            index += 1;
        }
    }
    generated.push_str("pub static TABLE: &[Entry] = &[\n");
    generated.push_str(&entries);
    generated.push_str("];\n");

    let output = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(output.join("generated.rs"), generated).unwrap();
    fs::write(output.join("unsupported.tsv"), rejected).unwrap();
}
