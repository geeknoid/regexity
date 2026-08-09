#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]
// Instruction-count harness for the feature-level suite.
//
// The wall-clock criterion benchmark (`customer.rs`) is only trustworthy on an
// idle machine; this repository is often shared, and a loaded host moves even
// the `regex`-crate control arms by >100%. Retired-instruction counts are a
// *count*, not a duration, so they are stable under arbitrary load. That makes
// this — not criterion — the tool a codegen change is judged by.
//
// Each invocation runs exactly one case, so that the number callgrind reports is
// attributable to that case and nothing else (no registry iteration, no process
// startup shared across cases).
//
//     cargo build --release --bench icount
//     valgrind --tool=callgrind --callgrind-out-file=/dev/null \
//         ./target/release/deps/icount-<hash> class/range-ascii
//
// `--list` prints the case names. To refresh the checked-in baseline, use the
// driver, which does the callgrind bookkeeping and the diffing:
//
//     benches/icount_baseline.sh            compare against the baseline
//     benches/icount_baseline.sh --write    regenerate it
//
// All cases share this one binary, which is what a real program linking the
// crate looks like but also means LLVM's inlining and layout decisions are
// shared: changing the code emitted for one pattern moves unrelated cases. Build
// with `--cfg icount_isolate --cfg icount_case="<name>"` to compile the suite
// down to a single case, or let the driver do it:
//
//     benches/icount_baseline.sh --isolate class/range-high
//
// Likewise every number here comes from whichever SIMD backend this host
// detects. Build the whole tree with `--cfg regexity_backend --cfg
// regexity_backend="<name>"` to force another arm, or let the driver do it:
//
//     benches/icount_baseline.sh --backend sse2

include!("features.rs");

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(want) = args.first().map(String::as_str) else {
        eprintln!("usage: icount <case-name> | --list");
        std::process::exit(2);
    };

    // Process startup, corpus materialisation and argument parsing all cost
    // instructions, and on a short-haystack case they can exceed the workload.
    // `--empty` does everything a real run does *except* the workload, so the
    // driver can subtract it and report the construct's own cost.
    if want == "--empty" {
        let case = args.get(1).expect("--empty needs a case name");
        if let Some(f) = FEATURES.iter().find(|f| f.name == case) {
            println!("{} {}", f.name, f.corpus.materialize());
            return;
        }
        let f = SET_FEATURES
            .iter()
            .find(|f| f.name == case)
            .unwrap_or_else(|| panic!("no such case: {case}"));
        println!("{} {}", f.name, f.corpus.text().len());
        return;
    }

    if want == "--dump" {
        for f in FEATURES {
            println!("{}\t{}", f.name, (f.run)(f.corpus));
        }
        for f in SET_FEATURES {
            println!("{}\t{}", f.name, (f.run)(f.corpus.text()));
        }
        return;
    }

    if want == "--list" {
        for f in FEATURES {
            println!("{}", f.name);
        }
        for f in SET_FEATURES {
            println!("{}", f.name);
        }
        return;
    }

    // Whether this binary was built with the isolation cfgs, and how many cases
    // survived them. The driver refuses to report an isolated measurement unless
    // this says `isolated 1`: a mistyped case name, a stale `--cfg`, or a target
    // directory that handed back a cached shared build would otherwise produce a
    // number that looks isolated and is not, which is worse than no tool at all,
    // because the whole point is to be believed over the shared-binary suite.
    if want == "--isolation" {
        let mode = if cfg!(icount_isolate) {
            "isolated"
        } else {
            "shared"
        };
        println!("{mode} {}", FEATURES.len() + SET_FEATURES.len());
        return;
    }

    // Which SIMD backend this binary's scanners dispatch to. Only a build that
    // carries the forcing cfg answers, because only such a build has anything to
    // be wrong about; the driver requires the answer to match the arm it asked
    // for. A `--cfg` that stopped reaching the library -- the ordinary failure of
    // a flag carried through `RUSTFLAGS` -- would otherwise leave three baselines
    // recording the same detected backend under three different names.
    #[cfg(regexity_backend)]
    if want == "--backend" {
        println!("{}", regexity::helpers::selected_backend_name());
        return;
    }

    // A case that silently stops matching would otherwise read as a large,
    // welcome-looking instruction-count drop.
    if let Some(f) = FEATURES.iter().find(|f| f.name == want) {
        // `reps` is 1 for every throughput case. It is larger only for the
        // per-call cases, whose single-call cost is too small to survive the
        // `--empty` subtraction -- see `Feature::reps`.
        //
        // The haystack goes through `black_box` on every iteration and the
        // results are summed, so the loop cannot be hoisted or folded away: the
        // measurement has to remain N calls rather than becoming one.
        let mut got = 0;
        for _ in 0..f.reps {
            got = (f.run)(std::hint::black_box(f.corpus));
            assert_eq!(
                got, f.expected,
                "{} produced {got}, expected {}",
                f.name, f.expected
            );
        }
        println!("{} {got}", f.name);
        return;
    }
    if let Some(f) = SET_FEATURES.iter().find(|f| f.name == want) {
        let got = (f.run)(f.corpus.text());
        assert_eq!(
            got, f.expected,
            "{} produced {got}, expected {}",
            f.name, f.expected
        );
        println!("{} {got}", f.name);
        return;
    }
    panic!("no such case: {want}");
}
