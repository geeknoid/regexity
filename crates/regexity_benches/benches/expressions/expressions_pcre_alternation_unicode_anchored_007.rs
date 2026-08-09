//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_anchored_007";
regexity::regex!(
    Native0,
    "\\bassert_options[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\bassert_options[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\barray_intersect_uassoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\barray_intersect_uassoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\barray_reduce[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\barray_reduce[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\bpassthru[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\bpassthru[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\bproc_open[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\bproc_open[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\barray_map[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\barray_map[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\bspl_autoload_register[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\bspl_autoload_register[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\barray_intersect_ukey[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\barray_intersect_ukey[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\buksort[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\buksort[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\bpreg_filter[\\n\\t ]{0,500}(\\([^\\)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\bpreg_filter[\\n\\t ]{0,500}(\\([^\\)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\bsession_set_save_handler[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\bsession_set_save_handler[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\barray_uintersect_uassoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\barray_uintersect_uassoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\barray_walk[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\barray_walk[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\bregister_shutdown_function[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\bregister_shutdown_function[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\bpopen[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\bpopen[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\bob_start[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\bob_start[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\bfilter_var[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\bfilter_var[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\barray_diff_ukey[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\barray_diff_ukey[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\barray_filter[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\barray_filter[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "\\bexec[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "\\bexec[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\biterator_apply[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\biterator_apply[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\bset_error_handler[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\bset_error_handler[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\barray_diff_uassoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\barray_diff_uassoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\buasort[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "\\buasort[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\bcall_user_func[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\bcall_user_func[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "\\barray_udiff_assoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "\\barray_udiff_assoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\bcall_user_func_array[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\bcall_user_func_array[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\bset_exception_handler[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\bset_exception_handler[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "\\bpreg_replace_callback[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "\\bpreg_replace_callback[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\bmb_ereg_replace_callback[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\bmb_ereg_replace_callback[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\beval[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\beval[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\bpcntl_exec[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\bpcntl_exec[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7881usize,
        id: "0abd35f9e4e845b4",
        pattern: "\\bassert_options[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_0),
        rust: Some(rust_count_0),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 7867usize,
        id: "1056e0091849a9eb",
        pattern: "\\barray_intersect_uassoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_1),
        rust: Some(rust_count_1),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 7870usize,
        id: "1549a54107e53ff9",
        pattern: "\\barray_reduce[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_2),
        rust: Some(rust_count_2),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 7946usize,
        id: "18be3b2c76909bf9",
        pattern: "\\bpassthru[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_3),
        rust: Some(rust_count_3),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 7960usize,
        id: "1e7f367d6c912a60",
        pattern: "\\bproc_open[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_4),
        rust: Some(rust_count_4),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 7869usize,
        id: "24de06bccced6fe3",
        pattern: "\\barray_map[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_5),
        rust: Some(rust_count_5),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 7981usize,
        id: "257a4df412540d16",
        pattern: "\\bspl_autoload_register[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_6),
        rust: Some(rust_count_6),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 7868usize,
        id: "32d90c8769485fa3",
        pattern: "\\barray_intersect_ukey[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_7),
        rust: Some(rust_count_7),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 8001usize,
        id: "3546878cbca5db75",
        pattern: "\\buksort[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_8),
        rust: Some(rust_count_8),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 7953usize,
        id: "37f76a7fca8821f4",
        pattern: "\\bpreg_filter[\\n\\t ]{0,500}(\\([^\\)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_9),
        rust: Some(rust_count_9),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 7973usize,
        id: "3ccff2da658ea4d7",
        pattern: "\\bsession_set_save_handler[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_10),
        rust: Some(rust_count_10),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 7876usize,
        id: "4703ad9a12648a4c",
        pattern: "\\barray_uintersect_uassoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_11),
        rust: Some(rust_count_11),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 7877usize,
        id: "47eb7fb3d331ca84",
        pattern: "\\barray_walk[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_12),
        rust: Some(rust_count_12),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 7965usize,
        id: "4892ae608f7362aa",
        pattern: "\\bregister_shutdown_function[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_13),
        rust: Some(rust_count_13),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 7950usize,
        id: "517a0dd891a82c07",
        pattern: "\\bpopen[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_14),
        rust: Some(rust_count_14),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 7944usize,
        id: "5c44555ebf25b75f",
        pattern: "\\bob_start[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_15),
        rust: Some(rust_count_15),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 7912usize,
        id: "637796cb842c6a85",
        pattern: "\\bfilter_var[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_16),
        rust: Some(rust_count_16),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 7865usize,
        id: "755526fb9b381597",
        pattern: "\\barray_diff_ukey[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_17),
        rust: Some(rust_count_17),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 7866usize,
        id: "790cf05142250669",
        pattern: "\\barray_filter[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_18),
        rust: Some(rust_count_18),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 7902usize,
        id: "7efd30042924e362",
        pattern: "\\bexec[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_19),
        rust: Some(rust_count_19),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 7924usize,
        id: "8187665b15c30a56",
        pattern: "\\biterator_apply[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_20),
        rust: Some(rust_count_20),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 7974usize,
        id: "8de09f93eac2e941",
        pattern: "\\bset_error_handler[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_21),
        rust: Some(rust_count_21),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 7864usize,
        id: "99ae8081d8287e1f",
        pattern: "\\barray_diff_uassoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_22),
        rust: Some(rust_count_22),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 8000usize,
        id: "9abd64e76dc93ac7",
        pattern: "\\buasort[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_23),
        rust: Some(rust_count_23),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 7883usize,
        id: "9bbafb048b1f082a",
        pattern: "\\bcall_user_func[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_24),
        rust: Some(rust_count_24),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 7872usize,
        id: "afcafabd421acb5d",
        pattern: "\\barray_udiff_assoc[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_25),
        rust: Some(rust_count_25),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 7884usize,
        id: "b09e0731abf01e1c",
        pattern: "\\bcall_user_func_array[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_26),
        rust: Some(rust_count_26),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 7975usize,
        id: "b87751bb0a9c9b7c",
        pattern: "\\bset_exception_handler[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_27),
        rust: Some(rust_count_27),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 7957usize,
        id: "baab0cf7ceb4afc8",
        pattern: "\\bpreg_replace_callback[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_28),
        rust: Some(rust_count_28),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 7934usize,
        id: "bd1e8534948146b7",
        pattern: "\\bmb_ereg_replace_callback[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_29),
        rust: Some(rust_count_29),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 7895usize,
        id: "c150f0fb942a3943",
        pattern: "\\beval[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_30),
        rust: Some(rust_count_30),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 7948usize,
        id: "c1971f8634cf6d68",
        pattern: "\\bpcntl_exec[\\n\\t ]{0,500}(\\([^)]|\\/\\*)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
        native: Some(native_count_31),
        rust: Some(rust_count_31),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_0abd35f9e4e845b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0ABD35F9E4E845B4,
        GROUP_NAME,
        "count_pcre_bassert_options_n_t_0abd35f9e4e845b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0abd35f9e4e845b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0abd35f9e4e845b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0abd35f9e4e845b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0abd35f9e4e845b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0abd35f9e4e845b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0abd35f9e4e845b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0abd35f9e4e845b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0abd35f9e4e845b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_0abd35f9e4e845b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0abd35f9e4e845b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_0abd35f9e4e845b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0abd35f9e4e845b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0abd35f9e4e845b4)]
    fn native_0abd35f9e4e845b4(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0abd35f9e4e845b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0abd35f9e4e845b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0ABD35F9E4E845B4,
        GROUP_NAME,
        "count_rust_bassert_options_n_t_0abd35f9e4e845b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0abd35f9e4e845b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0abd35f9e4e845b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0abd35f9e4e845b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0abd35f9e4e845b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0abd35f9e4e845b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0abd35f9e4e845b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0abd35f9e4e845b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0abd35f9e4e845b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0abd35f9e4e845b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0abd35f9e4e845b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0abd35f9e4e845b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0abd35f9e4e845b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0abd35f9e4e845b4)]
    fn rust_0abd35f9e4e845b4(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0abd35f9e4e845b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0abd35f9e4e845b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0ABD35F9E4E845B4,
        GROUP_NAME,
        "count_rust_bassert_options_n_t_0abd35f9e4e845b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0abd35f9e4e845b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0abd35f9e4e845b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0abd35f9e4e845b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0abd35f9e4e845b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0abd35f9e4e845b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0abd35f9e4e845b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0abd35f9e4e845b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0abd35f9e4e845b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0abd35f9e4e845b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0abd35f9e4e845b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0abd35f9e4e845b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0abd35f9e4e845b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0abd35f9e4e845b4)]
    fn reference_0abd35f9e4e845b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0abd35f9e4e845b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1056e0091849a9eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1056E0091849A9EB,
        GROUP_NAME,
        "count_pcre_barray_intersect_uassoc_n_1056e0091849a9eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1056e0091849a9eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1056e0091849a9eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1056e0091849a9eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1056e0091849a9eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1056e0091849a9eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1056e0091849a9eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1056e0091849a9eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1056e0091849a9eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_1056e0091849a9eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1056e0091849a9eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_1056e0091849a9eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1056e0091849a9eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1056e0091849a9eb)]
    fn native_1056e0091849a9eb(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1056e0091849a9eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1056e0091849a9eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1056E0091849A9EB,
        GROUP_NAME,
        "count_rust_barray_intersect_uassoc_n_1056e0091849a9eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1056e0091849a9eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1056e0091849a9eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1056e0091849a9eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1056e0091849a9eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1056e0091849a9eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1056e0091849a9eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1056e0091849a9eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1056e0091849a9eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1056e0091849a9eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1056e0091849a9eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1056e0091849a9eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1056e0091849a9eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1056e0091849a9eb)]
    fn rust_1056e0091849a9eb(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1056e0091849a9eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1056e0091849a9eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1056E0091849A9EB,
        GROUP_NAME,
        "count_rust_barray_intersect_uassoc_n_1056e0091849a9eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1056e0091849a9eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1056e0091849a9eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1056e0091849a9eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1056e0091849a9eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1056e0091849a9eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1056e0091849a9eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1056e0091849a9eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1056e0091849a9eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1056e0091849a9eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1056e0091849a9eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1056e0091849a9eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1056e0091849a9eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1056e0091849a9eb)]
    fn reference_1056e0091849a9eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1056e0091849a9eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1549a54107e53ff9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1549A54107E53FF9,
        GROUP_NAME,
        "count_pcre_barray_reduce_n_t_1549a54107e53ff9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1549a54107e53ff9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1549a54107e53ff9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1549a54107e53ff9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1549a54107e53ff9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1549a54107e53ff9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1549a54107e53ff9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1549a54107e53ff9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1549a54107e53ff9)]
    #[bench::space_run(args = (8usize), setup = setup_native_1549a54107e53ff9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1549a54107e53ff9)]
    #[bench::alternating(args = (10usize), setup = setup_native_1549a54107e53ff9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1549a54107e53ff9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1549a54107e53ff9)]
    fn native_1549a54107e53ff9(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1549a54107e53ff9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1549a54107e53ff9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1549A54107E53FF9,
        GROUP_NAME,
        "count_rust_barray_reduce_n_t_1549a54107e53ff9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1549a54107e53ff9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1549a54107e53ff9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1549a54107e53ff9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1549a54107e53ff9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1549a54107e53ff9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1549a54107e53ff9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1549a54107e53ff9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1549a54107e53ff9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1549a54107e53ff9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1549a54107e53ff9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1549a54107e53ff9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1549a54107e53ff9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1549a54107e53ff9)]
    fn rust_1549a54107e53ff9(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1549a54107e53ff9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1549a54107e53ff9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1549A54107E53FF9,
        GROUP_NAME,
        "count_rust_barray_reduce_n_t_1549a54107e53ff9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1549a54107e53ff9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1549a54107e53ff9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1549a54107e53ff9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1549a54107e53ff9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1549a54107e53ff9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1549a54107e53ff9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1549a54107e53ff9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1549a54107e53ff9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1549a54107e53ff9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1549a54107e53ff9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1549a54107e53ff9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1549a54107e53ff9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1549a54107e53ff9)]
    fn reference_1549a54107e53ff9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1549a54107e53ff9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18be3b2c76909bf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18BE3B2C76909BF9,
        GROUP_NAME,
        "count_pcre_bpassthru_n_t_0_18be3b2c76909bf9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18be3b2c76909bf9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18be3b2c76909bf9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18be3b2c76909bf9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18be3b2c76909bf9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18be3b2c76909bf9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18be3b2c76909bf9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18be3b2c76909bf9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18be3b2c76909bf9)]
    #[bench::space_run(args = (8usize), setup = setup_native_18be3b2c76909bf9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18be3b2c76909bf9)]
    #[bench::alternating(args = (10usize), setup = setup_native_18be3b2c76909bf9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18be3b2c76909bf9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18be3b2c76909bf9)]
    fn native_18be3b2c76909bf9(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18be3b2c76909bf9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18be3b2c76909bf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18BE3B2C76909BF9,
        GROUP_NAME,
        "count_rust_bpassthru_n_t_0_18be3b2c76909bf9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18be3b2c76909bf9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18be3b2c76909bf9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18be3b2c76909bf9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18be3b2c76909bf9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18be3b2c76909bf9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18be3b2c76909bf9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18be3b2c76909bf9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18be3b2c76909bf9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18be3b2c76909bf9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18be3b2c76909bf9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18be3b2c76909bf9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18be3b2c76909bf9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18be3b2c76909bf9)]
    fn rust_18be3b2c76909bf9(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18be3b2c76909bf9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18be3b2c76909bf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18BE3B2C76909BF9,
        GROUP_NAME,
        "count_rust_bpassthru_n_t_0_18be3b2c76909bf9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18be3b2c76909bf9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18be3b2c76909bf9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18be3b2c76909bf9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18be3b2c76909bf9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18be3b2c76909bf9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18be3b2c76909bf9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18be3b2c76909bf9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18be3b2c76909bf9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18be3b2c76909bf9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18be3b2c76909bf9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18be3b2c76909bf9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18be3b2c76909bf9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18be3b2c76909bf9)]
    fn reference_18be3b2c76909bf9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18be3b2c76909bf9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e7f367d6c912a60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E7F367D6C912A60,
        GROUP_NAME,
        "count_pcre_bproc_open_n_t_1e7f367d6c912a60"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e7f367d6c912a60)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e7f367d6c912a60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e7f367d6c912a60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e7f367d6c912a60)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e7f367d6c912a60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e7f367d6c912a60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e7f367d6c912a60)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e7f367d6c912a60)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e7f367d6c912a60)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e7f367d6c912a60)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e7f367d6c912a60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e7f367d6c912a60)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e7f367d6c912a60)]
    fn native_1e7f367d6c912a60(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e7f367d6c912a60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e7f367d6c912a60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E7F367D6C912A60,
        GROUP_NAME,
        "count_rust_bproc_open_n_t_1e7f367d6c912a60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e7f367d6c912a60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e7f367d6c912a60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e7f367d6c912a60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e7f367d6c912a60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e7f367d6c912a60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e7f367d6c912a60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e7f367d6c912a60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e7f367d6c912a60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e7f367d6c912a60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e7f367d6c912a60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e7f367d6c912a60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e7f367d6c912a60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e7f367d6c912a60)]
    fn rust_1e7f367d6c912a60(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e7f367d6c912a60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e7f367d6c912a60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E7F367D6C912A60,
        GROUP_NAME,
        "count_rust_bproc_open_n_t_1e7f367d6c912a60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e7f367d6c912a60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e7f367d6c912a60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e7f367d6c912a60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e7f367d6c912a60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e7f367d6c912a60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e7f367d6c912a60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e7f367d6c912a60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e7f367d6c912a60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e7f367d6c912a60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e7f367d6c912a60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e7f367d6c912a60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e7f367d6c912a60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e7f367d6c912a60)]
    fn reference_1e7f367d6c912a60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e7f367d6c912a60"
        );
        std::hint::black_box(result)
    }
    fn setup_native_24de06bccced6fe3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_24DE06BCCCED6FE3,
        GROUP_NAME,
        "count_pcre_barray_map_n_t_24de06bccced6fe3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_24de06bccced6fe3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_24de06bccced6fe3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_24de06bccced6fe3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_24de06bccced6fe3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_24de06bccced6fe3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_24de06bccced6fe3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_24de06bccced6fe3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_24de06bccced6fe3)]
    #[bench::space_run(args = (8usize), setup = setup_native_24de06bccced6fe3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_24de06bccced6fe3)]
    #[bench::alternating(args = (10usize), setup = setup_native_24de06bccced6fe3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_24de06bccced6fe3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_24de06bccced6fe3)]
    fn native_24de06bccced6fe3(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_24de06bccced6fe3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24de06bccced6fe3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24DE06BCCCED6FE3,
        GROUP_NAME,
        "count_rust_barray_map_n_t_24de06bccced6fe3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24de06bccced6fe3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24de06bccced6fe3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24de06bccced6fe3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24de06bccced6fe3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24de06bccced6fe3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24de06bccced6fe3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24de06bccced6fe3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24de06bccced6fe3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24de06bccced6fe3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24de06bccced6fe3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24de06bccced6fe3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24de06bccced6fe3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24de06bccced6fe3)]
    fn rust_24de06bccced6fe3(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24de06bccced6fe3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24de06bccced6fe3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24DE06BCCCED6FE3,
        GROUP_NAME,
        "count_rust_barray_map_n_t_24de06bccced6fe3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24de06bccced6fe3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24de06bccced6fe3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24de06bccced6fe3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24de06bccced6fe3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24de06bccced6fe3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24de06bccced6fe3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24de06bccced6fe3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24de06bccced6fe3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24de06bccced6fe3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24de06bccced6fe3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24de06bccced6fe3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24de06bccced6fe3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24de06bccced6fe3)]
    fn reference_24de06bccced6fe3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24de06bccced6fe3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_257a4df412540d16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_257A4DF412540D16,
        GROUP_NAME,
        "count_pcre_bspl_autoload_register_n_257a4df412540d16"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_257a4df412540d16)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_257a4df412540d16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_257a4df412540d16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_257a4df412540d16)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_257a4df412540d16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_257a4df412540d16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_257a4df412540d16)]
    #[bench::zero_run(args = (7usize), setup = setup_native_257a4df412540d16)]
    #[bench::space_run(args = (8usize), setup = setup_native_257a4df412540d16)]
    #[bench::newline_run(args = (9usize), setup = setup_native_257a4df412540d16)]
    #[bench::alternating(args = (10usize), setup = setup_native_257a4df412540d16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_257a4df412540d16)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_257a4df412540d16)]
    fn native_257a4df412540d16(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_257a4df412540d16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_257a4df412540d16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_257A4DF412540D16,
        GROUP_NAME,
        "count_rust_bspl_autoload_register_n_257a4df412540d16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_257a4df412540d16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_257a4df412540d16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_257a4df412540d16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_257a4df412540d16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_257a4df412540d16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_257a4df412540d16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_257a4df412540d16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_257a4df412540d16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_257a4df412540d16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_257a4df412540d16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_257a4df412540d16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_257a4df412540d16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_257a4df412540d16)]
    fn rust_257a4df412540d16(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_257a4df412540d16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_257a4df412540d16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_257A4DF412540D16,
        GROUP_NAME,
        "count_rust_bspl_autoload_register_n_257a4df412540d16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_257a4df412540d16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_257a4df412540d16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_257a4df412540d16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_257a4df412540d16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_257a4df412540d16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_257a4df412540d16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_257a4df412540d16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_257a4df412540d16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_257a4df412540d16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_257a4df412540d16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_257a4df412540d16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_257a4df412540d16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_257a4df412540d16)]
    fn reference_257a4df412540d16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_257a4df412540d16"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32d90c8769485fa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32D90C8769485FA3,
        GROUP_NAME,
        "count_pcre_barray_intersect_ukey_n_32d90c8769485fa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32d90c8769485fa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32d90c8769485fa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32d90c8769485fa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32d90c8769485fa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32d90c8769485fa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32d90c8769485fa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32d90c8769485fa3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32d90c8769485fa3)]
    #[bench::space_run(args = (8usize), setup = setup_native_32d90c8769485fa3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32d90c8769485fa3)]
    #[bench::alternating(args = (10usize), setup = setup_native_32d90c8769485fa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32d90c8769485fa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32d90c8769485fa3)]
    fn native_32d90c8769485fa3(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32d90c8769485fa3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32d90c8769485fa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32D90C8769485FA3,
        GROUP_NAME,
        "count_rust_barray_intersect_ukey_n_32d90c8769485fa3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32d90c8769485fa3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32d90c8769485fa3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32d90c8769485fa3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32d90c8769485fa3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32d90c8769485fa3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32d90c8769485fa3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32d90c8769485fa3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32d90c8769485fa3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32d90c8769485fa3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32d90c8769485fa3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32d90c8769485fa3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32d90c8769485fa3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32d90c8769485fa3)]
    fn rust_32d90c8769485fa3(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32d90c8769485fa3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32d90c8769485fa3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32D90C8769485FA3,
        GROUP_NAME,
        "count_rust_barray_intersect_ukey_n_32d90c8769485fa3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32d90c8769485fa3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32d90c8769485fa3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32d90c8769485fa3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32d90c8769485fa3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32d90c8769485fa3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32d90c8769485fa3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32d90c8769485fa3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32d90c8769485fa3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32d90c8769485fa3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32d90c8769485fa3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32d90c8769485fa3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32d90c8769485fa3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32d90c8769485fa3)]
    fn reference_32d90c8769485fa3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32d90c8769485fa3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3546878cbca5db75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3546878CBCA5DB75,
        GROUP_NAME,
        "count_pcre_buksort_n_t_0_3546878cbca5db75"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3546878cbca5db75)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3546878cbca5db75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3546878cbca5db75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3546878cbca5db75)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3546878cbca5db75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3546878cbca5db75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3546878cbca5db75)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3546878cbca5db75)]
    #[bench::space_run(args = (8usize), setup = setup_native_3546878cbca5db75)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3546878cbca5db75)]
    #[bench::alternating(args = (10usize), setup = setup_native_3546878cbca5db75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3546878cbca5db75)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3546878cbca5db75)]
    fn native_3546878cbca5db75(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3546878cbca5db75"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3546878cbca5db75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3546878CBCA5DB75,
        GROUP_NAME,
        "count_rust_buksort_n_t_0_3546878cbca5db75"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3546878cbca5db75)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3546878cbca5db75)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3546878cbca5db75)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3546878cbca5db75)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3546878cbca5db75)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3546878cbca5db75)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3546878cbca5db75)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3546878cbca5db75)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3546878cbca5db75)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3546878cbca5db75)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3546878cbca5db75)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3546878cbca5db75)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3546878cbca5db75)]
    fn rust_3546878cbca5db75(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3546878cbca5db75"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3546878cbca5db75(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3546878CBCA5DB75,
        GROUP_NAME,
        "count_rust_buksort_n_t_0_3546878cbca5db75"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3546878cbca5db75)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3546878cbca5db75)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3546878cbca5db75)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3546878cbca5db75)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3546878cbca5db75)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3546878cbca5db75)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3546878cbca5db75)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3546878cbca5db75)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3546878cbca5db75)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3546878cbca5db75)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3546878cbca5db75)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3546878cbca5db75)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3546878cbca5db75)]
    fn reference_3546878cbca5db75(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3546878cbca5db75"
        );
        std::hint::black_box(result)
    }
    fn setup_native_37f76a7fca8821f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_37F76A7FCA8821F4,
        GROUP_NAME,
        "count_pcre_bpreg_filter_n_t_37f76a7fca8821f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_37f76a7fca8821f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_37f76a7fca8821f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_37f76a7fca8821f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_37f76a7fca8821f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_37f76a7fca8821f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_37f76a7fca8821f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_37f76a7fca8821f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_37f76a7fca8821f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_37f76a7fca8821f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_37f76a7fca8821f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_37f76a7fca8821f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_37f76a7fca8821f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_37f76a7fca8821f4)]
    fn native_37f76a7fca8821f4(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_37f76a7fca8821f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37f76a7fca8821f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37F76A7FCA8821F4,
        GROUP_NAME,
        "count_rust_bpreg_filter_n_t_37f76a7fca8821f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37f76a7fca8821f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37f76a7fca8821f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37f76a7fca8821f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37f76a7fca8821f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37f76a7fca8821f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37f76a7fca8821f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37f76a7fca8821f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37f76a7fca8821f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37f76a7fca8821f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37f76a7fca8821f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37f76a7fca8821f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37f76a7fca8821f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37f76a7fca8821f4)]
    fn rust_37f76a7fca8821f4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37f76a7fca8821f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37f76a7fca8821f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37F76A7FCA8821F4,
        GROUP_NAME,
        "count_rust_bpreg_filter_n_t_37f76a7fca8821f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37f76a7fca8821f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37f76a7fca8821f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37f76a7fca8821f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37f76a7fca8821f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37f76a7fca8821f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37f76a7fca8821f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37f76a7fca8821f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37f76a7fca8821f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37f76a7fca8821f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37f76a7fca8821f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37f76a7fca8821f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37f76a7fca8821f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37f76a7fca8821f4)]
    fn reference_37f76a7fca8821f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37f76a7fca8821f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ccff2da658ea4d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3CCFF2DA658EA4D7,
        GROUP_NAME,
        "count_pcre_bsession_set_save_handler_3ccff2da658ea4d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ccff2da658ea4d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ccff2da658ea4d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ccff2da658ea4d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ccff2da658ea4d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ccff2da658ea4d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ccff2da658ea4d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ccff2da658ea4d7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ccff2da658ea4d7)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ccff2da658ea4d7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ccff2da658ea4d7)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ccff2da658ea4d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ccff2da658ea4d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ccff2da658ea4d7)]
    fn native_3ccff2da658ea4d7(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ccff2da658ea4d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3ccff2da658ea4d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3CCFF2DA658EA4D7,
        GROUP_NAME,
        "count_rust_bsession_set_save_handler_3ccff2da658ea4d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3ccff2da658ea4d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3ccff2da658ea4d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3ccff2da658ea4d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3ccff2da658ea4d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3ccff2da658ea4d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3ccff2da658ea4d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3ccff2da658ea4d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3ccff2da658ea4d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3ccff2da658ea4d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3ccff2da658ea4d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3ccff2da658ea4d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3ccff2da658ea4d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3ccff2da658ea4d7)]
    fn rust_3ccff2da658ea4d7(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3ccff2da658ea4d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ccff2da658ea4d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3CCFF2DA658EA4D7,
        GROUP_NAME,
        "count_rust_bsession_set_save_handler_3ccff2da658ea4d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ccff2da658ea4d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ccff2da658ea4d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ccff2da658ea4d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ccff2da658ea4d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ccff2da658ea4d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ccff2da658ea4d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ccff2da658ea4d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ccff2da658ea4d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ccff2da658ea4d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ccff2da658ea4d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ccff2da658ea4d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ccff2da658ea4d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ccff2da658ea4d7)]
    fn reference_3ccff2da658ea4d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ccff2da658ea4d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4703ad9a12648a4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4703AD9A12648A4C,
        GROUP_NAME,
        "count_pcre_barray_uintersect_uassoc_n_4703ad9a12648a4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4703ad9a12648a4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4703ad9a12648a4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4703ad9a12648a4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4703ad9a12648a4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4703ad9a12648a4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4703ad9a12648a4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4703ad9a12648a4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4703ad9a12648a4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4703ad9a12648a4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4703ad9a12648a4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4703ad9a12648a4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4703ad9a12648a4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4703ad9a12648a4c)]
    fn native_4703ad9a12648a4c(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4703ad9a12648a4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4703ad9a12648a4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4703AD9A12648A4C,
        GROUP_NAME,
        "count_rust_barray_uintersect_uassoc_n_4703ad9a12648a4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4703ad9a12648a4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4703ad9a12648a4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4703ad9a12648a4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4703ad9a12648a4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4703ad9a12648a4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4703ad9a12648a4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4703ad9a12648a4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4703ad9a12648a4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4703ad9a12648a4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4703ad9a12648a4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4703ad9a12648a4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4703ad9a12648a4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4703ad9a12648a4c)]
    fn rust_4703ad9a12648a4c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4703ad9a12648a4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4703ad9a12648a4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4703AD9A12648A4C,
        GROUP_NAME,
        "count_rust_barray_uintersect_uassoc_n_4703ad9a12648a4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4703ad9a12648a4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4703ad9a12648a4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4703ad9a12648a4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4703ad9a12648a4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4703ad9a12648a4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4703ad9a12648a4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4703ad9a12648a4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4703ad9a12648a4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4703ad9a12648a4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4703ad9a12648a4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4703ad9a12648a4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4703ad9a12648a4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4703ad9a12648a4c)]
    fn reference_4703ad9a12648a4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4703ad9a12648a4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47eb7fb3d331ca84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47EB7FB3D331CA84,
        GROUP_NAME,
        "count_pcre_barray_walk_n_t_47eb7fb3d331ca84"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47eb7fb3d331ca84)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47eb7fb3d331ca84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47eb7fb3d331ca84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47eb7fb3d331ca84)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47eb7fb3d331ca84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47eb7fb3d331ca84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47eb7fb3d331ca84)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47eb7fb3d331ca84)]
    #[bench::space_run(args = (8usize), setup = setup_native_47eb7fb3d331ca84)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47eb7fb3d331ca84)]
    #[bench::alternating(args = (10usize), setup = setup_native_47eb7fb3d331ca84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47eb7fb3d331ca84)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47eb7fb3d331ca84)]
    fn native_47eb7fb3d331ca84(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47eb7fb3d331ca84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47eb7fb3d331ca84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47EB7FB3D331CA84,
        GROUP_NAME,
        "count_rust_barray_walk_n_t_47eb7fb3d331ca84"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47eb7fb3d331ca84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47eb7fb3d331ca84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47eb7fb3d331ca84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47eb7fb3d331ca84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47eb7fb3d331ca84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47eb7fb3d331ca84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47eb7fb3d331ca84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47eb7fb3d331ca84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47eb7fb3d331ca84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47eb7fb3d331ca84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47eb7fb3d331ca84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47eb7fb3d331ca84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47eb7fb3d331ca84)]
    fn rust_47eb7fb3d331ca84(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47eb7fb3d331ca84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47eb7fb3d331ca84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47EB7FB3D331CA84,
        GROUP_NAME,
        "count_rust_barray_walk_n_t_47eb7fb3d331ca84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47eb7fb3d331ca84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47eb7fb3d331ca84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47eb7fb3d331ca84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47eb7fb3d331ca84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47eb7fb3d331ca84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47eb7fb3d331ca84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47eb7fb3d331ca84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47eb7fb3d331ca84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47eb7fb3d331ca84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47eb7fb3d331ca84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47eb7fb3d331ca84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47eb7fb3d331ca84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47eb7fb3d331ca84)]
    fn reference_47eb7fb3d331ca84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47eb7fb3d331ca84"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4892ae608f7362aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4892AE608F7362AA,
        GROUP_NAME,
        "count_pcre_bregister_shutdown_function_4892ae608f7362aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4892ae608f7362aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4892ae608f7362aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4892ae608f7362aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4892ae608f7362aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4892ae608f7362aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4892ae608f7362aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4892ae608f7362aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4892ae608f7362aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_4892ae608f7362aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4892ae608f7362aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_4892ae608f7362aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4892ae608f7362aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4892ae608f7362aa)]
    fn native_4892ae608f7362aa(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4892ae608f7362aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4892ae608f7362aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4892AE608F7362AA,
        GROUP_NAME,
        "count_rust_bregister_shutdown_function_4892ae608f7362aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4892ae608f7362aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4892ae608f7362aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4892ae608f7362aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4892ae608f7362aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4892ae608f7362aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4892ae608f7362aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4892ae608f7362aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4892ae608f7362aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4892ae608f7362aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4892ae608f7362aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4892ae608f7362aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4892ae608f7362aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4892ae608f7362aa)]
    fn rust_4892ae608f7362aa(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4892ae608f7362aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4892ae608f7362aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4892AE608F7362AA,
        GROUP_NAME,
        "count_rust_bregister_shutdown_function_4892ae608f7362aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4892ae608f7362aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4892ae608f7362aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4892ae608f7362aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4892ae608f7362aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4892ae608f7362aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4892ae608f7362aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4892ae608f7362aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4892ae608f7362aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4892ae608f7362aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4892ae608f7362aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4892ae608f7362aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4892ae608f7362aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4892ae608f7362aa)]
    fn reference_4892ae608f7362aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4892ae608f7362aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_517a0dd891a82c07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_517A0DD891A82C07,
        GROUP_NAME,
        "count_pcre_bpopen_n_t_0_517a0dd891a82c07"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_517a0dd891a82c07)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_517a0dd891a82c07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_517a0dd891a82c07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_517a0dd891a82c07)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_517a0dd891a82c07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_517a0dd891a82c07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_517a0dd891a82c07)]
    #[bench::zero_run(args = (7usize), setup = setup_native_517a0dd891a82c07)]
    #[bench::space_run(args = (8usize), setup = setup_native_517a0dd891a82c07)]
    #[bench::newline_run(args = (9usize), setup = setup_native_517a0dd891a82c07)]
    #[bench::alternating(args = (10usize), setup = setup_native_517a0dd891a82c07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_517a0dd891a82c07)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_517a0dd891a82c07)]
    fn native_517a0dd891a82c07(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_517a0dd891a82c07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_517a0dd891a82c07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_517A0DD891A82C07,
        GROUP_NAME,
        "count_rust_bpopen_n_t_0_517a0dd891a82c07"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_517a0dd891a82c07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_517a0dd891a82c07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_517a0dd891a82c07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_517a0dd891a82c07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_517a0dd891a82c07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_517a0dd891a82c07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_517a0dd891a82c07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_517a0dd891a82c07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_517a0dd891a82c07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_517a0dd891a82c07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_517a0dd891a82c07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_517a0dd891a82c07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_517a0dd891a82c07)]
    fn rust_517a0dd891a82c07(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_517a0dd891a82c07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_517a0dd891a82c07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_517A0DD891A82C07,
        GROUP_NAME,
        "count_rust_bpopen_n_t_0_517a0dd891a82c07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_517a0dd891a82c07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_517a0dd891a82c07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_517a0dd891a82c07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_517a0dd891a82c07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_517a0dd891a82c07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_517a0dd891a82c07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_517a0dd891a82c07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_517a0dd891a82c07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_517a0dd891a82c07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_517a0dd891a82c07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_517a0dd891a82c07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_517a0dd891a82c07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_517a0dd891a82c07)]
    fn reference_517a0dd891a82c07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_517a0dd891a82c07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5c44555ebf25b75f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5C44555EBF25B75F,
        GROUP_NAME,
        "count_pcre_bob_start_n_t_5c44555ebf25b75f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5c44555ebf25b75f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5c44555ebf25b75f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5c44555ebf25b75f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5c44555ebf25b75f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5c44555ebf25b75f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5c44555ebf25b75f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5c44555ebf25b75f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5c44555ebf25b75f)]
    #[bench::space_run(args = (8usize), setup = setup_native_5c44555ebf25b75f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5c44555ebf25b75f)]
    #[bench::alternating(args = (10usize), setup = setup_native_5c44555ebf25b75f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5c44555ebf25b75f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5c44555ebf25b75f)]
    fn native_5c44555ebf25b75f(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5c44555ebf25b75f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c44555ebf25b75f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C44555EBF25B75F,
        GROUP_NAME,
        "count_rust_bob_start_n_t_5c44555ebf25b75f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c44555ebf25b75f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c44555ebf25b75f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c44555ebf25b75f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c44555ebf25b75f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c44555ebf25b75f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c44555ebf25b75f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c44555ebf25b75f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c44555ebf25b75f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c44555ebf25b75f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c44555ebf25b75f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c44555ebf25b75f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c44555ebf25b75f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c44555ebf25b75f)]
    fn rust_5c44555ebf25b75f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c44555ebf25b75f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c44555ebf25b75f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C44555EBF25B75F,
        GROUP_NAME,
        "count_rust_bob_start_n_t_5c44555ebf25b75f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c44555ebf25b75f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c44555ebf25b75f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c44555ebf25b75f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c44555ebf25b75f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c44555ebf25b75f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c44555ebf25b75f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c44555ebf25b75f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c44555ebf25b75f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c44555ebf25b75f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c44555ebf25b75f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c44555ebf25b75f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c44555ebf25b75f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c44555ebf25b75f)]
    fn reference_5c44555ebf25b75f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c44555ebf25b75f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_637796cb842c6a85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_637796CB842C6A85,
        GROUP_NAME,
        "count_pcre_bfilter_var_n_t_637796cb842c6a85"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_637796cb842c6a85)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_637796cb842c6a85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_637796cb842c6a85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_637796cb842c6a85)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_637796cb842c6a85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_637796cb842c6a85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_637796cb842c6a85)]
    #[bench::zero_run(args = (7usize), setup = setup_native_637796cb842c6a85)]
    #[bench::space_run(args = (8usize), setup = setup_native_637796cb842c6a85)]
    #[bench::newline_run(args = (9usize), setup = setup_native_637796cb842c6a85)]
    #[bench::alternating(args = (10usize), setup = setup_native_637796cb842c6a85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_637796cb842c6a85)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_637796cb842c6a85)]
    fn native_637796cb842c6a85(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_637796cb842c6a85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_637796cb842c6a85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_637796CB842C6A85,
        GROUP_NAME,
        "count_rust_bfilter_var_n_t_637796cb842c6a85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_637796cb842c6a85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_637796cb842c6a85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_637796cb842c6a85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_637796cb842c6a85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_637796cb842c6a85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_637796cb842c6a85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_637796cb842c6a85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_637796cb842c6a85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_637796cb842c6a85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_637796cb842c6a85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_637796cb842c6a85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_637796cb842c6a85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_637796cb842c6a85)]
    fn rust_637796cb842c6a85(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_637796cb842c6a85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_637796cb842c6a85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_637796CB842C6A85,
        GROUP_NAME,
        "count_rust_bfilter_var_n_t_637796cb842c6a85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_637796cb842c6a85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_637796cb842c6a85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_637796cb842c6a85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_637796cb842c6a85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_637796cb842c6a85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_637796cb842c6a85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_637796cb842c6a85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_637796cb842c6a85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_637796cb842c6a85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_637796cb842c6a85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_637796cb842c6a85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_637796cb842c6a85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_637796cb842c6a85)]
    fn reference_637796cb842c6a85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_637796cb842c6a85"
        );
        std::hint::black_box(result)
    }
    fn setup_native_755526fb9b381597(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_755526FB9B381597,
        GROUP_NAME,
        "count_pcre_barray_diff_ukey_n_755526fb9b381597"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_755526fb9b381597)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_755526fb9b381597)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_755526fb9b381597)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_755526fb9b381597)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_755526fb9b381597)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_755526fb9b381597)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_755526fb9b381597)]
    #[bench::zero_run(args = (7usize), setup = setup_native_755526fb9b381597)]
    #[bench::space_run(args = (8usize), setup = setup_native_755526fb9b381597)]
    #[bench::newline_run(args = (9usize), setup = setup_native_755526fb9b381597)]
    #[bench::alternating(args = (10usize), setup = setup_native_755526fb9b381597)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_755526fb9b381597)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_755526fb9b381597)]
    fn native_755526fb9b381597(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_755526fb9b381597"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_755526fb9b381597(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_755526FB9B381597,
        GROUP_NAME,
        "count_rust_barray_diff_ukey_n_755526fb9b381597"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_755526fb9b381597)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_755526fb9b381597)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_755526fb9b381597)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_755526fb9b381597)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_755526fb9b381597)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_755526fb9b381597)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_755526fb9b381597)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_755526fb9b381597)]
    #[bench::space_run(args = (8usize), setup = setup_rust_755526fb9b381597)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_755526fb9b381597)]
    #[bench::alternating(args = (10usize), setup = setup_rust_755526fb9b381597)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_755526fb9b381597)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_755526fb9b381597)]
    fn rust_755526fb9b381597(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_755526fb9b381597"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_755526fb9b381597(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_755526FB9B381597,
        GROUP_NAME,
        "count_rust_barray_diff_ukey_n_755526fb9b381597"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_755526fb9b381597)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_755526fb9b381597)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_755526fb9b381597)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_755526fb9b381597)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_755526fb9b381597)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_755526fb9b381597)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_755526fb9b381597)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_755526fb9b381597)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_755526fb9b381597)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_755526fb9b381597)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_755526fb9b381597)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_755526fb9b381597)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_755526fb9b381597)]
    fn reference_755526fb9b381597(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_755526fb9b381597"
        );
        std::hint::black_box(result)
    }
    fn setup_native_790cf05142250669(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_790CF05142250669,
        GROUP_NAME,
        "count_pcre_barray_filter_n_t_790cf05142250669"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_790cf05142250669)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_790cf05142250669)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_790cf05142250669)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_790cf05142250669)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_790cf05142250669)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_790cf05142250669)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_790cf05142250669)]
    #[bench::zero_run(args = (7usize), setup = setup_native_790cf05142250669)]
    #[bench::space_run(args = (8usize), setup = setup_native_790cf05142250669)]
    #[bench::newline_run(args = (9usize), setup = setup_native_790cf05142250669)]
    #[bench::alternating(args = (10usize), setup = setup_native_790cf05142250669)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_790cf05142250669)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_790cf05142250669)]
    fn native_790cf05142250669(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_790cf05142250669"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_790cf05142250669(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_790CF05142250669,
        GROUP_NAME,
        "count_rust_barray_filter_n_t_790cf05142250669"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_790cf05142250669)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_790cf05142250669)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_790cf05142250669)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_790cf05142250669)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_790cf05142250669)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_790cf05142250669)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_790cf05142250669)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_790cf05142250669)]
    #[bench::space_run(args = (8usize), setup = setup_rust_790cf05142250669)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_790cf05142250669)]
    #[bench::alternating(args = (10usize), setup = setup_rust_790cf05142250669)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_790cf05142250669)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_790cf05142250669)]
    fn rust_790cf05142250669(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_790cf05142250669"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_790cf05142250669(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_790CF05142250669,
        GROUP_NAME,
        "count_rust_barray_filter_n_t_790cf05142250669"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_790cf05142250669)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_790cf05142250669)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_790cf05142250669)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_790cf05142250669)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_790cf05142250669)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_790cf05142250669)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_790cf05142250669)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_790cf05142250669)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_790cf05142250669)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_790cf05142250669)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_790cf05142250669)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_790cf05142250669)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_790cf05142250669)]
    fn reference_790cf05142250669(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_790cf05142250669"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7efd30042924e362(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7EFD30042924E362,
        GROUP_NAME,
        "count_pcre_bexec_n_t_0_7efd30042924e362"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7efd30042924e362)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7efd30042924e362)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7efd30042924e362)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7efd30042924e362)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7efd30042924e362)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7efd30042924e362)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7efd30042924e362)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7efd30042924e362)]
    #[bench::space_run(args = (8usize), setup = setup_native_7efd30042924e362)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7efd30042924e362)]
    #[bench::alternating(args = (10usize), setup = setup_native_7efd30042924e362)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7efd30042924e362)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7efd30042924e362)]
    fn native_7efd30042924e362(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7efd30042924e362"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7efd30042924e362(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7EFD30042924E362,
        GROUP_NAME,
        "count_rust_bexec_n_t_0_7efd30042924e362"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7efd30042924e362)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7efd30042924e362)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7efd30042924e362)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7efd30042924e362)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7efd30042924e362)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7efd30042924e362)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7efd30042924e362)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7efd30042924e362)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7efd30042924e362)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7efd30042924e362)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7efd30042924e362)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7efd30042924e362)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7efd30042924e362)]
    fn rust_7efd30042924e362(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7efd30042924e362"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7efd30042924e362(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EFD30042924E362,
        GROUP_NAME,
        "count_rust_bexec_n_t_0_7efd30042924e362"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7efd30042924e362)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7efd30042924e362)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7efd30042924e362)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7efd30042924e362)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7efd30042924e362)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7efd30042924e362)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7efd30042924e362)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7efd30042924e362)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7efd30042924e362)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7efd30042924e362)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7efd30042924e362)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7efd30042924e362)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7efd30042924e362)]
    fn reference_7efd30042924e362(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7efd30042924e362"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8187665b15c30a56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8187665B15C30A56,
        GROUP_NAME,
        "count_pcre_biterator_apply_n_t_8187665b15c30a56"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8187665b15c30a56)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8187665b15c30a56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8187665b15c30a56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8187665b15c30a56)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8187665b15c30a56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8187665b15c30a56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8187665b15c30a56)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8187665b15c30a56)]
    #[bench::space_run(args = (8usize), setup = setup_native_8187665b15c30a56)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8187665b15c30a56)]
    #[bench::alternating(args = (10usize), setup = setup_native_8187665b15c30a56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8187665b15c30a56)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8187665b15c30a56)]
    fn native_8187665b15c30a56(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8187665b15c30a56"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8187665b15c30a56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8187665B15C30A56,
        GROUP_NAME,
        "count_rust_biterator_apply_n_t_8187665b15c30a56"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8187665b15c30a56)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8187665b15c30a56)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8187665b15c30a56)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8187665b15c30a56)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8187665b15c30a56)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8187665b15c30a56)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8187665b15c30a56)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8187665b15c30a56)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8187665b15c30a56)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8187665b15c30a56)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8187665b15c30a56)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8187665b15c30a56)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8187665b15c30a56)]
    fn rust_8187665b15c30a56(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8187665b15c30a56"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8187665b15c30a56(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8187665B15C30A56,
        GROUP_NAME,
        "count_rust_biterator_apply_n_t_8187665b15c30a56"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8187665b15c30a56)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8187665b15c30a56)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8187665b15c30a56)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8187665b15c30a56)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8187665b15c30a56)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8187665b15c30a56)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8187665b15c30a56)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8187665b15c30a56)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8187665b15c30a56)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8187665b15c30a56)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8187665b15c30a56)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8187665b15c30a56)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8187665b15c30a56)]
    fn reference_8187665b15c30a56(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8187665b15c30a56"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8de09f93eac2e941(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8DE09F93EAC2E941,
        GROUP_NAME,
        "count_pcre_bset_error_handler_n_8de09f93eac2e941"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8de09f93eac2e941)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8de09f93eac2e941)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8de09f93eac2e941)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8de09f93eac2e941)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8de09f93eac2e941)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8de09f93eac2e941)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8de09f93eac2e941)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8de09f93eac2e941)]
    #[bench::space_run(args = (8usize), setup = setup_native_8de09f93eac2e941)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8de09f93eac2e941)]
    #[bench::alternating(args = (10usize), setup = setup_native_8de09f93eac2e941)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8de09f93eac2e941)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8de09f93eac2e941)]
    fn native_8de09f93eac2e941(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8de09f93eac2e941"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8de09f93eac2e941(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DE09F93EAC2E941,
        GROUP_NAME,
        "count_rust_bset_error_handler_n_8de09f93eac2e941"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8de09f93eac2e941)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8de09f93eac2e941)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8de09f93eac2e941)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8de09f93eac2e941)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8de09f93eac2e941)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8de09f93eac2e941)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8de09f93eac2e941)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8de09f93eac2e941)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8de09f93eac2e941)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8de09f93eac2e941)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8de09f93eac2e941)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8de09f93eac2e941)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8de09f93eac2e941)]
    fn rust_8de09f93eac2e941(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8de09f93eac2e941"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8de09f93eac2e941(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DE09F93EAC2E941,
        GROUP_NAME,
        "count_rust_bset_error_handler_n_8de09f93eac2e941"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8de09f93eac2e941)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8de09f93eac2e941)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8de09f93eac2e941)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8de09f93eac2e941)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8de09f93eac2e941)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8de09f93eac2e941)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8de09f93eac2e941)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8de09f93eac2e941)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8de09f93eac2e941)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8de09f93eac2e941)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8de09f93eac2e941)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8de09f93eac2e941)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8de09f93eac2e941)]
    fn reference_8de09f93eac2e941(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8de09f93eac2e941"
        );
        std::hint::black_box(result)
    }
    fn setup_native_99ae8081d8287e1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_99AE8081D8287E1F,
        GROUP_NAME,
        "count_pcre_barray_diff_uassoc_n_99ae8081d8287e1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_99ae8081d8287e1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_99ae8081d8287e1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_99ae8081d8287e1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_99ae8081d8287e1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_99ae8081d8287e1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_99ae8081d8287e1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_99ae8081d8287e1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_99ae8081d8287e1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_99ae8081d8287e1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_99ae8081d8287e1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_99ae8081d8287e1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_99ae8081d8287e1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_99ae8081d8287e1f)]
    fn native_99ae8081d8287e1f(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_99ae8081d8287e1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99ae8081d8287e1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99AE8081D8287E1F,
        GROUP_NAME,
        "count_rust_barray_diff_uassoc_n_99ae8081d8287e1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99ae8081d8287e1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99ae8081d8287e1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99ae8081d8287e1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99ae8081d8287e1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99ae8081d8287e1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99ae8081d8287e1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99ae8081d8287e1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99ae8081d8287e1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99ae8081d8287e1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99ae8081d8287e1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99ae8081d8287e1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99ae8081d8287e1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99ae8081d8287e1f)]
    fn rust_99ae8081d8287e1f(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99ae8081d8287e1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99ae8081d8287e1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99AE8081D8287E1F,
        GROUP_NAME,
        "count_rust_barray_diff_uassoc_n_99ae8081d8287e1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99ae8081d8287e1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99ae8081d8287e1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99ae8081d8287e1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99ae8081d8287e1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99ae8081d8287e1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99ae8081d8287e1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99ae8081d8287e1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99ae8081d8287e1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99ae8081d8287e1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99ae8081d8287e1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99ae8081d8287e1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99ae8081d8287e1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99ae8081d8287e1f)]
    fn reference_99ae8081d8287e1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99ae8081d8287e1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9abd64e76dc93ac7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9ABD64E76DC93AC7,
        GROUP_NAME,
        "count_pcre_buasort_n_t_0_9abd64e76dc93ac7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9abd64e76dc93ac7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9abd64e76dc93ac7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9abd64e76dc93ac7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9abd64e76dc93ac7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9abd64e76dc93ac7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9abd64e76dc93ac7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9abd64e76dc93ac7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9abd64e76dc93ac7)]
    #[bench::space_run(args = (8usize), setup = setup_native_9abd64e76dc93ac7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9abd64e76dc93ac7)]
    #[bench::alternating(args = (10usize), setup = setup_native_9abd64e76dc93ac7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9abd64e76dc93ac7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9abd64e76dc93ac7)]
    fn native_9abd64e76dc93ac7(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9abd64e76dc93ac7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9abd64e76dc93ac7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9ABD64E76DC93AC7,
        GROUP_NAME,
        "count_rust_buasort_n_t_0_9abd64e76dc93ac7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9abd64e76dc93ac7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9abd64e76dc93ac7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9abd64e76dc93ac7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9abd64e76dc93ac7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9abd64e76dc93ac7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9abd64e76dc93ac7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9abd64e76dc93ac7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9abd64e76dc93ac7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9abd64e76dc93ac7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9abd64e76dc93ac7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9abd64e76dc93ac7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9abd64e76dc93ac7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9abd64e76dc93ac7)]
    fn rust_9abd64e76dc93ac7(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9abd64e76dc93ac7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9abd64e76dc93ac7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9ABD64E76DC93AC7,
        GROUP_NAME,
        "count_rust_buasort_n_t_0_9abd64e76dc93ac7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9abd64e76dc93ac7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9abd64e76dc93ac7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9abd64e76dc93ac7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9abd64e76dc93ac7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9abd64e76dc93ac7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9abd64e76dc93ac7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9abd64e76dc93ac7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9abd64e76dc93ac7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9abd64e76dc93ac7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9abd64e76dc93ac7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9abd64e76dc93ac7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9abd64e76dc93ac7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9abd64e76dc93ac7)]
    fn reference_9abd64e76dc93ac7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9abd64e76dc93ac7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9bbafb048b1f082a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9BBAFB048B1F082A,
        GROUP_NAME,
        "count_pcre_bcall_user_func_n_9bbafb048b1f082a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9bbafb048b1f082a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9bbafb048b1f082a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9bbafb048b1f082a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9bbafb048b1f082a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9bbafb048b1f082a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9bbafb048b1f082a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9bbafb048b1f082a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9bbafb048b1f082a)]
    #[bench::space_run(args = (8usize), setup = setup_native_9bbafb048b1f082a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9bbafb048b1f082a)]
    #[bench::alternating(args = (10usize), setup = setup_native_9bbafb048b1f082a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9bbafb048b1f082a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9bbafb048b1f082a)]
    fn native_9bbafb048b1f082a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9bbafb048b1f082a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9bbafb048b1f082a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9BBAFB048B1F082A,
        GROUP_NAME,
        "count_rust_bcall_user_func_n_9bbafb048b1f082a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9bbafb048b1f082a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9bbafb048b1f082a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9bbafb048b1f082a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9bbafb048b1f082a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9bbafb048b1f082a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9bbafb048b1f082a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9bbafb048b1f082a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9bbafb048b1f082a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9bbafb048b1f082a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9bbafb048b1f082a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9bbafb048b1f082a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9bbafb048b1f082a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9bbafb048b1f082a)]
    fn rust_9bbafb048b1f082a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9bbafb048b1f082a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9bbafb048b1f082a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9BBAFB048B1F082A,
        GROUP_NAME,
        "count_rust_bcall_user_func_n_9bbafb048b1f082a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9bbafb048b1f082a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9bbafb048b1f082a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9bbafb048b1f082a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9bbafb048b1f082a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9bbafb048b1f082a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9bbafb048b1f082a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9bbafb048b1f082a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9bbafb048b1f082a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9bbafb048b1f082a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9bbafb048b1f082a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9bbafb048b1f082a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9bbafb048b1f082a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9bbafb048b1f082a)]
    fn reference_9bbafb048b1f082a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9bbafb048b1f082a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_afcafabd421acb5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AFCAFABD421ACB5D,
        GROUP_NAME,
        "count_pcre_barray_udiff_assoc_n_afcafabd421acb5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_afcafabd421acb5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_afcafabd421acb5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_afcafabd421acb5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_afcafabd421acb5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_afcafabd421acb5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_afcafabd421acb5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_afcafabd421acb5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_afcafabd421acb5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_afcafabd421acb5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_afcafabd421acb5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_afcafabd421acb5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_afcafabd421acb5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_afcafabd421acb5d)]
    fn native_afcafabd421acb5d(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_afcafabd421acb5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afcafabd421acb5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFCAFABD421ACB5D,
        GROUP_NAME,
        "count_rust_barray_udiff_assoc_n_afcafabd421acb5d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afcafabd421acb5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afcafabd421acb5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afcafabd421acb5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afcafabd421acb5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afcafabd421acb5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afcafabd421acb5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afcafabd421acb5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afcafabd421acb5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afcafabd421acb5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afcafabd421acb5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afcafabd421acb5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afcafabd421acb5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afcafabd421acb5d)]
    fn rust_afcafabd421acb5d(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afcafabd421acb5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afcafabd421acb5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFCAFABD421ACB5D,
        GROUP_NAME,
        "count_rust_barray_udiff_assoc_n_afcafabd421acb5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afcafabd421acb5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afcafabd421acb5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afcafabd421acb5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afcafabd421acb5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afcafabd421acb5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afcafabd421acb5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afcafabd421acb5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afcafabd421acb5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afcafabd421acb5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afcafabd421acb5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afcafabd421acb5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afcafabd421acb5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afcafabd421acb5d)]
    fn reference_afcafabd421acb5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afcafabd421acb5d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b09e0731abf01e1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B09E0731ABF01E1C,
        GROUP_NAME,
        "count_pcre_bcall_user_func_array_b09e0731abf01e1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b09e0731abf01e1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b09e0731abf01e1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b09e0731abf01e1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b09e0731abf01e1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b09e0731abf01e1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b09e0731abf01e1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b09e0731abf01e1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b09e0731abf01e1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b09e0731abf01e1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b09e0731abf01e1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b09e0731abf01e1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b09e0731abf01e1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b09e0731abf01e1c)]
    fn native_b09e0731abf01e1c(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b09e0731abf01e1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b09e0731abf01e1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B09E0731ABF01E1C,
        GROUP_NAME,
        "count_rust_bcall_user_func_array_b09e0731abf01e1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b09e0731abf01e1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b09e0731abf01e1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b09e0731abf01e1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b09e0731abf01e1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b09e0731abf01e1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b09e0731abf01e1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b09e0731abf01e1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b09e0731abf01e1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b09e0731abf01e1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b09e0731abf01e1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b09e0731abf01e1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b09e0731abf01e1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b09e0731abf01e1c)]
    fn rust_b09e0731abf01e1c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b09e0731abf01e1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b09e0731abf01e1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B09E0731ABF01E1C,
        GROUP_NAME,
        "count_rust_bcall_user_func_array_b09e0731abf01e1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b09e0731abf01e1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b09e0731abf01e1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b09e0731abf01e1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b09e0731abf01e1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b09e0731abf01e1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b09e0731abf01e1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b09e0731abf01e1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b09e0731abf01e1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b09e0731abf01e1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b09e0731abf01e1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b09e0731abf01e1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b09e0731abf01e1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b09e0731abf01e1c)]
    fn reference_b09e0731abf01e1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b09e0731abf01e1c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b87751bb0a9c9b7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B87751BB0A9C9B7C,
        GROUP_NAME,
        "count_pcre_bset_exception_handler_n_b87751bb0a9c9b7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b87751bb0a9c9b7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b87751bb0a9c9b7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b87751bb0a9c9b7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b87751bb0a9c9b7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b87751bb0a9c9b7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b87751bb0a9c9b7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b87751bb0a9c9b7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b87751bb0a9c9b7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_b87751bb0a9c9b7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b87751bb0a9c9b7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_b87751bb0a9c9b7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b87751bb0a9c9b7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b87751bb0a9c9b7c)]
    fn native_b87751bb0a9c9b7c(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b87751bb0a9c9b7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b87751bb0a9c9b7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B87751BB0A9C9B7C,
        GROUP_NAME,
        "count_rust_bset_exception_handler_n_b87751bb0a9c9b7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b87751bb0a9c9b7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b87751bb0a9c9b7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b87751bb0a9c9b7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b87751bb0a9c9b7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b87751bb0a9c9b7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b87751bb0a9c9b7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b87751bb0a9c9b7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b87751bb0a9c9b7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b87751bb0a9c9b7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b87751bb0a9c9b7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b87751bb0a9c9b7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b87751bb0a9c9b7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b87751bb0a9c9b7c)]
    fn rust_b87751bb0a9c9b7c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b87751bb0a9c9b7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b87751bb0a9c9b7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B87751BB0A9C9B7C,
        GROUP_NAME,
        "count_rust_bset_exception_handler_n_b87751bb0a9c9b7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b87751bb0a9c9b7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b87751bb0a9c9b7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b87751bb0a9c9b7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b87751bb0a9c9b7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b87751bb0a9c9b7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b87751bb0a9c9b7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b87751bb0a9c9b7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b87751bb0a9c9b7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b87751bb0a9c9b7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b87751bb0a9c9b7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b87751bb0a9c9b7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b87751bb0a9c9b7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b87751bb0a9c9b7c)]
    fn reference_b87751bb0a9c9b7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b87751bb0a9c9b7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_baab0cf7ceb4afc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BAAB0CF7CEB4AFC8,
        GROUP_NAME,
        "count_pcre_bpreg_replace_callback_n_baab0cf7ceb4afc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_baab0cf7ceb4afc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_baab0cf7ceb4afc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_baab0cf7ceb4afc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_baab0cf7ceb4afc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_baab0cf7ceb4afc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_baab0cf7ceb4afc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_baab0cf7ceb4afc8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_baab0cf7ceb4afc8)]
    #[bench::space_run(args = (8usize), setup = setup_native_baab0cf7ceb4afc8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_baab0cf7ceb4afc8)]
    #[bench::alternating(args = (10usize), setup = setup_native_baab0cf7ceb4afc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_baab0cf7ceb4afc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_baab0cf7ceb4afc8)]
    fn native_baab0cf7ceb4afc8(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_baab0cf7ceb4afc8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_baab0cf7ceb4afc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BAAB0CF7CEB4AFC8,
        GROUP_NAME,
        "count_rust_bpreg_replace_callback_n_baab0cf7ceb4afc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_baab0cf7ceb4afc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_baab0cf7ceb4afc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_baab0cf7ceb4afc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_baab0cf7ceb4afc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_baab0cf7ceb4afc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_baab0cf7ceb4afc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_baab0cf7ceb4afc8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_baab0cf7ceb4afc8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_baab0cf7ceb4afc8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_baab0cf7ceb4afc8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_baab0cf7ceb4afc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_baab0cf7ceb4afc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_baab0cf7ceb4afc8)]
    fn rust_baab0cf7ceb4afc8(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_baab0cf7ceb4afc8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_baab0cf7ceb4afc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BAAB0CF7CEB4AFC8,
        GROUP_NAME,
        "count_rust_bpreg_replace_callback_n_baab0cf7ceb4afc8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_baab0cf7ceb4afc8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_baab0cf7ceb4afc8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_baab0cf7ceb4afc8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_baab0cf7ceb4afc8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_baab0cf7ceb4afc8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_baab0cf7ceb4afc8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_baab0cf7ceb4afc8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_baab0cf7ceb4afc8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_baab0cf7ceb4afc8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_baab0cf7ceb4afc8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_baab0cf7ceb4afc8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_baab0cf7ceb4afc8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_baab0cf7ceb4afc8)]
    fn reference_baab0cf7ceb4afc8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_baab0cf7ceb4afc8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd1e8534948146b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD1E8534948146B7,
        GROUP_NAME,
        "count_pcre_bmb_ereg_replace_callback_bd1e8534948146b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd1e8534948146b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd1e8534948146b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd1e8534948146b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd1e8534948146b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd1e8534948146b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd1e8534948146b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd1e8534948146b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd1e8534948146b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd1e8534948146b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd1e8534948146b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd1e8534948146b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd1e8534948146b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd1e8534948146b7)]
    fn native_bd1e8534948146b7(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd1e8534948146b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd1e8534948146b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD1E8534948146B7,
        GROUP_NAME,
        "count_rust_bmb_ereg_replace_callback_bd1e8534948146b7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd1e8534948146b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd1e8534948146b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd1e8534948146b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd1e8534948146b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd1e8534948146b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd1e8534948146b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd1e8534948146b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd1e8534948146b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd1e8534948146b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd1e8534948146b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd1e8534948146b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd1e8534948146b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd1e8534948146b7)]
    fn rust_bd1e8534948146b7(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd1e8534948146b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd1e8534948146b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD1E8534948146B7,
        GROUP_NAME,
        "count_rust_bmb_ereg_replace_callback_bd1e8534948146b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd1e8534948146b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd1e8534948146b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd1e8534948146b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd1e8534948146b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd1e8534948146b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd1e8534948146b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd1e8534948146b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd1e8534948146b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd1e8534948146b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd1e8534948146b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd1e8534948146b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd1e8534948146b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd1e8534948146b7)]
    fn reference_bd1e8534948146b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd1e8534948146b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c150f0fb942a3943(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C150F0FB942A3943,
        GROUP_NAME,
        "count_pcre_beval_n_t_0_c150f0fb942a3943"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c150f0fb942a3943)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c150f0fb942a3943)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c150f0fb942a3943)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c150f0fb942a3943)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c150f0fb942a3943)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c150f0fb942a3943)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c150f0fb942a3943)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c150f0fb942a3943)]
    #[bench::space_run(args = (8usize), setup = setup_native_c150f0fb942a3943)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c150f0fb942a3943)]
    #[bench::alternating(args = (10usize), setup = setup_native_c150f0fb942a3943)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c150f0fb942a3943)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c150f0fb942a3943)]
    fn native_c150f0fb942a3943(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c150f0fb942a3943"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c150f0fb942a3943(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C150F0FB942A3943,
        GROUP_NAME,
        "count_rust_beval_n_t_0_c150f0fb942a3943"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c150f0fb942a3943)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c150f0fb942a3943)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c150f0fb942a3943)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c150f0fb942a3943)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c150f0fb942a3943)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c150f0fb942a3943)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c150f0fb942a3943)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c150f0fb942a3943)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c150f0fb942a3943)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c150f0fb942a3943)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c150f0fb942a3943)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c150f0fb942a3943)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c150f0fb942a3943)]
    fn rust_c150f0fb942a3943(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c150f0fb942a3943"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c150f0fb942a3943(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C150F0FB942A3943,
        GROUP_NAME,
        "count_rust_beval_n_t_0_c150f0fb942a3943"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c150f0fb942a3943)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c150f0fb942a3943)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c150f0fb942a3943)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c150f0fb942a3943)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c150f0fb942a3943)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c150f0fb942a3943)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c150f0fb942a3943)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c150f0fb942a3943)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c150f0fb942a3943)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c150f0fb942a3943)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c150f0fb942a3943)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c150f0fb942a3943)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c150f0fb942a3943)]
    fn reference_c150f0fb942a3943(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c150f0fb942a3943"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c1971f8634cf6d68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C1971F8634CF6D68,
        GROUP_NAME,
        "count_pcre_bpcntl_exec_n_t_c1971f8634cf6d68"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c1971f8634cf6d68)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c1971f8634cf6d68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c1971f8634cf6d68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c1971f8634cf6d68)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c1971f8634cf6d68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c1971f8634cf6d68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c1971f8634cf6d68)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c1971f8634cf6d68)]
    #[bench::space_run(args = (8usize), setup = setup_native_c1971f8634cf6d68)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c1971f8634cf6d68)]
    #[bench::alternating(args = (10usize), setup = setup_native_c1971f8634cf6d68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c1971f8634cf6d68)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c1971f8634cf6d68)]
    fn native_c1971f8634cf6d68(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c1971f8634cf6d68"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1971f8634cf6d68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C1971F8634CF6D68,
        GROUP_NAME,
        "count_rust_bpcntl_exec_n_t_c1971f8634cf6d68"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c1971f8634cf6d68)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1971f8634cf6d68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1971f8634cf6d68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1971f8634cf6d68)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1971f8634cf6d68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1971f8634cf6d68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1971f8634cf6d68)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1971f8634cf6d68)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1971f8634cf6d68)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1971f8634cf6d68)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1971f8634cf6d68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1971f8634cf6d68)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1971f8634cf6d68)]
    fn rust_c1971f8634cf6d68(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1971f8634cf6d68"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1971f8634cf6d68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1971F8634CF6D68,
        GROUP_NAME,
        "count_rust_bpcntl_exec_n_t_c1971f8634cf6d68"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1971f8634cf6d68)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1971f8634cf6d68)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1971f8634cf6d68)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1971f8634cf6d68)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1971f8634cf6d68)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1971f8634cf6d68)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1971f8634cf6d68)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1971f8634cf6d68)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1971f8634cf6d68)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1971f8634cf6d68)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1971f8634cf6d68)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1971f8634cf6d68)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1971f8634cf6d68)]
    fn reference_c1971f8634cf6d68(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1971f8634cf6d68"
        );
        std::hint::black_box(result)
    }
    #[expect(
        clippy::too_many_lines,
        reason = "registers each fixed comparison separately"
    )]
    fn criterion_benchmarks(criterion: &mut criterion::Criterion) {
        let mut group = criterion.benchmark_group(GROUP_NAME);
        group.sample_size(20);
        group.warm_up_time(std::time::Duration::from_millis(500));
        group.measurement_time(std::time::Duration::from_secs(2));
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0ABD35F9E4E845B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0abd35f9e4e845b4(regime);
                    bencher.iter(|| native_0abd35f9e4e845b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0ABD35F9E4E845B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0abd35f9e4e845b4(regime);
                    bencher.iter(|| rust_0abd35f9e4e845b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0ABD35F9E4E845B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0abd35f9e4e845b4(regime);
                    bencher.iter(|| reference_0abd35f9e4e845b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1056E0091849A9EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1056e0091849a9eb(regime);
                    bencher.iter(|| native_1056e0091849a9eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1056E0091849A9EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1056e0091849a9eb(regime);
                    bencher.iter(|| rust_1056e0091849a9eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1056E0091849A9EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1056e0091849a9eb(regime);
                    bencher.iter(|| reference_1056e0091849a9eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1549A54107E53FF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1549a54107e53ff9(regime);
                    bencher.iter(|| native_1549a54107e53ff9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1549A54107E53FF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1549a54107e53ff9(regime);
                    bencher.iter(|| rust_1549a54107e53ff9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1549A54107E53FF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1549a54107e53ff9(regime);
                    bencher.iter(|| reference_1549a54107e53ff9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18BE3B2C76909BF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18be3b2c76909bf9(regime);
                    bencher.iter(|| native_18be3b2c76909bf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18BE3B2C76909BF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18be3b2c76909bf9(regime);
                    bencher.iter(|| rust_18be3b2c76909bf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18BE3B2C76909BF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18be3b2c76909bf9(regime);
                    bencher.iter(|| reference_18be3b2c76909bf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E7F367D6C912A60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e7f367d6c912a60(regime);
                    bencher.iter(|| native_1e7f367d6c912a60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E7F367D6C912A60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e7f367d6c912a60(regime);
                    bencher.iter(|| rust_1e7f367d6c912a60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E7F367D6C912A60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e7f367d6c912a60(regime);
                    bencher.iter(|| reference_1e7f367d6c912a60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_24DE06BCCCED6FE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_24de06bccced6fe3(regime);
                    bencher.iter(|| native_24de06bccced6fe3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24DE06BCCCED6FE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24de06bccced6fe3(regime);
                    bencher.iter(|| rust_24de06bccced6fe3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24DE06BCCCED6FE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24de06bccced6fe3(regime);
                    bencher.iter(|| reference_24de06bccced6fe3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_257A4DF412540D16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_257a4df412540d16(regime);
                    bencher.iter(|| native_257a4df412540d16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_257A4DF412540D16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_257a4df412540d16(regime);
                    bencher.iter(|| rust_257a4df412540d16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_257A4DF412540D16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_257a4df412540d16(regime);
                    bencher.iter(|| reference_257a4df412540d16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32D90C8769485FA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32d90c8769485fa3(regime);
                    bencher.iter(|| native_32d90c8769485fa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32D90C8769485FA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32d90c8769485fa3(regime);
                    bencher.iter(|| rust_32d90c8769485fa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32D90C8769485FA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32d90c8769485fa3(regime);
                    bencher.iter(|| reference_32d90c8769485fa3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3546878CBCA5DB75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3546878cbca5db75(regime);
                    bencher.iter(|| native_3546878cbca5db75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3546878CBCA5DB75.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3546878cbca5db75(regime);
                    bencher.iter(|| rust_3546878cbca5db75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3546878CBCA5DB75.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3546878cbca5db75(regime);
                    bencher.iter(|| reference_3546878cbca5db75(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_37F76A7FCA8821F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_37f76a7fca8821f4(regime);
                    bencher.iter(|| native_37f76a7fca8821f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37F76A7FCA8821F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37f76a7fca8821f4(regime);
                    bencher.iter(|| rust_37f76a7fca8821f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37F76A7FCA8821F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37f76a7fca8821f4(regime);
                    bencher.iter(|| reference_37f76a7fca8821f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3CCFF2DA658EA4D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ccff2da658ea4d7(regime);
                    bencher.iter(|| native_3ccff2da658ea4d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3CCFF2DA658EA4D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3ccff2da658ea4d7(regime);
                    bencher.iter(|| rust_3ccff2da658ea4d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3CCFF2DA658EA4D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ccff2da658ea4d7(regime);
                    bencher.iter(|| reference_3ccff2da658ea4d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4703AD9A12648A4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4703ad9a12648a4c(regime);
                    bencher.iter(|| native_4703ad9a12648a4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4703AD9A12648A4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4703ad9a12648a4c(regime);
                    bencher.iter(|| rust_4703ad9a12648a4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4703AD9A12648A4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4703ad9a12648a4c(regime);
                    bencher.iter(|| reference_4703ad9a12648a4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47EB7FB3D331CA84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47eb7fb3d331ca84(regime);
                    bencher.iter(|| native_47eb7fb3d331ca84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47EB7FB3D331CA84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47eb7fb3d331ca84(regime);
                    bencher.iter(|| rust_47eb7fb3d331ca84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47EB7FB3D331CA84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47eb7fb3d331ca84(regime);
                    bencher.iter(|| reference_47eb7fb3d331ca84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4892AE608F7362AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4892ae608f7362aa(regime);
                    bencher.iter(|| native_4892ae608f7362aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4892AE608F7362AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4892ae608f7362aa(regime);
                    bencher.iter(|| rust_4892ae608f7362aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4892AE608F7362AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4892ae608f7362aa(regime);
                    bencher.iter(|| reference_4892ae608f7362aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_517A0DD891A82C07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_517a0dd891a82c07(regime);
                    bencher.iter(|| native_517a0dd891a82c07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_517A0DD891A82C07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_517a0dd891a82c07(regime);
                    bencher.iter(|| rust_517a0dd891a82c07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_517A0DD891A82C07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_517a0dd891a82c07(regime);
                    bencher.iter(|| reference_517a0dd891a82c07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5C44555EBF25B75F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5c44555ebf25b75f(regime);
                    bencher.iter(|| native_5c44555ebf25b75f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C44555EBF25B75F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c44555ebf25b75f(regime);
                    bencher.iter(|| rust_5c44555ebf25b75f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C44555EBF25B75F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c44555ebf25b75f(regime);
                    bencher.iter(|| reference_5c44555ebf25b75f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_637796CB842C6A85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_637796cb842c6a85(regime);
                    bencher.iter(|| native_637796cb842c6a85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_637796CB842C6A85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_637796cb842c6a85(regime);
                    bencher.iter(|| rust_637796cb842c6a85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_637796CB842C6A85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_637796cb842c6a85(regime);
                    bencher.iter(|| reference_637796cb842c6a85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_755526FB9B381597.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_755526fb9b381597(regime);
                    bencher.iter(|| native_755526fb9b381597(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_755526FB9B381597.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_755526fb9b381597(regime);
                    bencher.iter(|| rust_755526fb9b381597(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_755526FB9B381597.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_755526fb9b381597(regime);
                    bencher.iter(|| reference_755526fb9b381597(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_790CF05142250669.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_790cf05142250669(regime);
                    bencher.iter(|| native_790cf05142250669(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_790CF05142250669.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_790cf05142250669(regime);
                    bencher.iter(|| rust_790cf05142250669(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_790CF05142250669.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_790cf05142250669(regime);
                    bencher.iter(|| reference_790cf05142250669(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7EFD30042924E362.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7efd30042924e362(regime);
                    bencher.iter(|| native_7efd30042924e362(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EFD30042924E362.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7efd30042924e362(regime);
                    bencher.iter(|| rust_7efd30042924e362(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EFD30042924E362.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7efd30042924e362(regime);
                    bencher.iter(|| reference_7efd30042924e362(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8187665B15C30A56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8187665b15c30a56(regime);
                    bencher.iter(|| native_8187665b15c30a56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8187665B15C30A56.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8187665b15c30a56(regime);
                    bencher.iter(|| rust_8187665b15c30a56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8187665B15C30A56.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8187665b15c30a56(regime);
                    bencher.iter(|| reference_8187665b15c30a56(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8DE09F93EAC2E941.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8de09f93eac2e941(regime);
                    bencher.iter(|| native_8de09f93eac2e941(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DE09F93EAC2E941.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8de09f93eac2e941(regime);
                    bencher.iter(|| rust_8de09f93eac2e941(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DE09F93EAC2E941.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8de09f93eac2e941(regime);
                    bencher.iter(|| reference_8de09f93eac2e941(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_99AE8081D8287E1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_99ae8081d8287e1f(regime);
                    bencher.iter(|| native_99ae8081d8287e1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99AE8081D8287E1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99ae8081d8287e1f(regime);
                    bencher.iter(|| rust_99ae8081d8287e1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99AE8081D8287E1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99ae8081d8287e1f(regime);
                    bencher.iter(|| reference_99ae8081d8287e1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9ABD64E76DC93AC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9abd64e76dc93ac7(regime);
                    bencher.iter(|| native_9abd64e76dc93ac7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9ABD64E76DC93AC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9abd64e76dc93ac7(regime);
                    bencher.iter(|| rust_9abd64e76dc93ac7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9ABD64E76DC93AC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9abd64e76dc93ac7(regime);
                    bencher.iter(|| reference_9abd64e76dc93ac7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9BBAFB048B1F082A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9bbafb048b1f082a(regime);
                    bencher.iter(|| native_9bbafb048b1f082a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9BBAFB048B1F082A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9bbafb048b1f082a(regime);
                    bencher.iter(|| rust_9bbafb048b1f082a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9BBAFB048B1F082A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9bbafb048b1f082a(regime);
                    bencher.iter(|| reference_9bbafb048b1f082a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AFCAFABD421ACB5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_afcafabd421acb5d(regime);
                    bencher.iter(|| native_afcafabd421acb5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFCAFABD421ACB5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afcafabd421acb5d(regime);
                    bencher.iter(|| rust_afcafabd421acb5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFCAFABD421ACB5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afcafabd421acb5d(regime);
                    bencher.iter(|| reference_afcafabd421acb5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B09E0731ABF01E1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b09e0731abf01e1c(regime);
                    bencher.iter(|| native_b09e0731abf01e1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B09E0731ABF01E1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b09e0731abf01e1c(regime);
                    bencher.iter(|| rust_b09e0731abf01e1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B09E0731ABF01E1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b09e0731abf01e1c(regime);
                    bencher.iter(|| reference_b09e0731abf01e1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B87751BB0A9C9B7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b87751bb0a9c9b7c(regime);
                    bencher.iter(|| native_b87751bb0a9c9b7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B87751BB0A9C9B7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b87751bb0a9c9b7c(regime);
                    bencher.iter(|| rust_b87751bb0a9c9b7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B87751BB0A9C9B7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b87751bb0a9c9b7c(regime);
                    bencher.iter(|| reference_b87751bb0a9c9b7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BAAB0CF7CEB4AFC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_baab0cf7ceb4afc8(regime);
                    bencher.iter(|| native_baab0cf7ceb4afc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BAAB0CF7CEB4AFC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_baab0cf7ceb4afc8(regime);
                    bencher.iter(|| rust_baab0cf7ceb4afc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BAAB0CF7CEB4AFC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_baab0cf7ceb4afc8(regime);
                    bencher.iter(|| reference_baab0cf7ceb4afc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD1E8534948146B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd1e8534948146b7(regime);
                    bencher.iter(|| native_bd1e8534948146b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD1E8534948146B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd1e8534948146b7(regime);
                    bencher.iter(|| rust_bd1e8534948146b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD1E8534948146B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd1e8534948146b7(regime);
                    bencher.iter(|| reference_bd1e8534948146b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C150F0FB942A3943.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c150f0fb942a3943(regime);
                    bencher.iter(|| native_c150f0fb942a3943(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C150F0FB942A3943.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c150f0fb942a3943(regime);
                    bencher.iter(|| rust_c150f0fb942a3943(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C150F0FB942A3943.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c150f0fb942a3943(regime);
                    bencher.iter(|| reference_c150f0fb942a3943(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C1971F8634CF6D68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c1971f8634cf6d68(regime);
                    bencher.iter(|| native_c1971f8634cf6d68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1971F8634CF6D68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1971f8634cf6d68(regime);
                    bencher.iter(|| rust_c1971f8634cf6d68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1971F8634CF6D68.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1971f8634cf6d68(regime);
                    bencher.iter(|| reference_c1971f8634cf6d68(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_0ABD35F9E4E845B4 , RUST_0ABD35F9E4E845B4 , REFERENCE_0ABD35F9E4E845B4 , NATIVE_1056E0091849A9EB , RUST_1056E0091849A9EB , REFERENCE_1056E0091849A9EB , NATIVE_1549A54107E53FF9 , RUST_1549A54107E53FF9 , REFERENCE_1549A54107E53FF9 , NATIVE_18BE3B2C76909BF9 , RUST_18BE3B2C76909BF9 , REFERENCE_18BE3B2C76909BF9 , NATIVE_1E7F367D6C912A60 , RUST_1E7F367D6C912A60 , REFERENCE_1E7F367D6C912A60 , NATIVE_24DE06BCCCED6FE3 , RUST_24DE06BCCCED6FE3 , REFERENCE_24DE06BCCCED6FE3 , NATIVE_257A4DF412540D16 , RUST_257A4DF412540D16 , REFERENCE_257A4DF412540D16 , NATIVE_32D90C8769485FA3 , RUST_32D90C8769485FA3 , REFERENCE_32D90C8769485FA3 , NATIVE_3546878CBCA5DB75 , RUST_3546878CBCA5DB75 , REFERENCE_3546878CBCA5DB75 , NATIVE_37F76A7FCA8821F4 , RUST_37F76A7FCA8821F4 , REFERENCE_37F76A7FCA8821F4 , NATIVE_3CCFF2DA658EA4D7 , RUST_3CCFF2DA658EA4D7 , REFERENCE_3CCFF2DA658EA4D7 , NATIVE_4703AD9A12648A4C , RUST_4703AD9A12648A4C , REFERENCE_4703AD9A12648A4C , NATIVE_47EB7FB3D331CA84 , RUST_47EB7FB3D331CA84 , REFERENCE_47EB7FB3D331CA84 , NATIVE_4892AE608F7362AA , RUST_4892AE608F7362AA , REFERENCE_4892AE608F7362AA , NATIVE_517A0DD891A82C07 , RUST_517A0DD891A82C07 , REFERENCE_517A0DD891A82C07 , NATIVE_5C44555EBF25B75F , RUST_5C44555EBF25B75F , REFERENCE_5C44555EBF25B75F , NATIVE_637796CB842C6A85 , RUST_637796CB842C6A85 , REFERENCE_637796CB842C6A85 , NATIVE_755526FB9B381597 , RUST_755526FB9B381597 , REFERENCE_755526FB9B381597 , NATIVE_790CF05142250669 , RUST_790CF05142250669 , REFERENCE_790CF05142250669 , NATIVE_7EFD30042924E362 , RUST_7EFD30042924E362 , REFERENCE_7EFD30042924E362 , NATIVE_8187665B15C30A56 , RUST_8187665B15C30A56 , REFERENCE_8187665B15C30A56 , NATIVE_8DE09F93EAC2E941 , RUST_8DE09F93EAC2E941 , REFERENCE_8DE09F93EAC2E941 , NATIVE_99AE8081D8287E1F , RUST_99AE8081D8287E1F , REFERENCE_99AE8081D8287E1F , NATIVE_9ABD64E76DC93AC7 , RUST_9ABD64E76DC93AC7 , REFERENCE_9ABD64E76DC93AC7 , NATIVE_9BBAFB048B1F082A , RUST_9BBAFB048B1F082A , REFERENCE_9BBAFB048B1F082A , NATIVE_AFCAFABD421ACB5D , RUST_AFCAFABD421ACB5D , REFERENCE_AFCAFABD421ACB5D , NATIVE_B09E0731ABF01E1C , RUST_B09E0731ABF01E1C , REFERENCE_B09E0731ABF01E1C , NATIVE_B87751BB0A9C9B7C , RUST_B87751BB0A9C9B7C , REFERENCE_B87751BB0A9C9B7C , NATIVE_BAAB0CF7CEB4AFC8 , RUST_BAAB0CF7CEB4AFC8 , REFERENCE_BAAB0CF7CEB4AFC8 , NATIVE_BD1E8534948146B7 , RUST_BD1E8534948146B7 , REFERENCE_BD1E8534948146B7 , NATIVE_C150F0FB942A3943 , RUST_C150F0FB942A3943 , REFERENCE_C150F0FB942A3943 , NATIVE_C1971F8634CF6D68 , RUST_C1971F8634CF6D68 , REFERENCE_C1971F8634CF6D68] , } , } ,);
    fn instruction_config() -> gungraun::LibraryBenchmarkConfig {
        let mut config = gungraun::LibraryBenchmarkConfig::default();
        config.tool(
            gungraun::Callgrind::default()
                .soft_limits([(gungraun::EventKind::Ir, 1.0)])
                .fail_fast(false),
        );
        config
    }
    pub(super) fn run() {
        main();
    }
}
fn run_benchmarks() {
    measurements::run();
}
fn main() {
    if !support::handle_command(GROUP_NAME, &ENTRIES) {
        run_benchmarks();
    }
}
