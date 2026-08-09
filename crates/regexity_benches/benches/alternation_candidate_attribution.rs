#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

//! P15 instruction attribution for the generic wide-alternation candidate
//! machine. The four patterns keep the same heterogeneous proportions while
//! growing through 16, 32, 64 and 96 branches: leading literals, two-byte
//! literals and literals behind variable-width leading runs. None forces a
//! backend or names a corpus workload.

use std::env;
use std::hint;

use std::sync::OnceLock;

use regexity::{Regex, regex};
use regexity_macros_impl::{RegexBuilder, RegexOperation, SearchStrategy};

const ITERATIONS: usize = 8;
const HAYSTACK_BYTES: usize = 64 * 1024;

macro_rules! define_case {
    ($name:ident, $forced:ident, $pattern_name:ident, $pattern:literal) => {
        const $pattern_name: &str = $pattern;
        regex!($name, $pattern, bytes);
        regex!($forced, $pattern, bytes, force_backend = Cps);
    };
}

define_case!(
    Heterogeneous16,
    Heterogeneous16Cps,
    PATTERN_16,
    r"(?i:az00)[A-Z]{2}|by01[A-Z]{2}|cx02[A-Z]{2}|(?i:dw03)[A-Z]{2}|ev04[A-Z]{2}|fu05[A-Z]{2}|(?i:gt06)[A-Z]{2}|hs07[A-Z]{2}|~A|~B|~C|~D|[A-Z]{20,1024}-(?i:gt32)|[0-9]{2,6}-hs33|[0-9]{2,6}-ir34|[0-9]{2,6}-jq35"
);
define_case!(
    Heterogeneous32,
    Heterogeneous32Cps,
    PATTERN_32,
    r"(?i:az00)[A-Z]{2}|by01[A-Z]{2}|cx02[A-Z]{2}|(?i:dw03)[A-Z]{2}|ev04[A-Z]{2}|fu05[A-Z]{2}|(?i:gt06)[A-Z]{2}|hs07[A-Z]{2}|ir08[A-Z]{2}|(?i:jq09)[A-Z]{2}|kp10[A-Z]{2}|lo11[A-Z]{2}|~A|~B|~C|~D|~E|~F|~G|~H|[A-Z]{20,1024}-(?i:gt32)|[0-9]{2,6}-hs33|[0-9]{2,6}-ir34|[0-9]{2,6}-jq35|[0-9]{2,6}-(?i:kp36)|[0-9]{2,6}-lo37|[0-9]{2,6}-mn38|[0-9]{2,6}-nm39|[0-9]{2,6}-(?i:ol40)|[0-9]{2,6}-pk41|[0-9]{2,6}-qj42|[0-9]{2,6}-ri43"
);
define_case!(
    Heterogeneous64,
    Heterogeneous64Cps,
    PATTERN_64,
    r"(?i:az00)[A-Z]{2}|by01[A-Z]{2}|cx02[A-Z]{2}|(?i:dw03)[A-Z]{2}|ev04[A-Z]{2}|fu05[A-Z]{2}|(?i:gt06)[A-Z]{2}|hs07[A-Z]{2}|ir08[A-Z]{2}|(?i:jq09)[A-Z]{2}|kp10[A-Z]{2}|lo11[A-Z]{2}|(?i:mn12)[A-Z]{2}|nm13[A-Z]{2}|ol14[A-Z]{2}|(?i:pk15)[A-Z]{2}|qj16[A-Z]{2}|ri17[A-Z]{2}|(?i:sh18)[A-Z]{2}|tg19[A-Z]{2}|uf20[A-Z]{2}|(?i:ve21)[A-Z]{2}|wd22[A-Z]{2}|xc23[A-Z]{2}|~A|~B|~C|~D|~E|~F|~G|~H|~I|~J|~K|~L|~M|~N|~O|~P|[A-Z]{20,1024}-(?i:gt32)|[0-9]{2,6}-hs33|[0-9]{2,6}-ir34|[0-9]{2,6}-jq35|[0-9]{2,6}-(?i:kp36)|[0-9]{2,6}-lo37|[0-9]{2,6}-mn38|[0-9]{2,6}-nm39|[0-9]{2,6}-(?i:ol40)|[0-9]{2,6}-pk41|[0-9]{2,6}-qj42|[0-9]{2,6}-ri43|[0-9]{2,6}-(?i:sh44)|[0-9]{2,6}-tg45|[0-9]{2,6}-uf46|[0-9]{2,6}-ve47|[0-9]{2,6}-(?i:wd48)|[0-9]{2,6}-xc49|[0-9]{2,6}-yb50|[0-9]{2,6}-za51|[0-9]{2,6}-(?i:az52)|[0-9]{2,6}-by53|[0-9]{2,6}-cx54|[0-9]{2,6}-dw55"
);
define_case!(
    Heterogeneous96,
    Heterogeneous96Cps,
    PATTERN_96,
    r"(?i:az00)[A-Z]{2}|by01[A-Z]{2}|cx02[A-Z]{2}|(?i:dw03)[A-Z]{2}|ev04[A-Z]{2}|fu05[A-Z]{2}|(?i:gt06)[A-Z]{2}|hs07[A-Z]{2}|ir08[A-Z]{2}|(?i:jq09)[A-Z]{2}|kp10[A-Z]{2}|lo11[A-Z]{2}|(?i:mn12)[A-Z]{2}|nm13[A-Z]{2}|ol14[A-Z]{2}|(?i:pk15)[A-Z]{2}|qj16[A-Z]{2}|ri17[A-Z]{2}|(?i:sh18)[A-Z]{2}|tg19[A-Z]{2}|uf20[A-Z]{2}|(?i:ve21)[A-Z]{2}|wd22[A-Z]{2}|xc23[A-Z]{2}|(?i:yb24)[A-Z]{2}|za25[A-Z]{2}|az26[A-Z]{2}|(?i:by27)[A-Z]{2}|cx28[A-Z]{2}|dw29[A-Z]{2}|(?i:ev30)[A-Z]{2}|fu31[A-Z]{2}|~A|~B|~C|~D|~E|~F|~G|~H|~I|~J|~K|~L|~M|~N|~O|~P|[A-Z]{20,1024}-(?i:gt32)|[0-9]{2,6}-hs33|[0-9]{2,6}-ir34|[0-9]{2,6}-jq35|[0-9]{2,6}-(?i:kp36)|[0-9]{2,6}-lo37|[0-9]{2,6}-mn38|[0-9]{2,6}-nm39|[0-9]{2,6}-(?i:ol40)|[0-9]{2,6}-pk41|[0-9]{2,6}-qj42|[0-9]{2,6}-ri43|[0-9]{2,6}-(?i:sh44)|[0-9]{2,6}-tg45|[0-9]{2,6}-uf46|[0-9]{2,6}-ve47|[0-9]{2,6}-(?i:wd48)|[0-9]{2,6}-xc49|[0-9]{2,6}-yb50|[0-9]{2,6}-za51|[0-9]{2,6}-(?i:az52)|[0-9]{2,6}-by53|[0-9]{2,6}-cx54|[0-9]{2,6}-dw55|[0-9]{2,6}-(?i:ev56)|[0-9]{2,6}-fu57|[0-9]{2,6}-gt58|[0-9]{2,6}-hs59|[0-9]{2,6}-(?i:ir60)|[0-9]{2,6}-jq61|[0-9]{2,6}-kp62|[0-9]{2,6}-lo63|[0-9]{2,6}-(?i:mn64)|[0-9]{2,6}-nm65|[0-9]{2,6}-ol66|[0-9]{2,6}-pk67|[0-9]{2,6}-(?i:qj68)|[0-9]{2,6}-ri69|[0-9]{2,6}-sh70|[0-9]{2,6}-tg71|[0-9]{2,6}-(?i:uf72)|[0-9]{2,6}-ve73|[0-9]{2,6}-wd74|[0-9]{2,6}-xc75|[0-9]{2,6}-(?i:yb76)|[0-9]{2,6}-za77|[0-9]{2,6}-az78|[0-9]{2,6}-by79"
);

