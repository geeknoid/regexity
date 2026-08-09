#![allow(
    clippy::cast_precision_loss,
    clippy::missing_panics_doc,
    clippy::panic,
    clippy::unwrap_used,
    missing_debug_implementations,
    missing_docs,
    reason = "benchmark generator"
)]

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::time::Instant;

use regexity_macros_impl::{PlanSizeEstimate, RegexBatchBuilder, RegexBuilder};

const SIZES: [usize; 6] = [1, 2, 5, 10, 25, 100];
const DFA: &str = r"(?:a|aa){16,32}b";

fn suffix(index: usize) -> String {
    let first = char::from(b'a' + u8::try_from(index / 26).expect("benchmark suffix fits in u8"));
    let second = char::from(b'a' + u8::try_from(index % 26).expect("alphabet index fits in u8"));
    format!("{first}{second}")
}

#[derive(Clone, Copy)]
enum Mode {
    Independent,
    Batch,
}

impl Mode {
    fn parse(value: &str) -> Self {
        match value {
            "independent" => Self::Independent,
            "batch" => Self::Batch,
            _ => panic!("unknown mode `{value}`"),
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Independent => "independent",
            Self::Batch => "batch",
        }
    }
}

fn pattern(cohort: &str, index: usize) -> String {
    match cohort {
        "duplicates" => DFA.to_owned(),
        "structural" => format!(r"(?:a|aa){{16,32}}{}", suffix(index)),
        "components" => {
            [
                r"\b[A-Za-z_][A-Za-z0-9_]*\b",
                r"[A-Za-z_][A-Za-z0-9_]*=",
                r"\p{L}[\p{L}\p{N}_]{2,16}",
                r"(?:GET|POST|PUT|DELETE) /[a-z/]+",
                r"\d{4}-\d{2}-\d{2}",
            ][index % 5]
                .to_owned()
                + &suffix(index)
        }
        "heterogeneous" => {
            [
                r"needle",
                r"(?m)^[A-Z][a-z]+:",
                r"\b\d+(?:\.\d+)?\b",
                r"(ab|cd)+z",
                r"\p{Greek}+",
                r"[^\r\n]{8,64}",
                r"https?://[a-z0-9.-]+",
            ][index % 7]
                .to_owned()
                + &suffix(index)
        }
        _ => panic!("unknown cohort `{cohort}`"),
    }
}

fn builders(cohort: &str, size: usize, mutation: &str) -> Vec<RegexBuilder> {
    (0..size)
        .map(|index| {
            let mut source = pattern(cohort, index);
            let changed = match mutation {
                "none" => false,
                "first" => index == 0,
                "last" => index + 1 == size,
                _ => panic!("unknown mutation `{mutation}`"),
            };
            if changed {
                source.push('x');
            }
            RegexBuilder::new(format!("Member{index}"), source)
        })
        .collect()
}

fn add_size(total: &mut PlanSizeEstimate, size: PlanSizeEstimate) {
    total.emitted_functions = total
        .emitted_functions
        .saturating_add(size.emitted_functions);
    total.generated_units = total.generated_units.saturating_add(size.generated_units);
    total.descriptor_bytes = total.descriptor_bytes.saturating_add(size.descriptor_bytes);
}

fn compile(
    cohort: &str,
    size: usize,
    mode: Mode,
    mutation: &str,
) -> (String, PlanSizeEstimate, usize, usize, u128) {
    let builders = builders(cohort, size, mutation);
    let start = Instant::now();
    let mut estimate = PlanSizeEstimate::default();
    let (tokens, shared_artifacts, shared_bytes) = match mode {
        Mode::Independent => {
            let mut tokens = regexity::proc_macro2::TokenStream::new();
            for builder in &builders {
                let (member, facts) = builder.build_reporting().expect("fixture compiles");
                add_size(&mut estimate, facts.plans.size_estimate());
                tokens.extend(member);
            }
            (tokens, 0, 0)
        }
        Mode::Batch => {
            let (tokens, facts) = RegexBatchBuilder::new()
                .members(builders)
                .build_reporting()
                .expect("fixture compiles");
            estimate = facts.budget.net;
            (tokens, facts.shared_artifacts, facts.shared_bytes)
        }
    };
    let elapsed = start.elapsed().as_micros();
    (
        tokens.to_string(),
        estimate,
        shared_artifacts,
        shared_bytes,
        elapsed,
    )
}

fn source(tokens: &str, size: usize) -> String {
    let mut output = format!(
        "#![allow(warnings)]\nuse regexity::Regex as _;\n{tokens}\n\
         fn main() {{\n\
         let mut args = std::env::args().skip(1);\n\
         let selected = args.next().unwrap();\n\
         if selected == \"--empty\" {{ std::hint::black_box(()); return; }}\n\
         let member: usize = selected.parse().unwrap();\n\
         let haystack = args.next().unwrap_or_else(|| \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab\".into());\n\
         let count = match member {{\n"
    );
    for index in 0..size {
        let _ = writeln!(output, "{index} => Member{index}.count(&haystack),");
    }
    output.push_str("_ => panic!(\"member out of range\"),\n};\nprintln!(\"{count}\");\n}\n");
    output
}

