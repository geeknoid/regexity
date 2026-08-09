#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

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

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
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
        "selected" => (family.selected)(std::hint::black_box(&text)),
        "fixed-4096" => {
            if text.len() <= 4_096 {
                (family.common)(std::hint::black_box(&text))
            } else {
                (family.literal)(std::hint::black_box(&text))
            }
        }
        "common-prefix" => (family.common)(std::hint::black_box(&text)),
        "literal-set" => (family.literal)(std::hint::black_box(&text)),
        other => panic!("unknown variant `{other}`"),
    };
    println!("{}\t{size}\t{density}\t{variant}\t{count}", family.name);
}
