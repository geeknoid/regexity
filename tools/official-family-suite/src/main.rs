use regexity_official_family_suite::{job_from_file, native, sha};
use serde_json::json;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("inventory") if args.len() == 1 => {
            let mut inventory = native::inventory();
            inventory["schema"] = json!("regexity-official-family-memberships-v1");
            inventory["measurement_status"] = json!("inventory-only-no-performance-claim");
            inventory["source"] = json!(concat!(
                "crates/regexity/benches/",
                env!("OFFICIAL_FAMILY_TARGET"),
                ".rs"
            ));
            inventory["source_sha256"] = json!(sha(include_bytes!(concat!(
                "../../../crates/regexity/benches/",
                env!("OFFICIAL_FAMILY_TARGET"),
                ".rs"
            ))));
            inventory["adapter_sha256"] = json!(sha(include_bytes!(concat!(
                env!("OFFICIAL_FAMILY_TARGET"),
                ".rs"
            ))));
            inventory["generated_source_sha256"] =
                json!(sha(include_bytes!(concat!(env!("OUT_DIR"), "/native.rs"))));
            #[cfg(family_p12)]
            {
                inventory["observation_source_sha256"] =
                    json!(sha(include_bytes!(concat!(env!("OUT_DIR"), "/observations.rs"))));
            }
            inventory["setup_search_calls"] = json!(0);
            inventory["oracle_policy"] = json!("separate process; never measured-process warmup");
            println!("{inventory}");
        }
        Some("oracle") if args.len() == 2 => {
            let job = job_from_file(&args[1]);
            let input = native::prepare(&job);
            let answer = native::measure(&input);
            let control = native::oracle(&input);
            assert_eq!(answer, control, "original operation/control parity");
            let certificate = json!({
                "job": job, "answer": answer, "control": control,
                "input_sha256": sha(native::text(&input).as_bytes()),
                "measured": false,
                "scope": "separate-process-correctness-only"
            });
            #[cfg(family_p12)]
            let certificate = {
                let mut certificate = certificate;
                certificate["observations"] = native::observations(&input);
                certificate
            };
            if job.regime == "miss" {
                assert_eq!(answer, 0, "original miss-background assertion");
            }
            println!(
                "{}",
                certificate
            );
        }
        _ => panic!("usage: family-control inventory | oracle JOB.json"),
    }
}
