use std::{fs, path::Path};

pub(super) fn assert_contains(pattern: &str) {
    let directory =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../regexity_benches/benches/expressions");
    let expression = format!("{pattern:?}");
    let found = fs::read_dir(directory)
        .expect("read expression benchmarks")
        .map(|entry| entry.expect("read group entry").path())
        .filter(|path| {
            path.extension().is_some_and(|extension| extension == "rs")
                && path
                    .file_stem()
                    .is_some_and(|name| name.to_string_lossy().starts_with("expressions_"))
        })
        .any(|path| {
            fs::read_to_string(path)
                .expect("read expression benchmark")
                .contains(&expression)
        });
    assert!(
        found,
        "fixture must retain the canonical expression's whitespace and flags"
    );
}
