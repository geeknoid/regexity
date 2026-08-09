//! Optional native RE2 support for benchmark comparisons.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo::rustc-check-cfg=cfg(have_re2)");
    #[cfg(feature = "bench-re2")]
    compile_re2_shim();
}

#[cfg(feature = "bench-re2")]
fn compile_re2_shim() {
    use std::env;

    const SHIM: &str = "benches/corpus/re2_shim/re2_shim.cpp";
    println!("cargo:rerun-if-changed={SHIM}");
    println!("cargo:rerun-if-changed=benches/corpus/re2_shim/re2_shim.h");
    println!("cargo:rerun-if-env-changed=RE2_INCLUDE_DIR");
    println!("cargo:rerun-if-env-changed=RE2_LIB_DIR");

    let mut build = cc::Build::new();
    build.cpp(true).std("c++17").file(SHIM);
    if let Some(dir) = env::var_os("RE2_INCLUDE_DIR") {
        build.include(dir);
    }
    if build.try_compile("regexity_benchmark_re2_shim").is_err() {
        println!(
            "cargo:warning=RE2 benchmark comparison disabled: the native shim did not compile. \
Install the system RE2/Abseil development libraries, or set RE2_INCLUDE_DIR and RE2_LIB_DIR."
        );
        return;
    }
    if let Some(dir) = env::var_os("RE2_LIB_DIR") {
        println!("cargo:rustc-link-search=native={}", dir.to_string_lossy());
    }
    println!("cargo:rustc-link-lib=dylib=re2");
    println!("cargo:rustc-link-lib=dylib=stdc++");
    println!("cargo:rustc-cfg=have_re2");
}
