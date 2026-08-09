#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use std::env;
use std::hint;

use regexity::{Regex, regex};
use regexity_macros_impl::{CountKernel, PlanBackend, RegexBuilder};

macro_rules! family {
    (
        $selected:ident,
        $common:ident,
        $literal:ident,
        $pattern:literal
    ) => {
        regex!($selected, $pattern);
        regex!(
            $common,
            $pattern,
            force_backend = CountCommonPrefixClassSuffix
        );
        regex!($literal, $pattern, force_backend = CountLiteralSet);
    };
}

family!(
    NodeModulesSelected,
    NodeModulesCommon,
    NodeModulesLiteral,
    r"node_modules[/\\]webpack|node_modules[/\\]css-loader"
);
family!(
    WebAssetsSelected,
    WebAssetsCommon,
    WebAssetsLiteral,
    r"assets[/\\]javascript|assets[/\\]stylesheet"
);
family!(
    PackagesSelected,
    PackagesCommon,
    PackagesLiteral,
    r"packages[/\\]typescript|packages[/\\]terser"
);
family!(
    VendorSelected,
    VendorCommon,
    VendorLiteral,
    r"vendor[/\\]symfony|vendor[/\\]composer"
);

struct Family {
    name: &'static str,
    pattern: &'static str,
    sample: &'static str,
    selected: fn(&str) -> usize,
    common: fn(&str) -> usize,
    literal: fn(&str) -> usize,
}

macro_rules! count_with {
    ($name:ident, $matcher:ident) => {
        fn $name(text: &str) -> usize {
            $matcher.count(text)
        }
    };
}

count_with!(node_modules_selected, NodeModulesSelected);
count_with!(node_modules_common, NodeModulesCommon);
count_with!(node_modules_literal, NodeModulesLiteral);
count_with!(web_assets_selected, WebAssetsSelected);
count_with!(web_assets_common, WebAssetsCommon);
count_with!(web_assets_literal, WebAssetsLiteral);
count_with!(packages_selected, PackagesSelected);
count_with!(packages_common, PackagesCommon);
count_with!(packages_literal, PackagesLiteral);
count_with!(vendor_selected, VendorSelected);
count_with!(vendor_common, VendorCommon);
count_with!(vendor_literal, VendorLiteral);

static FAMILIES: &[Family] = &[
    Family {
        name: "node-modules",
        pattern: r"node_modules[/\\]webpack|node_modules[/\\]css-loader",
        sample: "node_modules/webpack",
        selected: node_modules_selected,
        common: node_modules_common,
        literal: node_modules_literal,
    },
    Family {
        name: "web-assets",
        pattern: r"assets[/\\]javascript|assets[/\\]stylesheet",
        sample: "assets/javascript",
        selected: web_assets_selected,
        common: web_assets_common,
        literal: web_assets_literal,
    },
    Family {
        name: "packages",
        pattern: r"packages[/\\]typescript|packages[/\\]terser",
        sample: "packages/typescript",
        selected: packages_selected,
        common: packages_common,
        literal: packages_literal,
    },
    Family {
        name: "vendor",
        pattern: r"vendor[/\\]symfony|vendor[/\\]composer",
        sample: "vendor/symfony",
        selected: vendor_selected,
        common: vendor_common,
        literal: vendor_literal,
    },
];

fn family(name: &str) -> &'static Family {
    FAMILIES
        .iter()
        .find(|family| family.name == name)
        .unwrap_or_else(|| panic!("unknown family `{name}`"))
}

fn materialize(family: &Family, size: usize, dense: bool) -> String {
    if dense {
        let mut text = String::with_capacity(size);
        while text.len() + family.sample.len() < size {
            text.push_str(family.sample);
            text.push('~');
        }
        text
    } else {
        let mut text = "~".repeat(size);
        if size > family.sample.len() {
            for at in (size / 3..size - family.sample.len()).step_by(8_192) {
                text.replace_range(at..at + family.sample.len(), family.sample);
            }
        }
        text
    }
}

fn selected_thresholds(family: &Family) -> Vec<u64> {
    RegexBuilder::new("CountFamilyPlan", family.pattern)
        .codegen_facts()
        .expect("pattern compiles")
        .operations
        .count()
        .dispatch
        .thresholds()
        .collect()
}