struct Case {
    branches: usize,
    pattern: &'static str,
    ours: fn(&[u8]) -> usize,
    forced: fn(&[u8]) -> usize,
}

const CASES: &[Case] = &[
    Case {
        branches: 16,
        pattern: PATTERN_16,
        ours: |hay| Heterogeneous16.count(hay),
        forced: |hay| Heterogeneous16Cps.count(hay),
    },
    Case {
        branches: 32,
        pattern: PATTERN_32,
        ours: |hay| Heterogeneous32.count(hay),
        forced: |hay| Heterogeneous32Cps.count(hay),
    },
    Case {
        branches: 64,
        pattern: PATTERN_64,
        ours: |hay| Heterogeneous64.count(hay),
        forced: |hay| Heterogeneous64Cps.count(hay),
    },
    Case {
        branches: 96,
        pattern: PATTERN_96,
        ours: |hay| Heterogeneous96.count(hay),
        forced: |hay| Heterogeneous96Cps.count(hay),
    },
];

fn haystack() -> &'static [u8] {
    static HAYSTACK: OnceLock<Vec<u8>> = OnceLock::new();
    HAYSTACK.get_or_init(|| {
        let filler = b"ordinary audit text with punctuation, identifiers, and numbers 12345.\n";
        let mut hay = Vec::with_capacity(HAYSTACK_BYTES);
        while hay.len() + filler.len() <= HAYSTACK_BYTES {
            hay.extend_from_slice(filler);
        }
        hay.extend_from_slice(b"hs07AZ ~D 123-jq35");
        hay
    })
}

