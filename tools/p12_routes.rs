use regexity_macros_impl::{CountKernel, PlanBackend, RegexBuilder, RegexOperation};

include!(env!("P12_ROUTE_TABLE"));

fn main() {
    println!("family\tvariant\toperation\toperation_backend\tprimary_backend\toperation_work\tprimary_work\tdispatch");
    for (family, operation, selected, forced) in native_cases() {
        for (variant, builder) in [("selected", selected), ("forced", forced)] {
            let (_, facts) = builder.build_reporting().expect("original native case compiles");
            let operation_facts = facts.operations.get(operation);
            println!(
                "{family}\t{variant}\t{operation:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}",
                operation_facts.backends.chosen,
                facts.backends.chosen,
                operation_facts.work,
                facts.work,
                operation_facts.dispatch.decision,
            );
        }
    }
}
