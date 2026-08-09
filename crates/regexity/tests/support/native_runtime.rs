use std::path::{Path, PathBuf};
use std::{fs, io};

pub(super) fn runtime_fingerprint(metadata: &str) -> u64 {
    let metadata: serde_json::Value =
        serde_json::from_str(metadata).expect("Cargo dependency metadata");
    let mut dependencies = metadata["deps"]
        .as_array()
        .expect("Cargo dependency list")
        .iter()
        .filter(|record| record[1].as_str() == Some("regexity"))
        .map(|record| {
            (
                record[0].as_u64().expect("Cargo dependency package ID"),
                record[2].as_bool().expect("Cargo dependency flag"),
                record[3].as_u64().expect("Cargo dependency fingerprint"),
            )
        })
        .collect::<Vec<_>>();
    dependencies.sort_unstable();
    dependencies.dedup();
    assert_eq!(
        dependencies.len(),
        1,
        "expected one distinct runtime dependency: {dependencies:?}"
    );
    dependencies[0].2
}

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
pub(super) fn library(executable: &Path) -> PathBuf {
    let deps = executable.parent().expect("test executable directory");
    let (target, test_hash) = executable
        .file_stem()
        .and_then(|name| name.to_str())
        .and_then(|name| name.rsplit_once('-'))
        .expect("Cargo test executable name and hash");
    let fingerprints = deps
        .parent()
        .expect("Cargo profile directory")
        .join(".fingerprint");
    let test_metadata = fingerprints
        .join(format!("regexity-{test_hash}"))
        .join(format!("test-integration-test-{target}.json"));
    let metadata = fs::read_to_string(&test_metadata)
        .unwrap_or_else(|error| panic!("read {}: {error}", test_metadata.display()));
    let expected = format!("{:016x}", runtime_fingerprint(&metadata).swap_bytes());
    let mut paths = Vec::new();
    for entry in fs::read_dir(&fingerprints).expect("Cargo fingerprints") {
        let entry = entry.expect("Cargo fingerprint entry");
        let name = entry.file_name();
        let Some(hash) = name
            .to_str()
            .and_then(|name| name.strip_prefix("regexity-"))
        else {
            continue;
        };
        let fingerprint = entry.path().join("lib-regexity");
        let actual = match fs::read_to_string(&fingerprint) {
            Ok(actual) => actual,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => panic!("read {}: {error}", fingerprint.display()),
        };
        let path = deps.join(format!("libregexity-{hash}.rlib"));
        if actual.trim() == expected && path.is_file() {
            paths.push(path);
        }
    }
    assert_eq!(
        paths.len(),
        1,
        "expected one Cargo-bound runtime for {} ({expected}): {paths:?}",
        executable.display()
    );
    paths.remove(0)
}