fn case(branches: usize) -> &'static Case {
    CASES.iter().find(|case| case.branches == branches).unwrap()
}

fn reference(pattern: &str) -> regex::bytes::Regex {
    regex::bytes::Regex::new(pattern).expect("attribution pattern compiles in regex")
}

#[expect(
    clippy::too_many_lines,
    reason = "the attribution entrypoint keeps its fixed workload matrix together"
)]
fn profile_main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.first().is_some_and(|arg| arg == "--list") {
        for case in CASES {
            println!("{}", case.branches);
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--iterations") {
        println!("{ITERATIONS}");
        return;
    }
    if args.first().is_some_and(|arg| arg == "--plans") {
        println!(
            "branches\tpartition\tstrategy\tfind_backend\tforced_find_backend\tcount_backend\tcandidate\tcomplexity\tcalibration\tcandidate_density\tverification_cost\tsetup_cost\tdescriptor_bytes\tgenerated_units\tsource_bytes"
        );
        for case in CASES {
            let (tokens, facts) =
                RegexBuilder::new(format!("HeterogeneousPlan{}", case.branches), case.pattern)
                    .bytes(true)
                    .unicode(false)
                    .build_reporting()
                    .expect("attribution pattern compiles");
            let (_, forced) = RegexBuilder::new(
                format!("HeterogeneousForced{}", case.branches),
                case.pattern,
            )
            .bytes(true)
            .unicode(false)
            .force_backend(regexity_macros_impl::PlanBackend::Cps)
            .build_reporting()
            .expect("forced attribution pattern compiles");
            assert_eq!(facts.strategy, SearchStrategy::BranchCandidates);
            assert_eq!(
                forced.plans.find.backend,
                regexity_macros_impl::PlanBackend::Cps
            );
            let count = facts.operations.get(RegexOperation::Count);
            let complexity = count
                .backends
                .iter()
                .find(|attempt| attempt.backend == count.backends.chosen)
                .map(|attempt| attempt.complexity)
                .expect("the chosen count backend is reported");
            let size = facts.plans.find.size_estimate();
            println!(
                "{}\t{}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}",
                case.branches,
                if case.branches <= 32 {
                    "calibration"
                } else {
                    "held-out"
                },
                facts.strategy,
                facts.plans.find.backend,
                forced.plans.find.backend,
                facts.plans.count.backend,
                facts.plans.find.candidate,
                complexity,
                facts.operations.get(RegexOperation::Find).work.calibration,
                facts.score.candidate_density,
                facts.score.verification_cost,
                facts.score.setup_cost,
                size.descriptor_bytes,
                size.generated_units,
                tokens.to_string().len()
            );
        }
        return;
    }
    let branches: usize = args
        .first()
        .expect("usage: alternation_candidate_attribution <branches> <ours|regex> [--empty]")
        .parse()
        .expect("<branches> must be an integer");
    let engine = args.get(1).expect("missing engine");
    let case = case(branches);
    let hay = haystack();
    let reference = reference(case.pattern);
    let expected = reference.find_iter(hay).count();
    assert_eq!(
        (case.ours)(hay),
        expected,
        "{branches} branches differ from regex"
    );
    assert_eq!(
        (case.forced)(hay),
        expected,
        "{branches} forced CPS differs from regex"
    );
    if args.get(2).is_some_and(|arg| arg == "--empty") {
        println!("{} {}", hay.len(), reference.as_str().len());
        return;
    }
    let got: usize = match engine.as_str() {
        "ours" | "selected" => (0..ITERATIONS)
            .map(|_| (case.ours)(hint::black_box(hay)))
            .sum(),
        "forced-cps" => (0..ITERATIONS)
            .map(|_| (case.forced)(hint::black_box(hay)))
            .sum(),
        "regex" => (0..ITERATIONS)
            .map(|_| reference.find_iter(hint::black_box(hay)).count())
            .sum(),
        other => panic!("unknown engine `{other}`"),
    };
    println!("{branches}\t{engine}\t{got}");
}

