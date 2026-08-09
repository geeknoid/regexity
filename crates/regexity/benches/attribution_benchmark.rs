macro_rules! paired_attribution_benchmarks {
    (@competitive) => { None };
    (@competitive $case:ident) => { Some(stringify!($case)) };
    ($group:literal, $benchmark:literal, $input:ty, $setup:path, $ours:path, $reference:path;
     $($case:ident $(, $competitive:ident)? => ($index:literal; $($args:expr),*);)+) => {
        mod measurements {
            use super::*;

            fn setup_cached(index: usize) -> &'static $input {
                static INPUTS: std::sync::OnceLock<Vec<std::sync::OnceLock<$input>>> =
                    std::sync::OnceLock::new();
                const BUILDERS: &[fn() -> $input] = &[$(|| $setup($($args),*)),+];
                INPUTS
                    .get_or_init(|| BUILDERS.iter().map(|_| std::sync::OnceLock::new()).collect())
                    [index]
                    .get_or_init(BUILDERS[index])
            }

            #[metabench::benchmark(ATTRIBUTION, $group, $benchmark)]
            $(#[bench::$case(args = ($index), setup = setup_cached)])+
            fn attributed(input: &'static $input) -> usize {
                $ours(input)
            }

            #[metabench::benchmark(ATTRIBUTION_COMPETITIVE, $group, $benchmark)]
            $($(#[bench::$competitive(args = ($index), setup = setup_cached)])?)+
            fn attributed_competitive(input: &'static $input) -> usize {
                $reference(input)
            }

            fn criterion_benchmarks(criterion: &mut criterion::Criterion) {
                const CASES: &[(usize, &str, Option<&str>)] = &[
                    $(($index, stringify!($case),
                        paired_attribution_benchmarks!(@competitive $($competitive)?))),+
                ];
                let mut group = criterion.benchmark_group($group);
                group.sample_size(20);
                group.warm_up_time(std::time::Duration::from_millis(500));
                group.measurement_time(std::time::Duration::from_secs(2));
                for &(index, case, competitive) in CASES {
                    group.bench_function(criterion::BenchmarkId::new($benchmark, case), |bencher| {
                        let input = setup_cached(index);
                        bencher.iter(|| attributed(input));
                    });
                    if let Some(competitive) = competitive {
                        group.bench_function(criterion::BenchmarkId::new($benchmark, competitive), |bencher| {
                            let input = setup_cached(index);
                            bencher.iter(|| attributed_competitive(input));
                        });
                    }
                }
                group.finish();
            }

            metabench::main!(
                criterion = criterion_benchmarks,
                benchmarks = [ATTRIBUTION, ATTRIBUTION_COMPETITIVE],
            );

            pub(super) fn run() {
                main();
            }
        }

        fn main() {
            let mut arguments = std::env::args().skip(1);
            let argument = arguments.next();
            let next = arguments.next();
            let worker = std::env::var_os("METABENCH_INTERNAL_WORKER_MODE").is_some();
            if argument.as_deref().is_none_or(|argument| !profile_argument(argument, next.as_deref(), worker)) {
                measurements::run();
            } else {
                profile_main();
            }
        }
    };
}

fn profile_argument(argument: &str, next: Option<&str>, worker: bool) -> bool {
    if worker {
        return false;
    }
    (!argument.starts_with("--")
        && next.is_some_and(|next| {
            matches!(next, "ours" | "regex" | "selected" | "forced-cps")
                || next.parse::<usize>().is_ok()
        }))
        || argument.starts_with("--geometric")
        || argument.starts_with("--codegen")
        || argument.starts_with("--list")
        || matches!(
            argument,
            "--plans"
                | "--backends"
                | "--check"
                | "--iterations"
                | "--families"
                | "--fixture"
                | "--thresholds"
                | "--cases"
                | "--cells"
                | "--predict"
                | "--inventory"
                | "--dispatch"
                | "--profile-symbol"
                | "--sample-check"
                | "--floor-cases"
                | "--unbanded-cases"
                | "--scanner-cases"
                | "--literal-miss-cases"
                | "--work"
                | "--prefix-check"
        )
}