fn native_source(tokens: &str, cohort: &str, size: usize) -> String {
    let mut output = format!(
        "use criterion::Criterion;\n\
         use gungraun::{{Callgrind, LibraryBenchmarkConfig}};\nuse regexity::Regex as _;\n\
         use std::{{hint::black_box, time::Duration}};\n{tokens}\n\
         struct Input {{ reference: regex::Regex, haystack: &'static str }}\n"
    );
    for index in 0..size {
        let pattern = pattern(cohort, index);
        writeln!(
            output,
            "fn setup_{index}() -> &'static Input {{
                static INPUT: std::sync::OnceLock<Input> = std::sync::OnceLock::new();
                INPUT.get_or_init(|| {{
                    let input = Input {{
                        reference: regex::Regex::new({pattern:?}).expect(\"reference compiles\"),
                        haystack: \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaab\",
                    }};
                    let actual = Member{index}.count(input.haystack);
                    let expected = input.reference.find_iter(input.haystack).count();
                    assert_eq!(actual, expected, \"member {index} parity\");
                    eprintln!(\"PARITY member={index} answer={{actual}}\");
                    input
                }})
            }}
            #[metabench::benchmark(REGEXITY_{index}, \"members\", \"count_{cohort}_member_{index}\", gungraun_setup = setup_{index})]
            fn regexity_{index}(input: &'static Input) -> usize {{
                black_box(Member{index}.count(black_box(input.haystack)))
            }}
            #[metabench::benchmark(REFERENCE_{index}, \"members\", \"count_{cohort}_member_{index}_competitive\", gungraun_setup = setup_{index})]
            fn reference_{index}(input: &'static Input) -> usize {{
                black_box(input.reference.find_iter(black_box(input.haystack)).count())
            }}"
        )
        .expect("format native member");
    }
    output.push_str(
        "fn criterion_benchmarks(criterion: &mut Criterion) {\n\
         let mut group = criterion.benchmark_group(\"members\");\n\
         group.sample_size(20);\n\
         group.warm_up_time(Duration::from_millis(500));\n\
         group.measurement_time(Duration::from_secs(2));\n",
    );
    for index in 0..size {
        writeln!(
            output,
            "let input = setup_{index}();\n\
             group.bench_function(REGEXITY_{index}.benchmark_name(), \
             |bencher| {{ bencher.iter(|| regexity_{index}(input)); }});\n\
             group.bench_function(REFERENCE_{index}.benchmark_name(), \
             |bencher| {{ bencher.iter(|| reference_{index}(input)); }});"
        )
        .expect("format Criterion member");
    }
    output.push_str(
        "group.finish();\n}\n\
         metabench::main!(criterion = criterion_benchmarks,\n\
         gungraun = { config = LibraryBenchmarkConfig::default().tool(Callgrind::default()); },\n\
         groups = { MEMBERS { benchmarks = [",
    );
    for index in 0..size {
        write!(output, "REGEXITY_{index}, REFERENCE_{index},").expect("format native group");
    }
    output.push_str("], }, },);\n");
    output
}

fn emit(args: &[String]) {
    let cohort = &args[1];
    let size = args[2].parse().expect("size");
    let mode = Mode::parse(&args[3]);
    let mutation = &args[4];
    let path = Path::new(&args[5]);
    let (tokens, estimate, shared_artifacts, shared_bytes, analysis_us) =
        compile(cohort, size, mode, mutation);
    let generated = if args[0] == "--emit-native" {
        native_source(&tokens, cohort, size)
    } else {
        source(&tokens, size)
    };
    fs::write(path, generated).expect("write generated source");
    eprintln!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        cohort,
        size,
        mode.name(),
        analysis_us,
        tokens.len(),
        estimate.emitted_functions,
        estimate.generated_units,
        estimate.descriptor_bytes,
        shared_artifacts,
        shared_bytes
    );
}

fn main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args
        .first()
        .is_some_and(|arg| arg == "--emit" || arg == "--emit-native")
    {
        assert_eq!(
            args.len(),
            6,
            "usage: batch_economics --emit COHORT SIZE MODE MUTATION PATH"
        );
        emit(&args);
        return;
    }

    println!(
        "cohort\tsize\tmode\tanalysis_us\temitted_rust_bytes\temitted_functions\t\
         generated_units\tdescriptor_bytes\tshared_artifacts\tshared_bytes"
    );
    for cohort in ["duplicates", "structural", "components", "heterogeneous"] {
        for size in SIZES {
            for mode in [Mode::Independent, Mode::Batch] {
                let (tokens, estimate, shared_artifacts, shared_bytes, analysis_us) =
                    compile(cohort, size, mode, "none");
                println!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    cohort,
                    size,
                    mode.name(),
                    analysis_us,
                    tokens.len(),
                    estimate.emitted_functions,
                    estimate.generated_units,
                    estimate.descriptor_bytes,
                    shared_artifacts,
                    shared_bytes
                );
            }
        }
    }
}