fn forced_backend(variant: &str) -> Option<PlanBackend> {
    match variant {
        "selected" => None,
        "common-prefix" => Some(PlanBackend::CountKernel(
            CountKernel::CommonPrefixClassSuffix,
        )),
        "literal-set" => Some(PlanBackend::CountKernel(CountKernel::LiteralSet)),
        other => panic!("unknown variant `{other}`"),
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "the attribution entrypoint keeps its fixed workload matrix together"
)]
fn profile_main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.first().is_some_and(|arg| arg == "--families") {
        for family in FAMILIES {
            println!("{}", family.name);
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--fixture") {
        let family = family(args.get(1).expect("missing family"));
        println!("{}\t{}", family.pattern, family.sample);
        return;
    }
    if args.first().is_some_and(|arg| arg == "--thresholds") {
        let family = family(args.get(1).expect("missing family"));
        for threshold in selected_thresholds(family) {
            println!("{threshold}");
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--codegen-empty") {
        let _ = RegexBuilder::new("Warm", "warm")
            .build()
            .expect("warm pattern compiles");
        println!("0");
        return;
    }
    if args.first().is_some_and(|arg| arg == "--codegen") {
        let family = family(args.get(1).expect("missing family"));
        let variant = args.get(2).expect("missing variant");
        let _ = RegexBuilder::new("Warm", "warm")
            .build()
            .expect("warm pattern compiles");
        let mut builder = RegexBuilder::new("CountFamilyCodegen", family.pattern);
        if let Some(backend) = forced_backend(variant) {
            builder = builder.force_backend(backend);
        }
        let tokens = builder.build().expect("pattern compiles");
        println!("{}", tokens.to_string().len());
        return;
    }
    if args.first().is_some_and(|arg| arg == "--plans") {
        let family = family(args.get(1).expect("missing family"));
        println!(
            "variant\tchosen\tcalibration\tsetup\tscan\texpected_candidates\t\
             adversarial_candidates\tverify\twidth\texpected_matches\t\
             adversarial_matches\tpublish\trestart\tbanded\tprobe\tthresholds\tarms\t\
             source_bytes\temitted_functions\tgenerated_units\tdescriptor_bytes\t\
             decision\tdispatch_functions\tdispatch_units\tdispatch_descriptors\t\
             dispatch_source\tdispatch_binary\tdispatch_macro\tbranch_cost\t\
             proposed_low\tproposed_high\tpredicted_savings\tamortization_calls\t\
             comparison_bias\texpected_per_byte\tcapture_publication\toperation_work\t\
             early_termination_credit\tlimit_credit\tdensity_scale\trestart_work"
        );
        for variant in ["selected", "common-prefix", "literal-set"] {
            let mut builder = RegexBuilder::new("CountFamilyPlan", family.pattern);
            if let Some(backend) = forced_backend(variant) {
                builder = builder.force_backend(backend);
            }
            let (tokens, facts) = builder.build_reporting().expect("pattern compiles");
            let count = facts.operations.count();
            let size = count.plan.size_estimate();
            println!(
                "{variant}\t{:?}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                count.backends.chosen,
                count.work.calibration,
                count.work.setup_cost,
                count.work.scan_work,
                count.work.expected_candidates,
                count.work.adversarial_candidates,
                count.work.verifier_work,
                count.work.automaton_width,
                count.work.expected_matches,
                count.work.adversarial_matches,
                count.work.match_publication_cost,
                count.work.restart_factor,
                count.dispatch.banded,
                count.dispatch.density_probe,
                count
                    .dispatch
                    .thresholds()
                    .map(|threshold| threshold.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
                count
                    .dispatch
                    .iter()
                    .map(|arm| format!(
                        "{:?}@{:?}:{:?}/{:?}:{}",
                        arm.band,
                        arm.max_len,
                        arm.backend,
                        arm.alternate_backend,
                        arm.predicted_work
                    ))
                    .collect::<Vec<_>>()
                    .join(","),
                tokens.to_string().len(),
                size.emitted_functions,
                size.generated_units,
                size.descriptor_bytes,
                count.dispatch.decision,
                count.dispatch.cost.emitted_functions,
                count.dispatch.cost.generated_units,
                count.dispatch.cost.descriptor_bytes,
                count.dispatch.cost.source_bytes,
                count.dispatch.cost.binary_bytes,
                count.dispatch.cost.macro_instructions,
                count.dispatch.cost.branch_instructions,
                count.dispatch.cost.proposed_low_threshold,
                count.dispatch.cost.proposed_high_threshold,
                count.dispatch.cost.predicted_portfolio_savings,
                count.dispatch.cost.amortization_calls,
                count.work.comparison_bias,
                count.work.expected_per_byte,
                count.work.capture_publication_cost,
                count.work.operation_work,
                count.work.early_termination_credit,
                count.work.limit_credit,
                count.work.density_scale,
                count.work.restart_work,
            );
        }
        return;
    }
    let family = family(args.first().expect(
        "usage: count_family_attribution <family> <length> <sparse|dense> <variant> [--empty]",
    ));
    let size = args
        .get(1)
        .expect("missing length")
        .parse::<usize>()
        .expect("length is an integer");
    let density = args.get(2).expect("missing density");
    let dense = match density.as_str() {
        "sparse" => false,
        "dense" => true,
        other => panic!("unknown density `{other}`"),
    };
    let variant = args.get(3).expect("missing variant");
    let text = materialize(family, size, dense);
    if args.get(4).is_some_and(|arg| arg == "--empty") {
        println!("{}", text.len());
        return;
    }
    let count = match variant.as_str() {
        "selected" => (family.selected)(hint::black_box(&text)),
        "fixed-4096" => {
            if text.len() <= 4_096 {
                (family.common)(hint::black_box(&text))
            } else {
                (family.literal)(hint::black_box(&text))
            }
        }
        "common-prefix" => (family.common)(hint::black_box(&text)),
        "literal-set" => (family.literal)(hint::black_box(&text)),
        other => panic!("unknown variant `{other}`"),
    };
    println!("{}\t{size}\t{density}\t{variant}\t{count}", family.name);
}

include!("support/attribution_benchmark.rs");

struct AttributionInput {
    run: fn(&str) -> usize,
    reference_run: fn(&regex::Regex, &str) -> usize,
    reference: regex::Regex,
    text: String,
    repetitions: usize,
}

fn finish_attribution(input: AttributionInput) -> AttributionInput {
    assert_eq!(
        run_attribution(&input),
        run_attribution_competitive(&input),
        "competitive operation disagrees"
    );
    input
}

fn run_attribution(input: &AttributionInput) -> usize {
    (0..input.repetitions)
        .map(|_| (input.run)(hint::black_box(&input.text)))
        .sum()
}

fn run_attribution_competitive(input: &AttributionInput) -> usize {
    (0..input.repetitions)
        .map(|_| (input.reference_run)(&input.reference, hint::black_box(&input.text)))
        .sum()
}

fn prepare_attribution(
    index: usize,
    length: usize,
    dense: bool,
    variant: &str,
) -> AttributionInput {
    let family = &FAMILIES[index];
    let run = match variant {
        "selected" => family.selected,
        "common_prefix" => family.common,
        "literal_set" => family.literal,
        "fixed_4096" => {
            if length <= 4096 {
                family.common
            } else {
                family.literal
            }
        }
        other => panic!("unknown count variant {other}"),
    };
    finish_attribution(AttributionInput {
        run,
        reference_run: |reference, text| reference.find_iter(text).count(),
        reference: regex::Regex::new(family.pattern).expect("competitive count family compiles"),
        text: materialize(family, length, dense),
        repetitions: 1,
    })
}

paired_attribution_benchmarks!("count_family_attribution", "count", AttributionInput, prepare_attribution, run_attribution, run_attribution_competitive;
    node_modules_selected_sparse_429, node_modules_selected_sparse_429_competitive => (0; 0usize, 429usize, false, "selected");
    node_modules_fixed_4096_sparse_429, node_modules_fixed_4096_sparse_429_competitive => (1; 0usize, 429usize, false, "fixed_4096");
    node_modules_common_prefix_sparse_429, node_modules_common_prefix_sparse_429_competitive => (2; 0usize, 429usize, false, "common_prefix");
    node_modules_literal_set_sparse_429, node_modules_literal_set_sparse_429_competitive => (3; 0usize, 429usize, false, "literal_set");
    node_modules_selected_dense_429, node_modules_selected_dense_429_competitive => (4; 0usize, 429usize, true, "selected");
    node_modules_fixed_4096_dense_429, node_modules_fixed_4096_dense_429_competitive => (5; 0usize, 429usize, true, "fixed_4096");
    node_modules_common_prefix_dense_429, node_modules_common_prefix_dense_429_competitive => (6; 0usize, 429usize, true, "common_prefix");
    node_modules_literal_set_dense_429, node_modules_literal_set_dense_429_competitive => (7; 0usize, 429usize, true, "literal_set");
    node_modules_selected_sparse_858, node_modules_selected_sparse_858_competitive => (8; 0usize, 858usize, false, "selected");
    node_modules_fixed_4096_sparse_858, node_modules_fixed_4096_sparse_858_competitive => (9; 0usize, 858usize, false, "fixed_4096");
    node_modules_common_prefix_sparse_858, node_modules_common_prefix_sparse_858_competitive => (10; 0usize, 858usize, false, "common_prefix");
    node_modules_literal_set_sparse_858, node_modules_literal_set_sparse_858_competitive => (11; 0usize, 858usize, false, "literal_set");
    node_modules_selected_dense_858, node_modules_selected_dense_858_competitive => (12; 0usize, 858usize, true, "selected");
    node_modules_fixed_4096_dense_858, node_modules_fixed_4096_dense_858_competitive => (13; 0usize, 858usize, true, "fixed_4096");
    node_modules_common_prefix_dense_858, node_modules_common_prefix_dense_858_competitive => (14; 0usize, 858usize, true, "common_prefix");
    node_modules_literal_set_dense_858, node_modules_literal_set_dense_858_competitive => (15; 0usize, 858usize, true, "literal_set");
    node_modules_selected_sparse_859, node_modules_selected_sparse_859_competitive => (16; 0usize, 859usize, false, "selected");
    node_modules_fixed_4096_sparse_859, node_modules_fixed_4096_sparse_859_competitive => (17; 0usize, 859usize, false, "fixed_4096");
    node_modules_common_prefix_sparse_859, node_modules_common_prefix_sparse_859_competitive => (18; 0usize, 859usize, false, "common_prefix");
    node_modules_literal_set_sparse_859, node_modules_literal_set_sparse_859_competitive => (19; 0usize, 859usize, false, "literal_set");
    node_modules_selected_dense_859, node_modules_selected_dense_859_competitive => (20; 0usize, 859usize, true, "selected");
    node_modules_fixed_4096_dense_859, node_modules_fixed_4096_dense_859_competitive => (21; 0usize, 859usize, true, "fixed_4096");
    node_modules_common_prefix_dense_859, node_modules_common_prefix_dense_859_competitive => (22; 0usize, 859usize, true, "common_prefix");
    node_modules_literal_set_dense_859, node_modules_literal_set_dense_859_competitive => (23; 0usize, 859usize, true, "literal_set");
    node_modules_selected_sparse_860, node_modules_selected_sparse_860_competitive => (24; 0usize, 860usize, false, "selected");
    node_modules_fixed_4096_sparse_860, node_modules_fixed_4096_sparse_860_competitive => (25; 0usize, 860usize, false, "fixed_4096");
    node_modules_common_prefix_sparse_860, node_modules_common_prefix_sparse_860_competitive => (26; 0usize, 860usize, false, "common_prefix");
    node_modules_literal_set_sparse_860, node_modules_literal_set_sparse_860_competitive => (27; 0usize, 860usize, false, "literal_set");
    node_modules_selected_dense_860, node_modules_selected_dense_860_competitive => (28; 0usize, 860usize, true, "selected");
    node_modules_fixed_4096_dense_860, node_modules_fixed_4096_dense_860_competitive => (29; 0usize, 860usize, true, "fixed_4096");
    node_modules_common_prefix_dense_860, node_modules_common_prefix_dense_860_competitive => (30; 0usize, 860usize, true, "common_prefix");
    node_modules_literal_set_dense_860, node_modules_literal_set_dense_860_competitive => (31; 0usize, 860usize, true, "literal_set");
    node_modules_selected_sparse_4095, node_modules_selected_sparse_4095_competitive => (32; 0usize, 4095usize, false, "selected");
    node_modules_fixed_4096_sparse_4095, node_modules_fixed_4096_sparse_4095_competitive => (33; 0usize, 4095usize, false, "fixed_4096");
    node_modules_common_prefix_sparse_4095, node_modules_common_prefix_sparse_4095_competitive => (34; 0usize, 4095usize, false, "common_prefix");
    node_modules_literal_set_sparse_4095, node_modules_literal_set_sparse_4095_competitive => (35; 0usize, 4095usize, false, "literal_set");
    node_modules_selected_dense_4095, node_modules_selected_dense_4095_competitive => (36; 0usize, 4095usize, true, "selected");
    node_modules_fixed_4096_dense_4095, node_modules_fixed_4096_dense_4095_competitive => (37; 0usize, 4095usize, true, "fixed_4096");
    node_modules_common_prefix_dense_4095, node_modules_common_prefix_dense_4095_competitive => (38; 0usize, 4095usize, true, "common_prefix");
    node_modules_literal_set_dense_4095, node_modules_literal_set_dense_4095_competitive => (39; 0usize, 4095usize, true, "literal_set");
    node_modules_selected_sparse_4096, node_modules_selected_sparse_4096_competitive => (40; 0usize, 4096usize, false, "selected");
    node_modules_fixed_4096_sparse_4096, node_modules_fixed_4096_sparse_4096_competitive => (41; 0usize, 4096usize, false, "fixed_4096");
    node_modules_common_prefix_sparse_4096, node_modules_common_prefix_sparse_4096_competitive => (42; 0usize, 4096usize, false, "common_prefix");
    node_modules_literal_set_sparse_4096, node_modules_literal_set_sparse_4096_competitive => (43; 0usize, 4096usize, false, "literal_set");
    node_modules_selected_dense_4096, node_modules_selected_dense_4096_competitive => (44; 0usize, 4096usize, true, "selected");
    node_modules_fixed_4096_dense_4096, node_modules_fixed_4096_dense_4096_competitive => (45; 0usize, 4096usize, true, "fixed_4096");
    node_modules_common_prefix_dense_4096, node_modules_common_prefix_dense_4096_competitive => (46; 0usize, 4096usize, true, "common_prefix");
    node_modules_literal_set_dense_4096, node_modules_literal_set_dense_4096_competitive => (47; 0usize, 4096usize, true, "literal_set");
    node_modules_selected_sparse_4097, node_modules_selected_sparse_4097_competitive => (48; 0usize, 4097usize, false, "selected");
    node_modules_fixed_4096_sparse_4097, node_modules_fixed_4096_sparse_4097_competitive => (49; 0usize, 4097usize, false, "fixed_4096");
    node_modules_common_prefix_sparse_4097, node_modules_common_prefix_sparse_4097_competitive => (50; 0usize, 4097usize, false, "common_prefix");
    node_modules_literal_set_sparse_4097, node_modules_literal_set_sparse_4097_competitive => (51; 0usize, 4097usize, false, "literal_set");
    node_modules_selected_dense_4097, node_modules_selected_dense_4097_competitive => (52; 0usize, 4097usize, true, "selected");
    node_modules_fixed_4096_dense_4097, node_modules_fixed_4096_dense_4097_competitive => (53; 0usize, 4097usize, true, "fixed_4096");
    node_modules_common_prefix_dense_4097, node_modules_common_prefix_dense_4097_competitive => (54; 0usize, 4097usize, true, "common_prefix");
    node_modules_literal_set_dense_4097, node_modules_literal_set_dense_4097_competitive => (55; 0usize, 4097usize, true, "literal_set");
    node_modules_selected_sparse_5940, node_modules_selected_sparse_5940_competitive => (56; 0usize, 5940usize, false, "selected");
    node_modules_fixed_4096_sparse_5940, node_modules_fixed_4096_sparse_5940_competitive => (57; 0usize, 5940usize, false, "fixed_4096");
    node_modules_common_prefix_sparse_5940, node_modules_common_prefix_sparse_5940_competitive => (58; 0usize, 5940usize, false, "common_prefix");
    node_modules_literal_set_sparse_5940, node_modules_literal_set_sparse_5940_competitive => (59; 0usize, 5940usize, false, "literal_set");
    node_modules_selected_dense_5940, node_modules_selected_dense_5940_competitive => (60; 0usize, 5940usize, true, "selected");
    node_modules_fixed_4096_dense_5940, node_modules_fixed_4096_dense_5940_competitive => (61; 0usize, 5940usize, true, "fixed_4096");
    node_modules_common_prefix_dense_5940, node_modules_common_prefix_dense_5940_competitive => (62; 0usize, 5940usize, true, "common_prefix");
    node_modules_literal_set_dense_5940, node_modules_literal_set_dense_5940_competitive => (63; 0usize, 5940usize, true, "literal_set");
    node_modules_selected_sparse_11020, node_modules_selected_sparse_11020_competitive => (64; 0usize, 11020usize, false, "selected");
    node_modules_fixed_4096_sparse_11020, node_modules_fixed_4096_sparse_11020_competitive => (65; 0usize, 11020usize, false, "fixed_4096");
    node_modules_common_prefix_sparse_11020, node_modules_common_prefix_sparse_11020_competitive => (66; 0usize, 11020usize, false, "common_prefix");
    node_modules_literal_set_sparse_11020, node_modules_literal_set_sparse_11020_competitive => (67; 0usize, 11020usize, false, "literal_set");
    node_modules_selected_dense_11020, node_modules_selected_dense_11020_competitive => (68; 0usize, 11020usize, true, "selected");
    node_modules_fixed_4096_dense_11020, node_modules_fixed_4096_dense_11020_competitive => (69; 0usize, 11020usize, true, "fixed_4096");
    node_modules_common_prefix_dense_11020, node_modules_common_prefix_dense_11020_competitive => (70; 0usize, 11020usize, true, "common_prefix");
    node_modules_literal_set_dense_11020, node_modules_literal_set_dense_11020_competitive => (71; 0usize, 11020usize, true, "literal_set");
    node_modules_selected_sparse_11021, node_modules_selected_sparse_11021_competitive => (72; 0usize, 11021usize, false, "selected");
    node_modules_fixed_4096_sparse_11021, node_modules_fixed_4096_sparse_11021_competitive => (73; 0usize, 11021usize, false, "fixed_4096");
    node_modules_common_prefix_sparse_11021, node_modules_common_prefix_sparse_11021_competitive => (74; 0usize, 11021usize, false, "common_prefix");
    node_modules_literal_set_sparse_11021, node_modules_literal_set_sparse_11021_competitive => (75; 0usize, 11021usize, false, "literal_set");
    node_modules_selected_dense_11021, node_modules_selected_dense_11021_competitive => (76; 0usize, 11021usize, true, "selected");
    node_modules_fixed_4096_dense_11021, node_modules_fixed_4096_dense_11021_competitive => (77; 0usize, 11021usize, true, "fixed_4096");
    node_modules_common_prefix_dense_11021, node_modules_common_prefix_dense_11021_competitive => (78; 0usize, 11021usize, true, "common_prefix");
    node_modules_literal_set_dense_11021, node_modules_literal_set_dense_11021_competitive => (79; 0usize, 11021usize, true, "literal_set");
    node_modules_selected_sparse_11022, node_modules_selected_sparse_11022_competitive => (80; 0usize, 11022usize, false, "selected");
    node_modules_fixed_4096_sparse_11022, node_modules_fixed_4096_sparse_11022_competitive => (81; 0usize, 11022usize, false, "fixed_4096");
    node_modules_common_prefix_sparse_11022, node_modules_common_prefix_sparse_11022_competitive => (82; 0usize, 11022usize, false, "common_prefix");
    node_modules_literal_set_sparse_11022, node_modules_literal_set_sparse_11022_competitive => (83; 0usize, 11022usize, false, "literal_set");
    node_modules_selected_dense_11022, node_modules_selected_dense_11022_competitive => (84; 0usize, 11022usize, true, "selected");
    node_modules_fixed_4096_dense_11022, node_modules_fixed_4096_dense_11022_competitive => (85; 0usize, 11022usize, true, "fixed_4096");
    node_modules_common_prefix_dense_11022, node_modules_common_prefix_dense_11022_competitive => (86; 0usize, 11022usize, true, "common_prefix");
    node_modules_literal_set_dense_11022, node_modules_literal_set_dense_11022_competitive => (87; 0usize, 11022usize, true, "literal_set");
    node_modules_selected_sparse_22042, node_modules_selected_sparse_22042_competitive => (88; 0usize, 22042usize, false, "selected");
    node_modules_fixed_4096_sparse_22042, node_modules_fixed_4096_sparse_22042_competitive => (89; 0usize, 22042usize, false, "fixed_4096");
    node_modules_common_prefix_sparse_22042, node_modules_common_prefix_sparse_22042_competitive => (90; 0usize, 22042usize, false, "common_prefix");
    node_modules_literal_set_sparse_22042, node_modules_literal_set_sparse_22042_competitive => (91; 0usize, 22042usize, false, "literal_set");
    node_modules_selected_dense_22042, node_modules_selected_dense_22042_competitive => (92; 0usize, 22042usize, true, "selected");
    node_modules_fixed_4096_dense_22042, node_modules_fixed_4096_dense_22042_competitive => (93; 0usize, 22042usize, true, "fixed_4096");
    node_modules_common_prefix_dense_22042, node_modules_common_prefix_dense_22042_competitive => (94; 0usize, 22042usize, true, "common_prefix");
    node_modules_literal_set_dense_22042, node_modules_literal_set_dense_22042_competitive => (95; 0usize, 22042usize, true, "literal_set");
    web_assets_selected_sparse_311, web_assets_selected_sparse_311_competitive => (96; 1usize, 311usize, false, "selected");
    web_assets_fixed_4096_sparse_311, web_assets_fixed_4096_sparse_311_competitive => (97; 1usize, 311usize, false, "fixed_4096");
    web_assets_common_prefix_sparse_311, web_assets_common_prefix_sparse_311_competitive => (98; 1usize, 311usize, false, "common_prefix");
    web_assets_literal_set_sparse_311, web_assets_literal_set_sparse_311_competitive => (99; 1usize, 311usize, false, "literal_set");
    web_assets_selected_dense_311, web_assets_selected_dense_311_competitive => (100; 1usize, 311usize, true, "selected");
    web_assets_fixed_4096_dense_311, web_assets_fixed_4096_dense_311_competitive => (101; 1usize, 311usize, true, "fixed_4096");
    web_assets_common_prefix_dense_311, web_assets_common_prefix_dense_311_competitive => (102; 1usize, 311usize, true, "common_prefix");
    web_assets_literal_set_dense_311, web_assets_literal_set_dense_311_competitive => (103; 1usize, 311usize, true, "literal_set");
    web_assets_selected_sparse_621, web_assets_selected_sparse_621_competitive => (104; 1usize, 621usize, false, "selected");
    web_assets_fixed_4096_sparse_621, web_assets_fixed_4096_sparse_621_competitive => (105; 1usize, 621usize, false, "fixed_4096");
    web_assets_common_prefix_sparse_621, web_assets_common_prefix_sparse_621_competitive => (106; 1usize, 621usize, false, "common_prefix");
    web_assets_literal_set_sparse_621, web_assets_literal_set_sparse_621_competitive => (107; 1usize, 621usize, false, "literal_set");
    web_assets_selected_dense_621, web_assets_selected_dense_621_competitive => (108; 1usize, 621usize, true, "selected");
    web_assets_fixed_4096_dense_621, web_assets_fixed_4096_dense_621_competitive => (109; 1usize, 621usize, true, "fixed_4096");
    web_assets_common_prefix_dense_621, web_assets_common_prefix_dense_621_competitive => (110; 1usize, 621usize, true, "common_prefix");
    web_assets_literal_set_dense_621, web_assets_literal_set_dense_621_competitive => (111; 1usize, 621usize, true, "literal_set");
    web_assets_selected_sparse_622, web_assets_selected_sparse_622_competitive => (112; 1usize, 622usize, false, "selected");
    web_assets_fixed_4096_sparse_622, web_assets_fixed_4096_sparse_622_competitive => (113; 1usize, 622usize, false, "fixed_4096");
    web_assets_common_prefix_sparse_622, web_assets_common_prefix_sparse_622_competitive => (114; 1usize, 622usize, false, "common_prefix");
    web_assets_literal_set_sparse_622, web_assets_literal_set_sparse_622_competitive => (115; 1usize, 622usize, false, "literal_set");
    web_assets_selected_dense_622, web_assets_selected_dense_622_competitive => (116; 1usize, 622usize, true, "selected");
    web_assets_fixed_4096_dense_622, web_assets_fixed_4096_dense_622_competitive => (117; 1usize, 622usize, true, "fixed_4096");
    web_assets_common_prefix_dense_622, web_assets_common_prefix_dense_622_competitive => (118; 1usize, 622usize, true, "common_prefix");
    web_assets_literal_set_dense_622, web_assets_literal_set_dense_622_competitive => (119; 1usize, 622usize, true, "literal_set");
    web_assets_selected_sparse_623, web_assets_selected_sparse_623_competitive => (120; 1usize, 623usize, false, "selected");
    web_assets_fixed_4096_sparse_623, web_assets_fixed_4096_sparse_623_competitive => (121; 1usize, 623usize, false, "fixed_4096");
    web_assets_common_prefix_sparse_623, web_assets_common_prefix_sparse_623_competitive => (122; 1usize, 623usize, false, "common_prefix");
    web_assets_literal_set_sparse_623, web_assets_literal_set_sparse_623_competitive => (123; 1usize, 623usize, false, "literal_set");
    web_assets_selected_dense_623, web_assets_selected_dense_623_competitive => (124; 1usize, 623usize, true, "selected");
    web_assets_fixed_4096_dense_623, web_assets_fixed_4096_dense_623_competitive => (125; 1usize, 623usize, true, "fixed_4096");
    web_assets_common_prefix_dense_623, web_assets_common_prefix_dense_623_competitive => (126; 1usize, 623usize, true, "common_prefix");
    web_assets_literal_set_dense_623, web_assets_literal_set_dense_623_competitive => (127; 1usize, 623usize, true, "literal_set");
    web_assets_selected_sparse_4095, web_assets_selected_sparse_4095_competitive => (128; 1usize, 4095usize, false, "selected");
    web_assets_fixed_4096_sparse_4095, web_assets_fixed_4096_sparse_4095_competitive => (129; 1usize, 4095usize, false, "fixed_4096");
    web_assets_common_prefix_sparse_4095, web_assets_common_prefix_sparse_4095_competitive => (130; 1usize, 4095usize, false, "common_prefix");
    web_assets_literal_set_sparse_4095, web_assets_literal_set_sparse_4095_competitive => (131; 1usize, 4095usize, false, "literal_set");
    web_assets_selected_dense_4095, web_assets_selected_dense_4095_competitive => (132; 1usize, 4095usize, true, "selected");
    web_assets_fixed_4096_dense_4095, web_assets_fixed_4096_dense_4095_competitive => (133; 1usize, 4095usize, true, "fixed_4096");
    web_assets_common_prefix_dense_4095, web_assets_common_prefix_dense_4095_competitive => (134; 1usize, 4095usize, true, "common_prefix");
    web_assets_literal_set_dense_4095, web_assets_literal_set_dense_4095_competitive => (135; 1usize, 4095usize, true, "literal_set");
    web_assets_selected_sparse_4096, web_assets_selected_sparse_4096_competitive => (136; 1usize, 4096usize, false, "selected");
    web_assets_fixed_4096_sparse_4096, web_assets_fixed_4096_sparse_4096_competitive => (137; 1usize, 4096usize, false, "fixed_4096");
    web_assets_common_prefix_sparse_4096, web_assets_common_prefix_sparse_4096_competitive => (138; 1usize, 4096usize, false, "common_prefix");
    web_assets_literal_set_sparse_4096, web_assets_literal_set_sparse_4096_competitive => (139; 1usize, 4096usize, false, "literal_set");
    web_assets_selected_dense_4096, web_assets_selected_dense_4096_competitive => (140; 1usize, 4096usize, true, "selected");
    web_assets_fixed_4096_dense_4096, web_assets_fixed_4096_dense_4096_competitive => (141; 1usize, 4096usize, true, "fixed_4096");
    web_assets_common_prefix_dense_4096, web_assets_common_prefix_dense_4096_competitive => (142; 1usize, 4096usize, true, "common_prefix");
    web_assets_literal_set_dense_4096, web_assets_literal_set_dense_4096_competitive => (143; 1usize, 4096usize, true, "literal_set");
    web_assets_selected_sparse_4097, web_assets_selected_sparse_4097_competitive => (144; 1usize, 4097usize, false, "selected");
    web_assets_fixed_4096_sparse_4097, web_assets_fixed_4096_sparse_4097_competitive => (145; 1usize, 4097usize, false, "fixed_4096");
    web_assets_common_prefix_sparse_4097, web_assets_common_prefix_sparse_4097_competitive => (146; 1usize, 4097usize, false, "common_prefix");
    web_assets_literal_set_sparse_4097, web_assets_literal_set_sparse_4097_competitive => (147; 1usize, 4097usize, false, "literal_set");
    web_assets_selected_dense_4097, web_assets_selected_dense_4097_competitive => (148; 1usize, 4097usize, true, "selected");
    web_assets_fixed_4096_dense_4097, web_assets_fixed_4096_dense_4097_competitive => (149; 1usize, 4097usize, true, "fixed_4096");
    web_assets_common_prefix_dense_4097, web_assets_common_prefix_dense_4097_competitive => (150; 1usize, 4097usize, true, "common_prefix");
    web_assets_literal_set_dense_4097, web_assets_literal_set_dense_4097_competitive => (151; 1usize, 4097usize, true, "literal_set");
    web_assets_selected_sparse_4945, web_assets_selected_sparse_4945_competitive => (152; 1usize, 4945usize, false, "selected");
    web_assets_fixed_4096_sparse_4945, web_assets_fixed_4096_sparse_4945_competitive => (153; 1usize, 4945usize, false, "fixed_4096");
    web_assets_common_prefix_sparse_4945, web_assets_common_prefix_sparse_4945_competitive => (154; 1usize, 4945usize, false, "common_prefix");
    web_assets_literal_set_sparse_4945, web_assets_literal_set_sparse_4945_competitive => (155; 1usize, 4945usize, false, "literal_set");
    web_assets_selected_dense_4945, web_assets_selected_dense_4945_competitive => (156; 1usize, 4945usize, true, "selected");
    web_assets_fixed_4096_dense_4945, web_assets_fixed_4096_dense_4945_competitive => (157; 1usize, 4945usize, true, "fixed_4096");
    web_assets_common_prefix_dense_4945, web_assets_common_prefix_dense_4945_competitive => (158; 1usize, 4945usize, true, "common_prefix");
    web_assets_literal_set_dense_4945, web_assets_literal_set_dense_4945_competitive => (159; 1usize, 4945usize, true, "literal_set");
    web_assets_selected_sparse_9267, web_assets_selected_sparse_9267_competitive => (160; 1usize, 9267usize, false, "selected");
    web_assets_fixed_4096_sparse_9267, web_assets_fixed_4096_sparse_9267_competitive => (161; 1usize, 9267usize, false, "fixed_4096");
    web_assets_common_prefix_sparse_9267, web_assets_common_prefix_sparse_9267_competitive => (162; 1usize, 9267usize, false, "common_prefix");
    web_assets_literal_set_sparse_9267, web_assets_literal_set_sparse_9267_competitive => (163; 1usize, 9267usize, false, "literal_set");
    web_assets_selected_dense_9267, web_assets_selected_dense_9267_competitive => (164; 1usize, 9267usize, true, "selected");
    web_assets_fixed_4096_dense_9267, web_assets_fixed_4096_dense_9267_competitive => (165; 1usize, 9267usize, true, "fixed_4096");
    web_assets_common_prefix_dense_9267, web_assets_common_prefix_dense_9267_competitive => (166; 1usize, 9267usize, true, "common_prefix");
    web_assets_literal_set_dense_9267, web_assets_literal_set_dense_9267_competitive => (167; 1usize, 9267usize, true, "literal_set");
    web_assets_selected_sparse_9268, web_assets_selected_sparse_9268_competitive => (168; 1usize, 9268usize, false, "selected");
    web_assets_fixed_4096_sparse_9268, web_assets_fixed_4096_sparse_9268_competitive => (169; 1usize, 9268usize, false, "fixed_4096");
    web_assets_common_prefix_sparse_9268, web_assets_common_prefix_sparse_9268_competitive => (170; 1usize, 9268usize, false, "common_prefix");
    web_assets_literal_set_sparse_9268, web_assets_literal_set_sparse_9268_competitive => (171; 1usize, 9268usize, false, "literal_set");
    web_assets_selected_dense_9268, web_assets_selected_dense_9268_competitive => (172; 1usize, 9268usize, true, "selected");
    web_assets_fixed_4096_dense_9268, web_assets_fixed_4096_dense_9268_competitive => (173; 1usize, 9268usize, true, "fixed_4096");
    web_assets_common_prefix_dense_9268, web_assets_common_prefix_dense_9268_competitive => (174; 1usize, 9268usize, true, "common_prefix");
    web_assets_literal_set_dense_9268, web_assets_literal_set_dense_9268_competitive => (175; 1usize, 9268usize, true, "literal_set");
    web_assets_selected_sparse_9269, web_assets_selected_sparse_9269_competitive => (176; 1usize, 9269usize, false, "selected");
    web_assets_fixed_4096_sparse_9269, web_assets_fixed_4096_sparse_9269_competitive => (177; 1usize, 9269usize, false, "fixed_4096");
    web_assets_common_prefix_sparse_9269, web_assets_common_prefix_sparse_9269_competitive => (178; 1usize, 9269usize, false, "common_prefix");
    web_assets_literal_set_sparse_9269, web_assets_literal_set_sparse_9269_competitive => (179; 1usize, 9269usize, false, "literal_set");
    web_assets_selected_dense_9269, web_assets_selected_dense_9269_competitive => (180; 1usize, 9269usize, true, "selected");
    web_assets_fixed_4096_dense_9269, web_assets_fixed_4096_dense_9269_competitive => (181; 1usize, 9269usize, true, "fixed_4096");
    web_assets_common_prefix_dense_9269, web_assets_common_prefix_dense_9269_competitive => (182; 1usize, 9269usize, true, "common_prefix");
    web_assets_literal_set_dense_9269, web_assets_literal_set_dense_9269_competitive => (183; 1usize, 9269usize, true, "literal_set");
    web_assets_selected_sparse_18536, web_assets_selected_sparse_18536_competitive => (184; 1usize, 18536usize, false, "selected");
    web_assets_fixed_4096_sparse_18536, web_assets_fixed_4096_sparse_18536_competitive => (185; 1usize, 18536usize, false, "fixed_4096");
    web_assets_common_prefix_sparse_18536, web_assets_common_prefix_sparse_18536_competitive => (186; 1usize, 18536usize, false, "common_prefix");
    web_assets_literal_set_sparse_18536, web_assets_literal_set_sparse_18536_competitive => (187; 1usize, 18536usize, false, "literal_set");
    web_assets_selected_dense_18536, web_assets_selected_dense_18536_competitive => (188; 1usize, 18536usize, true, "selected");
    web_assets_fixed_4096_dense_18536, web_assets_fixed_4096_dense_18536_competitive => (189; 1usize, 18536usize, true, "fixed_4096");
    web_assets_common_prefix_dense_18536, web_assets_common_prefix_dense_18536_competitive => (190; 1usize, 18536usize, true, "common_prefix");
    web_assets_literal_set_dense_18536, web_assets_literal_set_dense_18536_competitive => (191; 1usize, 18536usize, true, "literal_set");
    packages_selected_sparse_277, packages_selected_sparse_277_competitive => (192; 2usize, 277usize, false, "selected");
    packages_fixed_4096_sparse_277, packages_fixed_4096_sparse_277_competitive => (193; 2usize, 277usize, false, "fixed_4096");
    packages_common_prefix_sparse_277, packages_common_prefix_sparse_277_competitive => (194; 2usize, 277usize, false, "common_prefix");
    packages_literal_set_sparse_277, packages_literal_set_sparse_277_competitive => (195; 2usize, 277usize, false, "literal_set");
    packages_selected_dense_277, packages_selected_dense_277_competitive => (196; 2usize, 277usize, true, "selected");
    packages_fixed_4096_dense_277, packages_fixed_4096_dense_277_competitive => (197; 2usize, 277usize, true, "fixed_4096");
    packages_common_prefix_dense_277, packages_common_prefix_dense_277_competitive => (198; 2usize, 277usize, true, "common_prefix");
    packages_literal_set_dense_277, packages_literal_set_dense_277_competitive => (199; 2usize, 277usize, true, "literal_set");
    packages_selected_sparse_554, packages_selected_sparse_554_competitive => (200; 2usize, 554usize, false, "selected");
    packages_fixed_4096_sparse_554, packages_fixed_4096_sparse_554_competitive => (201; 2usize, 554usize, false, "fixed_4096");
    packages_common_prefix_sparse_554, packages_common_prefix_sparse_554_competitive => (202; 2usize, 554usize, false, "common_prefix");
    packages_literal_set_sparse_554, packages_literal_set_sparse_554_competitive => (203; 2usize, 554usize, false, "literal_set");
    packages_selected_dense_554, packages_selected_dense_554_competitive => (204; 2usize, 554usize, true, "selected");
    packages_fixed_4096_dense_554, packages_fixed_4096_dense_554_competitive => (205; 2usize, 554usize, true, "fixed_4096");
    packages_common_prefix_dense_554, packages_common_prefix_dense_554_competitive => (206; 2usize, 554usize, true, "common_prefix");
    packages_literal_set_dense_554, packages_literal_set_dense_554_competitive => (207; 2usize, 554usize, true, "literal_set");
    packages_selected_sparse_555, packages_selected_sparse_555_competitive => (208; 2usize, 555usize, false, "selected");
    packages_fixed_4096_sparse_555, packages_fixed_4096_sparse_555_competitive => (209; 2usize, 555usize, false, "fixed_4096");
    packages_common_prefix_sparse_555, packages_common_prefix_sparse_555_competitive => (210; 2usize, 555usize, false, "common_prefix");
    packages_literal_set_sparse_555, packages_literal_set_sparse_555_competitive => (211; 2usize, 555usize, false, "literal_set");
    packages_selected_dense_555, packages_selected_dense_555_competitive => (212; 2usize, 555usize, true, "selected");
    packages_fixed_4096_dense_555, packages_fixed_4096_dense_555_competitive => (213; 2usize, 555usize, true, "fixed_4096");
    packages_common_prefix_dense_555, packages_common_prefix_dense_555_competitive => (214; 2usize, 555usize, true, "common_prefix");
    packages_literal_set_dense_555, packages_literal_set_dense_555_competitive => (215; 2usize, 555usize, true, "literal_set");
    packages_selected_sparse_556, packages_selected_sparse_556_competitive => (216; 2usize, 556usize, false, "selected");
    packages_fixed_4096_sparse_556, packages_fixed_4096_sparse_556_competitive => (217; 2usize, 556usize, false, "fixed_4096");
    packages_common_prefix_sparse_556, packages_common_prefix_sparse_556_competitive => (218; 2usize, 556usize, false, "common_prefix");
    packages_literal_set_sparse_556, packages_literal_set_sparse_556_competitive => (219; 2usize, 556usize, false, "literal_set");
    packages_selected_dense_556, packages_selected_dense_556_competitive => (220; 2usize, 556usize, true, "selected");
    packages_fixed_4096_dense_556, packages_fixed_4096_dense_556_competitive => (221; 2usize, 556usize, true, "fixed_4096");
    packages_common_prefix_dense_556, packages_common_prefix_dense_556_competitive => (222; 2usize, 556usize, true, "common_prefix");
    packages_literal_set_dense_556, packages_literal_set_dense_556_competitive => (223; 2usize, 556usize, true, "literal_set");
    packages_selected_sparse_4095, packages_selected_sparse_4095_competitive => (224; 2usize, 4095usize, false, "selected");
    packages_fixed_4096_sparse_4095, packages_fixed_4096_sparse_4095_competitive => (225; 2usize, 4095usize, false, "fixed_4096");
    packages_common_prefix_sparse_4095, packages_common_prefix_sparse_4095_competitive => (226; 2usize, 4095usize, false, "common_prefix");
    packages_literal_set_sparse_4095, packages_literal_set_sparse_4095_competitive => (227; 2usize, 4095usize, false, "literal_set");
    packages_selected_dense_4095, packages_selected_dense_4095_competitive => (228; 2usize, 4095usize, true, "selected");
    packages_fixed_4096_dense_4095, packages_fixed_4096_dense_4095_competitive => (229; 2usize, 4095usize, true, "fixed_4096");
    packages_common_prefix_dense_4095, packages_common_prefix_dense_4095_competitive => (230; 2usize, 4095usize, true, "common_prefix");
    packages_literal_set_dense_4095, packages_literal_set_dense_4095_competitive => (231; 2usize, 4095usize, true, "literal_set");
    packages_selected_sparse_4096, packages_selected_sparse_4096_competitive => (232; 2usize, 4096usize, false, "selected");
    packages_fixed_4096_sparse_4096, packages_fixed_4096_sparse_4096_competitive => (233; 2usize, 4096usize, false, "fixed_4096");
    packages_common_prefix_sparse_4096, packages_common_prefix_sparse_4096_competitive => (234; 2usize, 4096usize, false, "common_prefix");
    packages_literal_set_sparse_4096, packages_literal_set_sparse_4096_competitive => (235; 2usize, 4096usize, false, "literal_set");
    packages_selected_dense_4096, packages_selected_dense_4096_competitive => (236; 2usize, 4096usize, true, "selected");
    packages_fixed_4096_dense_4096, packages_fixed_4096_dense_4096_competitive => (237; 2usize, 4096usize, true, "fixed_4096");
    packages_common_prefix_dense_4096, packages_common_prefix_dense_4096_competitive => (238; 2usize, 4096usize, true, "common_prefix");
    packages_literal_set_dense_4096, packages_literal_set_dense_4096_competitive => (239; 2usize, 4096usize, true, "literal_set");
    packages_selected_sparse_4097, packages_selected_sparse_4097_competitive => (240; 2usize, 4097usize, false, "selected");
    packages_fixed_4096_sparse_4097, packages_fixed_4096_sparse_4097_competitive => (241; 2usize, 4097usize, false, "fixed_4096");
    packages_common_prefix_sparse_4097, packages_common_prefix_sparse_4097_competitive => (242; 2usize, 4097usize, false, "common_prefix");
    packages_literal_set_sparse_4097, packages_literal_set_sparse_4097_competitive => (243; 2usize, 4097usize, false, "literal_set");
    packages_selected_dense_4097, packages_selected_dense_4097_competitive => (244; 2usize, 4097usize, true, "selected");
    packages_fixed_4096_dense_4097, packages_fixed_4096_dense_4097_competitive => (245; 2usize, 4097usize, true, "fixed_4096");
    packages_common_prefix_dense_4097, packages_common_prefix_dense_4097_competitive => (246; 2usize, 4097usize, true, "common_prefix");
    packages_literal_set_dense_4097, packages_literal_set_dense_4097_competitive => (247; 2usize, 4097usize, true, "literal_set");
    packages_selected_sparse_4911, packages_selected_sparse_4911_competitive => (248; 2usize, 4911usize, false, "selected");
    packages_fixed_4096_sparse_4911, packages_fixed_4096_sparse_4911_competitive => (249; 2usize, 4911usize, false, "fixed_4096");
    packages_common_prefix_sparse_4911, packages_common_prefix_sparse_4911_competitive => (250; 2usize, 4911usize, false, "common_prefix");
    packages_literal_set_sparse_4911, packages_literal_set_sparse_4911_competitive => (251; 2usize, 4911usize, false, "literal_set");
    packages_selected_dense_4911, packages_selected_dense_4911_competitive => (252; 2usize, 4911usize, true, "selected");
    packages_fixed_4096_dense_4911, packages_fixed_4096_dense_4911_competitive => (253; 2usize, 4911usize, true, "fixed_4096");
    packages_common_prefix_dense_4911, packages_common_prefix_dense_4911_competitive => (254; 2usize, 4911usize, true, "common_prefix");
    packages_literal_set_dense_4911, packages_literal_set_dense_4911_competitive => (255; 2usize, 4911usize, true, "literal_set");
    packages_selected_sparse_9267, packages_selected_sparse_9267_competitive => (256; 2usize, 9267usize, false, "selected");
    packages_fixed_4096_sparse_9267, packages_fixed_4096_sparse_9267_competitive => (257; 2usize, 9267usize, false, "fixed_4096");
    packages_common_prefix_sparse_9267, packages_common_prefix_sparse_9267_competitive => (258; 2usize, 9267usize, false, "common_prefix");
    packages_literal_set_sparse_9267, packages_literal_set_sparse_9267_competitive => (259; 2usize, 9267usize, false, "literal_set");
    packages_selected_dense_9267, packages_selected_dense_9267_competitive => (260; 2usize, 9267usize, true, "selected");
    packages_fixed_4096_dense_9267, packages_fixed_4096_dense_9267_competitive => (261; 2usize, 9267usize, true, "fixed_4096");
    packages_common_prefix_dense_9267, packages_common_prefix_dense_9267_competitive => (262; 2usize, 9267usize, true, "common_prefix");
    packages_literal_set_dense_9267, packages_literal_set_dense_9267_competitive => (263; 2usize, 9267usize, true, "literal_set");
    packages_selected_sparse_9268, packages_selected_sparse_9268_competitive => (264; 2usize, 9268usize, false, "selected");
    packages_fixed_4096_sparse_9268, packages_fixed_4096_sparse_9268_competitive => (265; 2usize, 9268usize, false, "fixed_4096");
    packages_common_prefix_sparse_9268, packages_common_prefix_sparse_9268_competitive => (266; 2usize, 9268usize, false, "common_prefix");
    packages_literal_set_sparse_9268, packages_literal_set_sparse_9268_competitive => (267; 2usize, 9268usize, false, "literal_set");
    packages_selected_dense_9268, packages_selected_dense_9268_competitive => (268; 2usize, 9268usize, true, "selected");
    packages_fixed_4096_dense_9268, packages_fixed_4096_dense_9268_competitive => (269; 2usize, 9268usize, true, "fixed_4096");
    packages_common_prefix_dense_9268, packages_common_prefix_dense_9268_competitive => (270; 2usize, 9268usize, true, "common_prefix");
    packages_literal_set_dense_9268, packages_literal_set_dense_9268_competitive => (271; 2usize, 9268usize, true, "literal_set");
    packages_selected_sparse_9269, packages_selected_sparse_9269_competitive => (272; 2usize, 9269usize, false, "selected");
    packages_fixed_4096_sparse_9269, packages_fixed_4096_sparse_9269_competitive => (273; 2usize, 9269usize, false, "fixed_4096");
    packages_common_prefix_sparse_9269, packages_common_prefix_sparse_9269_competitive => (274; 2usize, 9269usize, false, "common_prefix");
    packages_literal_set_sparse_9269, packages_literal_set_sparse_9269_competitive => (275; 2usize, 9269usize, false, "literal_set");
    packages_selected_dense_9269, packages_selected_dense_9269_competitive => (276; 2usize, 9269usize, true, "selected");
    packages_fixed_4096_dense_9269, packages_fixed_4096_dense_9269_competitive => (277; 2usize, 9269usize, true, "fixed_4096");
    packages_common_prefix_dense_9269, packages_common_prefix_dense_9269_competitive => (278; 2usize, 9269usize, true, "common_prefix");
    packages_literal_set_dense_9269, packages_literal_set_dense_9269_competitive => (279; 2usize, 9269usize, true, "literal_set");
    packages_selected_sparse_18536, packages_selected_sparse_18536_competitive => (280; 2usize, 18536usize, false, "selected");
    packages_fixed_4096_sparse_18536, packages_fixed_4096_sparse_18536_competitive => (281; 2usize, 18536usize, false, "fixed_4096");
    packages_common_prefix_sparse_18536, packages_common_prefix_sparse_18536_competitive => (282; 2usize, 18536usize, false, "common_prefix");
    packages_literal_set_sparse_18536, packages_literal_set_sparse_18536_competitive => (283; 2usize, 18536usize, false, "literal_set");
    packages_selected_dense_18536, packages_selected_dense_18536_competitive => (284; 2usize, 18536usize, true, "selected");
    packages_fixed_4096_dense_18536, packages_fixed_4096_dense_18536_competitive => (285; 2usize, 18536usize, true, "fixed_4096");
    packages_common_prefix_dense_18536, packages_common_prefix_dense_18536_competitive => (286; 2usize, 18536usize, true, "common_prefix");
    packages_literal_set_dense_18536, packages_literal_set_dense_18536_competitive => (287; 2usize, 18536usize, true, "literal_set");
    vendor_selected_sparse_258, vendor_selected_sparse_258_competitive => (288; 3usize, 258usize, false, "selected");
    vendor_fixed_4096_sparse_258, vendor_fixed_4096_sparse_258_competitive => (289; 3usize, 258usize, false, "fixed_4096");
    vendor_common_prefix_sparse_258, vendor_common_prefix_sparse_258_competitive => (290; 3usize, 258usize, false, "common_prefix");
    vendor_literal_set_sparse_258, vendor_literal_set_sparse_258_competitive => (291; 3usize, 258usize, false, "literal_set");
    vendor_selected_dense_258, vendor_selected_dense_258_competitive => (292; 3usize, 258usize, true, "selected");
    vendor_fixed_4096_dense_258, vendor_fixed_4096_dense_258_competitive => (293; 3usize, 258usize, true, "fixed_4096");
    vendor_common_prefix_dense_258, vendor_common_prefix_dense_258_competitive => (294; 3usize, 258usize, true, "common_prefix");
    vendor_literal_set_dense_258, vendor_literal_set_dense_258_competitive => (295; 3usize, 258usize, true, "literal_set");
    vendor_selected_sparse_516, vendor_selected_sparse_516_competitive => (296; 3usize, 516usize, false, "selected");
    vendor_fixed_4096_sparse_516, vendor_fixed_4096_sparse_516_competitive => (297; 3usize, 516usize, false, "fixed_4096");
    vendor_common_prefix_sparse_516, vendor_common_prefix_sparse_516_competitive => (298; 3usize, 516usize, false, "common_prefix");
    vendor_literal_set_sparse_516, vendor_literal_set_sparse_516_competitive => (299; 3usize, 516usize, false, "literal_set");
    vendor_selected_dense_516, vendor_selected_dense_516_competitive => (300; 3usize, 516usize, true, "selected");
    vendor_fixed_4096_dense_516, vendor_fixed_4096_dense_516_competitive => (301; 3usize, 516usize, true, "fixed_4096");
    vendor_common_prefix_dense_516, vendor_common_prefix_dense_516_competitive => (302; 3usize, 516usize, true, "common_prefix");
    vendor_literal_set_dense_516, vendor_literal_set_dense_516_competitive => (303; 3usize, 516usize, true, "literal_set");
    vendor_selected_sparse_517, vendor_selected_sparse_517_competitive => (304; 3usize, 517usize, false, "selected");
    vendor_fixed_4096_sparse_517, vendor_fixed_4096_sparse_517_competitive => (305; 3usize, 517usize, false, "fixed_4096");
    vendor_common_prefix_sparse_517, vendor_common_prefix_sparse_517_competitive => (306; 3usize, 517usize, false, "common_prefix");
    vendor_literal_set_sparse_517, vendor_literal_set_sparse_517_competitive => (307; 3usize, 517usize, false, "literal_set");
    vendor_selected_dense_517, vendor_selected_dense_517_competitive => (308; 3usize, 517usize, true, "selected");
    vendor_fixed_4096_dense_517, vendor_fixed_4096_dense_517_competitive => (309; 3usize, 517usize, true, "fixed_4096");
    vendor_common_prefix_dense_517, vendor_common_prefix_dense_517_competitive => (310; 3usize, 517usize, true, "common_prefix");
    vendor_literal_set_dense_517, vendor_literal_set_dense_517_competitive => (311; 3usize, 517usize, true, "literal_set");
    vendor_selected_sparse_518, vendor_selected_sparse_518_competitive => (312; 3usize, 518usize, false, "selected");
    vendor_fixed_4096_sparse_518, vendor_fixed_4096_sparse_518_competitive => (313; 3usize, 518usize, false, "fixed_4096");
    vendor_common_prefix_sparse_518, vendor_common_prefix_sparse_518_competitive => (314; 3usize, 518usize, false, "common_prefix");
    vendor_literal_set_sparse_518, vendor_literal_set_sparse_518_competitive => (315; 3usize, 518usize, false, "literal_set");
    vendor_selected_dense_518, vendor_selected_dense_518_competitive => (316; 3usize, 518usize, true, "selected");
    vendor_fixed_4096_dense_518, vendor_fixed_4096_dense_518_competitive => (317; 3usize, 518usize, true, "fixed_4096");
    vendor_common_prefix_dense_518, vendor_common_prefix_dense_518_competitive => (318; 3usize, 518usize, true, "common_prefix");
    vendor_literal_set_dense_518, vendor_literal_set_dense_518_competitive => (319; 3usize, 518usize, true, "literal_set");
    vendor_selected_sparse_4095, vendor_selected_sparse_4095_competitive => (320; 3usize, 4095usize, false, "selected");
    vendor_fixed_4096_sparse_4095, vendor_fixed_4096_sparse_4095_competitive => (321; 3usize, 4095usize, false, "fixed_4096");
    vendor_common_prefix_sparse_4095, vendor_common_prefix_sparse_4095_competitive => (322; 3usize, 4095usize, false, "common_prefix");
    vendor_literal_set_sparse_4095, vendor_literal_set_sparse_4095_competitive => (323; 3usize, 4095usize, false, "literal_set");
    vendor_selected_dense_4095, vendor_selected_dense_4095_competitive => (324; 3usize, 4095usize, true, "selected");
    vendor_fixed_4096_dense_4095, vendor_fixed_4096_dense_4095_competitive => (325; 3usize, 4095usize, true, "fixed_4096");
    vendor_common_prefix_dense_4095, vendor_common_prefix_dense_4095_competitive => (326; 3usize, 4095usize, true, "common_prefix");
    vendor_literal_set_dense_4095, vendor_literal_set_dense_4095_competitive => (327; 3usize, 4095usize, true, "literal_set");
    vendor_selected_sparse_4096, vendor_selected_sparse_4096_competitive => (328; 3usize, 4096usize, false, "selected");
    vendor_fixed_4096_sparse_4096, vendor_fixed_4096_sparse_4096_competitive => (329; 3usize, 4096usize, false, "fixed_4096");
    vendor_common_prefix_sparse_4096, vendor_common_prefix_sparse_4096_competitive => (330; 3usize, 4096usize, false, "common_prefix");
    vendor_literal_set_sparse_4096, vendor_literal_set_sparse_4096_competitive => (331; 3usize, 4096usize, false, "literal_set");
    vendor_selected_dense_4096, vendor_selected_dense_4096_competitive => (332; 3usize, 4096usize, true, "selected");
    vendor_fixed_4096_dense_4096, vendor_fixed_4096_dense_4096_competitive => (333; 3usize, 4096usize, true, "fixed_4096");
    vendor_common_prefix_dense_4096, vendor_common_prefix_dense_4096_competitive => (334; 3usize, 4096usize, true, "common_prefix");
    vendor_literal_set_dense_4096, vendor_literal_set_dense_4096_competitive => (335; 3usize, 4096usize, true, "literal_set");
    vendor_selected_sparse_4097, vendor_selected_sparse_4097_competitive => (336; 3usize, 4097usize, false, "selected");
    vendor_fixed_4096_sparse_4097, vendor_fixed_4096_sparse_4097_competitive => (337; 3usize, 4097usize, false, "fixed_4096");
    vendor_common_prefix_sparse_4097, vendor_common_prefix_sparse_4097_competitive => (338; 3usize, 4097usize, false, "common_prefix");
    vendor_literal_set_sparse_4097, vendor_literal_set_sparse_4097_competitive => (339; 3usize, 4097usize, false, "literal_set");
    vendor_selected_dense_4097, vendor_selected_dense_4097_competitive => (340; 3usize, 4097usize, true, "selected");
    vendor_fixed_4096_dense_4097, vendor_fixed_4096_dense_4097_competitive => (341; 3usize, 4097usize, true, "fixed_4096");
    vendor_common_prefix_dense_4097, vendor_common_prefix_dense_4097_competitive => (342; 3usize, 4097usize, true, "common_prefix");
    vendor_literal_set_dense_4097, vendor_literal_set_dense_4097_competitive => (343; 3usize, 4097usize, true, "literal_set");
    vendor_selected_sparse_4892, vendor_selected_sparse_4892_competitive => (344; 3usize, 4892usize, false, "selected");
    vendor_fixed_4096_sparse_4892, vendor_fixed_4096_sparse_4892_competitive => (345; 3usize, 4892usize, false, "fixed_4096");
    vendor_common_prefix_sparse_4892, vendor_common_prefix_sparse_4892_competitive => (346; 3usize, 4892usize, false, "common_prefix");
    vendor_literal_set_sparse_4892, vendor_literal_set_sparse_4892_competitive => (347; 3usize, 4892usize, false, "literal_set");
    vendor_selected_dense_4892, vendor_selected_dense_4892_competitive => (348; 3usize, 4892usize, true, "selected");
    vendor_fixed_4096_dense_4892, vendor_fixed_4096_dense_4892_competitive => (349; 3usize, 4892usize, true, "fixed_4096");
    vendor_common_prefix_dense_4892, vendor_common_prefix_dense_4892_competitive => (350; 3usize, 4892usize, true, "common_prefix");
    vendor_literal_set_dense_4892, vendor_literal_set_dense_4892_competitive => (351; 3usize, 4892usize, true, "literal_set");
    vendor_selected_sparse_9267, vendor_selected_sparse_9267_competitive => (352; 3usize, 9267usize, false, "selected");
    vendor_fixed_4096_sparse_9267, vendor_fixed_4096_sparse_9267_competitive => (353; 3usize, 9267usize, false, "fixed_4096");
    vendor_common_prefix_sparse_9267, vendor_common_prefix_sparse_9267_competitive => (354; 3usize, 9267usize, false, "common_prefix");
    vendor_literal_set_sparse_9267, vendor_literal_set_sparse_9267_competitive => (355; 3usize, 9267usize, false, "literal_set");
    vendor_selected_dense_9267, vendor_selected_dense_9267_competitive => (356; 3usize, 9267usize, true, "selected");
    vendor_fixed_4096_dense_9267, vendor_fixed_4096_dense_9267_competitive => (357; 3usize, 9267usize, true, "fixed_4096");
    vendor_common_prefix_dense_9267, vendor_common_prefix_dense_9267_competitive => (358; 3usize, 9267usize, true, "common_prefix");
    vendor_literal_set_dense_9267, vendor_literal_set_dense_9267_competitive => (359; 3usize, 9267usize, true, "literal_set");
    vendor_selected_sparse_9268, vendor_selected_sparse_9268_competitive => (360; 3usize, 9268usize, false, "selected");
    vendor_fixed_4096_sparse_9268, vendor_fixed_4096_sparse_9268_competitive => (361; 3usize, 9268usize, false, "fixed_4096");
    vendor_common_prefix_sparse_9268, vendor_common_prefix_sparse_9268_competitive => (362; 3usize, 9268usize, false, "common_prefix");
    vendor_literal_set_sparse_9268, vendor_literal_set_sparse_9268_competitive => (363; 3usize, 9268usize, false, "literal_set");
    vendor_selected_dense_9268, vendor_selected_dense_9268_competitive => (364; 3usize, 9268usize, true, "selected");
    vendor_fixed_4096_dense_9268, vendor_fixed_4096_dense_9268_competitive => (365; 3usize, 9268usize, true, "fixed_4096");
    vendor_common_prefix_dense_9268, vendor_common_prefix_dense_9268_competitive => (366; 3usize, 9268usize, true, "common_prefix");
    vendor_literal_set_dense_9268, vendor_literal_set_dense_9268_competitive => (367; 3usize, 9268usize, true, "literal_set");
    vendor_selected_sparse_9269, vendor_selected_sparse_9269_competitive => (368; 3usize, 9269usize, false, "selected");
    vendor_fixed_4096_sparse_9269, vendor_fixed_4096_sparse_9269_competitive => (369; 3usize, 9269usize, false, "fixed_4096");
    vendor_common_prefix_sparse_9269, vendor_common_prefix_sparse_9269_competitive => (370; 3usize, 9269usize, false, "common_prefix");
    vendor_literal_set_sparse_9269, vendor_literal_set_sparse_9269_competitive => (371; 3usize, 9269usize, false, "literal_set");
    vendor_selected_dense_9269, vendor_selected_dense_9269_competitive => (372; 3usize, 9269usize, true, "selected");
    vendor_fixed_4096_dense_9269, vendor_fixed_4096_dense_9269_competitive => (373; 3usize, 9269usize, true, "fixed_4096");
    vendor_common_prefix_dense_9269, vendor_common_prefix_dense_9269_competitive => (374; 3usize, 9269usize, true, "common_prefix");
    vendor_literal_set_dense_9269, vendor_literal_set_dense_9269_competitive => (375; 3usize, 9269usize, true, "literal_set");
    vendor_selected_sparse_18536, vendor_selected_sparse_18536_competitive => (376; 3usize, 18536usize, false, "selected");
    vendor_fixed_4096_sparse_18536, vendor_fixed_4096_sparse_18536_competitive => (377; 3usize, 18536usize, false, "fixed_4096");
    vendor_common_prefix_sparse_18536, vendor_common_prefix_sparse_18536_competitive => (378; 3usize, 18536usize, false, "common_prefix");
    vendor_literal_set_sparse_18536, vendor_literal_set_sparse_18536_competitive => (379; 3usize, 18536usize, false, "literal_set");
    vendor_selected_dense_18536, vendor_selected_dense_18536_competitive => (380; 3usize, 18536usize, true, "selected");
    vendor_fixed_4096_dense_18536, vendor_fixed_4096_dense_18536_competitive => (381; 3usize, 18536usize, true, "fixed_4096");
    vendor_common_prefix_dense_18536, vendor_common_prefix_dense_18536_competitive => (382; 3usize, 18536usize, true, "common_prefix");
    vendor_literal_set_dense_18536, vendor_literal_set_dense_18536_competitive => (383; 3usize, 18536usize, true, "literal_set");
);