include!("support/attribution_benchmark.rs");

struct AttributionInput {
    run: fn(&[u8]) -> usize,
    reference: regex::bytes::Regex,
}
fn prepare_attribution(index: usize, forced: bool) -> AttributionInput {
    let case = &CASES[index];
    let reference = reference(case.pattern);
    let run = if forced { case.forced } else { case.ours };
    assert_eq!(run(haystack()), reference.find_iter(haystack()).count());
    AttributionInput { run, reference }
}
fn run_attribution(input: &AttributionInput) -> usize {
    (0..ITERATIONS)
        .map(|_| (input.run)(hint::black_box(haystack())))
        .sum()
}
fn run_attribution_competitive(input: &AttributionInput) -> usize {
    (0..ITERATIONS)
        .map(|_| {
            input
                .reference
                .find_iter(hint::black_box(haystack()))
                .count()
        })
        .sum()
}

paired_attribution_benchmarks!("alternation_candidate_attribution", "heterogeneous_alternation", AttributionInput, prepare_attribution, run_attribution, run_attribution_competitive;
    branches_16_selected, branches_16_selected_competitive => (0; 0usize, false);
    branches_16_forced_cps, branches_16_forced_cps_competitive => (1; 0usize, true);
    branches_32_selected, branches_32_selected_competitive => (2; 1usize, false);
    branches_32_forced_cps, branches_32_forced_cps_competitive => (3; 1usize, true);
    branches_64_selected, branches_64_selected_competitive => (4; 2usize, false);
    branches_64_forced_cps, branches_64_forced_cps_competitive => (5; 2usize, true);
    branches_96_selected, branches_96_selected_competitive => (6; 3usize, false);
    branches_96_forced_cps, branches_96_forced_cps_competitive => (7; 3usize, true);
);
