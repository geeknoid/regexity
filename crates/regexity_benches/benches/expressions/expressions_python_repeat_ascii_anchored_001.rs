//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_ascii_anchored_001";
regexity::regex!(Native0, "^[A-Z0-9_ $]+$", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[A-Z0-9_ $]+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[a-z]+[A-Za-z0-9]*$", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[a-z]+[A-Za-z0-9]*$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^[A-Za-z0-9._-]+@[A-Za-z0-9._-]+$",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[A-Za-z0-9._-]+@[A-Za-z0-9._-]+$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^[a-zA-Z0-9]+\\/[a-zA-Z0-9\\-]+$",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[a-zA-Z0-9]+\\/[a-zA-Z0-9\\-]+$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^[0-9]+\\.[0-9]+\\.[0-9]+\\.[0-9]+$",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[0-9]+\\.[0-9]+\\.[0-9]+\\.[0-9]+$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\\.[A-Za-z]{2,7}$",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\\.[A-Za-z]{2,7}$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[a-zA-Z0-9.\\-_]{1,255}$", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[a-zA-Z0-9.\\-_]{1,255}$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[A-Za-z0-9._:-]{1,128}$", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[A-Za-z0-9._:-]{1,128}$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[1-9A-HJ-NP-Za-km-z]{32,44}$", dialect = Python);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[1-9A-HJ-NP-Za-km-z]{32,44}$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^[a-zA-Z0-9 _+.,@()'\\[\\]/:-]{1,240}$",
    dialect = Python
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^[a-zA-Z0-9 _+.,@()'\\[\\]/:-]{1,240}$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[A-Za-z0-9_-]{32,128}$", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[A-Za-z0-9_-]{32,128}$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[0-9A-F]{64}$", dialect = Python);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[0-9A-F]{64}$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[0-9a-fA-F]{7,64}$", dialect = Python);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[0-9a-fA-F]{7,64}$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^[a-fA-F0-9]{40}$", dialect = Python);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^[a-fA-F0-9]{40}$", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[a-zA-Z0-9_.:/-]{1,160}$", dialect = Python);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[a-zA-Z0-9_.:/-]{1,160}$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[a-zA-Z0-9\\-]{1,63}$", dialect = Python);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[a-zA-Z0-9\\-]{1,63}$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[A-Za-z0-9_-]{1,64}$", dialect = Python);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[A-Za-z0-9_-]{1,64}$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[0-9]{8}-[0-9]{6}$", dialect = Python);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[0-9]{8}-[0-9]{6}$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^\\.{1,2}/", dialect = Python);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\.{1,2}/", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "(?i)^[rubf]*$", dialect = Python);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(?i)^[rubf]*$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[a-zA-Z0-9_]*$", dialect = Python);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[a-zA-Z0-9_]*$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[rwxXstugo]*$", dialect = Python);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[rwxXstugo]*$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[\\t ]*\\n", dialect = Python);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[\\t ]*\\n", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(www\\.)?dzen\\.ru$", dialect = Python);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(www\\.)?dzen\\.ru$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(www\\.)?instagram\\.com$", dialect = Python);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(www\\.)?instagram\\.com$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(www\\.)?telegram\\.me$", dialect = Python);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(www\\.)?telegram\\.me$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^(www\\.)?t\\.me$", dialect = Python);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^(www\\.)?t\\.me$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(www\\.)?vkvideo\\.ru$", dialect = Python);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(www\\.)?vkvideo\\.ru$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^(www\\.)?max\\.ru$", dialect = Python);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^(www\\.)?max\\.ru$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^(www\\.)?tiktok\\.com$", dialect = Python);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(www\\.)?tiktok\\.com$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^N?VARCHAR2", dialect = Python);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^N?VARCHAR2", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^egg=([-A-Za-z0-9_.+!]+)$", dialect = Python);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^egg=([-A-Za-z0-9_.+!]+)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11149usize,
        id: "d12920c88b64b5c7",
        pattern: "^[A-Z0-9_ $]+$",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/lib/sqlalchemy/sql/compiler.py#L256",
        dialect: "python",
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
        index: 11622usize,
        id: "797e38a08c3376d8",
        pattern: "^[a-z]+[A-Za-z0-9]*$",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/pydantic/alias_generators.py#L36",
        dialect: "python",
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
        index: 15089usize,
        id: "1d75d889bb9d8f0d",
        pattern: "^[A-Za-z0-9._-]+@[A-Za-z0-9._-]+$",
        engine: "Python re",
        url: "https://github.com/CedricRiedel/Odysseus1/blob/051751adcda2f5177e11ba18b32965f67933c712/routes/cookbook_helpers.py#L21",
        dialect: "python",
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
        index: 14924usize,
        id: "4bfa873713507279",
        pattern: "^[a-zA-Z0-9]+\\/[a-zA-Z0-9\\-]+$",
        engine: "Python re",
        url: "https://github.com/firebreath/FireBreath/blob/d79534ef5a91d78debd7b102a640ff7857750e48/fbgen/gen_templates.py#L88",
        dialect: "python",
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
        index: 11056usize,
        id: "4a85f06ab3bc28dd",
        pattern: "^[0-9]+\\.[0-9]+\\.[0-9]+\\.[0-9]+$",
        engine: "Python re",
        url: "https://github.com/encode/httpx/blob/b5addb64f0161ff6bfe94c124ef76f6a1fba5254/httpx/_urlparse.py#L154",
        dialect: "python",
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
        index: 15282usize,
        id: "f1fa9557ae1cf55d",
        pattern: "^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\\.[A-Za-z]{2,7}$",
        engine: "Python re",
        url: "https://github.com/wizarrrr/wizarr/blob/8e06fd49180deb94f955f5cbd0111515f6ae9d11/app/services/media/kavita.py#L26",
        dialect: "python",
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
        index: 11505usize,
        id: "0609eb9be70669a0",
        pattern: "^[a-zA-Z0-9.\\-_]{1,255}$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/handlers.py#L92",
        dialect: "python",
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
        index: 15081usize,
        id: "22d754429adcfcf9",
        pattern: "^[A-Za-z0-9._:-]{1,128}$",
        engine: "Python re",
        url: "https://github.com/escoffier-labs/brigade/blob/064e651f24c216dfcc197efd881f9ac66e61462e/src/brigade/runs_cmd.py#L141",
        dialect: "python",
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
        index: 15517usize,
        id: "32e768a200d2e434",
        pattern: "^[1-9A-HJ-NP-Za-km-z]{32,44}$",
        engine: "Python re",
        url: "https://github.com/mihsan02/prima-ojk/blob/8a1e7ee7e85c4fc137036b265822b002e34f135a/prima-backend/app.py#L278",
        dialect: "python",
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
        index: 15498usize,
        id: "38fa6fb0f2bff566",
        pattern: "^[a-zA-Z0-9 _+.,@()'\\[\\]/:-]{1,240}$",
        engine: "Python re",
        url: "https://github.com/cyIVER/lantern/blob/b12ed44b6479f0763ebe2918f551231a53db666f/minecraft-ui/app/audit_log.py#L16",
        dialect: "python",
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
        index: 15080usize,
        id: "622324125a91a391",
        pattern: "^[A-Za-z0-9_-]{32,128}$",
        engine: "Python re",
        url: "https://github.com/escoffier-labs/brigade/blob/064e651f24c216dfcc197efd881f9ac66e61462e/src/brigade/runs_cmd.py#L140",
        dialect: "python",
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
        index: 15410usize,
        id: "62cf8f2332eb8c1f",
        pattern: "^[0-9A-F]{64}$",
        engine: "Python re",
        url: "https://github.com/genomoncology/biomcp/blob/450438da9500b4982af5c60c8867b3fbe818e136/release/signing.py#L36",
        dialect: "python",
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
        index: 15525usize,
        id: "659b0cc90f346038",
        pattern: "^[0-9a-fA-F]{7,64}$",
        engine: "Python re",
        url: "https://github.com/purseclab/kernelcveanalysis/blob/4dddf4aa992a78b9f48193b571747a0a51355a34/ingots_tools/kpatch/lpe_dataset/checkpoints/2026-08-19_before_commit_tree_field/extract_fix_commits.py#L46",
        dialect: "python",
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
        index: 11429usize,
        id: "78ba419fd74a712d",
        pattern: "^[a-fA-F0-9]{40}$",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_internal/vcs/git.py#L39",
        dialect: "python",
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
        index: 15497usize,
        id: "8ef3ebfa15c8e70c",
        pattern: "^[a-zA-Z0-9_.:/-]{1,160}$",
        engine: "Python re",
        url: "https://github.com/cyIVER/lantern/blob/b12ed44b6479f0763ebe2918f551231a53db666f/minecraft-ui/app/audit_log.py#L15",
        dialect: "python",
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
        index: 11511usize,
        id: "9321cbfa264901c4",
        pattern: "^[a-zA-Z0-9\\-]{1,63}$",
        engine: "Python re",
        url: "https://github.com/aws/aws-cli/blob/5ad8dc60682d72edf21be96f0a591402f91ee45e/awscli/botocore/utils.py#L2647",
        dialect: "python",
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
        index: 15091usize,
        id: "c4f0b5a126b05b86",
        pattern: "^[A-Za-z0-9_-]{1,64}$",
        engine: "Python re",
        url: "https://github.com/CedricRiedel/Odysseus1/blob/051751adcda2f5177e11ba18b32965f67933c712/routes/cookbook_helpers.py#L27",
        dialect: "python",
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
        index: 15444usize,
        id: "2d770b4d6f006446",
        pattern: "^[0-9]{8}-[0-9]{6}$",
        engine: "Python re",
        url: "https://github.com/misaka-cpu/privdns-gateway/blob/65c399a13fd653758dac18240a40e8cd3a11a679/deploy/bot/cfgrestore.py#L313",
        dialect: "python",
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
        index: 11802usize,
        id: "565b9c313d2d4bad",
        pattern: "^\\.{1,2}/",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/vcs/git/backend.py#L43",
        dialect: "python",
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
        index: 1575usize,
        id: "7bd82d006beede3d",
        pattern: "(?i)^[rubf]*$",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/inputtransformer2.py#L103",
        dialect: "python",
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
        index: 11539usize,
        id: "7d4c89326570d99a",
        pattern: "^[a-zA-Z0-9_]*$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/domains/cpp/__init__.py#L241",
        dialect: "python",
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
        index: 11680usize,
        id: "eccab24a76ab6230",
        pattern: "^[rwxXstugo]*$",
        engine: "Python re",
        url: "https://github.com/ansible/ansible/blob/5cc09f98dd8510e8ac4be7d370d768dd1e281d34/lib/ansible/module_utils/basic.py#L198",
        dialect: "python",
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
        index: 11279usize,
        id: "6ae16ad224c40a7f",
        pattern: "^[\\t ]*\\n",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_build_utils/tempita/_tempita.py#L633",
        dialect: "python",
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
        index: 15313usize,
        id: "369a56d6118a22e2",
        pattern: "^(www\\.)?dzen\\.ru$",
        engine: "Python re",
        url: "https://github.com/falexsun/PRIZMA/blob/dbf693cbc51b5c911dc83865589967ba2a558a8f/backend/app/services/url_normalize.py#L25",
        dialect: "python",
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
        index: 15312usize,
        id: "8e2df902381e1915",
        pattern: "^(www\\.)?instagram\\.com$",
        engine: "Python re",
        url: "https://github.com/falexsun/PRIZMA/blob/dbf693cbc51b5c911dc83865589967ba2a558a8f/backend/app/services/url_normalize.py#L24",
        dialect: "python",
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
        index: 15306usize,
        id: "971b05e78114d8d5",
        pattern: "^(www\\.)?telegram\\.me$",
        engine: "Python re",
        url: "https://github.com/falexsun/PRIZMA/blob/dbf693cbc51b5c911dc83865589967ba2a558a8f/backend/app/services/url_normalize.py#L15",
        dialect: "python",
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
        index: 15305usize,
        id: "b624184787bd54f4",
        pattern: "^(www\\.)?t\\.me$",
        engine: "Python re",
        url: "https://github.com/falexsun/PRIZMA/blob/dbf693cbc51b5c911dc83865589967ba2a558a8f/backend/app/services/url_normalize.py#L14",
        dialect: "python",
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
        index: 15304usize,
        id: "d4521ed34a8dcd5f",
        pattern: "^(www\\.)?vkvideo\\.ru$",
        engine: "Python re",
        url: "https://github.com/falexsun/PRIZMA/blob/dbf693cbc51b5c911dc83865589967ba2a558a8f/backend/app/services/url_normalize.py#L13",
        dialect: "python",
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
        index: 15314usize,
        id: "e1d566a24c6d0ed7",
        pattern: "^(www\\.)?max\\.ru$",
        engine: "Python re",
        url: "https://github.com/falexsun/PRIZMA/blob/dbf693cbc51b5c911dc83865589967ba2a558a8f/backend/app/services/url_normalize.py#L26",
        dialect: "python",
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
        index: 15308usize,
        id: "fe6cb2ac54c62faf",
        pattern: "^(www\\.)?tiktok\\.com$",
        engine: "Python re",
        url: "https://github.com/falexsun/PRIZMA/blob/dbf693cbc51b5c911dc83865589967ba2a558a8f/backend/app/services/url_normalize.py#L20",
        dialect: "python",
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
        index: 10806usize,
        id: "b0f3fec1220fba3b",
        pattern: "^N?VARCHAR2",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/db/backends/oracle/schema.py#L133",
        dialect: "python",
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
        index: 15536usize,
        id: "7140db299592fe97",
        pattern: "^egg=([-A-Za-z0-9_.+!]+)$",
        engine: "Python re",
        url: "https://github.com/qaisamro/Project2TempMon/blob/b73948b7c6353477bc530dcb938709fa0716e125/.local/share/virtualenv/wheel/3.10/image/1/CopyPipInstall/setuptools-59.6.0-py3-none-any/setuptools/package_index.py#L33",
        dialect: "python",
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
    fn setup_native_d12920c88b64b5c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D12920C88B64B5C7,
        GROUP_NAME,
        "count_python_a_z0_9_d12920c88b64b5c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d12920c88b64b5c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d12920c88b64b5c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d12920c88b64b5c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d12920c88b64b5c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d12920c88b64b5c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d12920c88b64b5c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d12920c88b64b5c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d12920c88b64b5c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_d12920c88b64b5c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d12920c88b64b5c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_d12920c88b64b5c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d12920c88b64b5c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d12920c88b64b5c7)]
    fn native_d12920c88b64b5c7(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d12920c88b64b5c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d12920c88b64b5c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D12920C88B64B5C7,
        GROUP_NAME,
        "count_rust_a_z0_9_d12920c88b64b5c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d12920c88b64b5c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d12920c88b64b5c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d12920c88b64b5c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d12920c88b64b5c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d12920c88b64b5c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d12920c88b64b5c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d12920c88b64b5c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d12920c88b64b5c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d12920c88b64b5c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d12920c88b64b5c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d12920c88b64b5c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d12920c88b64b5c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d12920c88b64b5c7)]
    fn rust_d12920c88b64b5c7(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d12920c88b64b5c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d12920c88b64b5c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D12920C88B64B5C7,
        GROUP_NAME,
        "count_rust_a_z0_9_d12920c88b64b5c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d12920c88b64b5c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d12920c88b64b5c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d12920c88b64b5c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d12920c88b64b5c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d12920c88b64b5c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d12920c88b64b5c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d12920c88b64b5c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d12920c88b64b5c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d12920c88b64b5c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d12920c88b64b5c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d12920c88b64b5c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d12920c88b64b5c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d12920c88b64b5c7)]
    fn reference_d12920c88b64b5c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d12920c88b64b5c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_797e38a08c3376d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_797E38A08C3376D8,
        GROUP_NAME,
        "count_python_a_z_a_za_797e38a08c3376d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_797e38a08c3376d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_797e38a08c3376d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_797e38a08c3376d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_797e38a08c3376d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_797e38a08c3376d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_797e38a08c3376d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_797e38a08c3376d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_797e38a08c3376d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_797e38a08c3376d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_797e38a08c3376d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_797e38a08c3376d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_797e38a08c3376d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_797e38a08c3376d8)]
    fn native_797e38a08c3376d8(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_797e38a08c3376d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_797e38a08c3376d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_797E38A08C3376D8,
        GROUP_NAME,
        "count_rust_a_z_a_za_797e38a08c3376d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_797e38a08c3376d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_797e38a08c3376d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_797e38a08c3376d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_797e38a08c3376d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_797e38a08c3376d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_797e38a08c3376d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_797e38a08c3376d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_797e38a08c3376d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_797e38a08c3376d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_797e38a08c3376d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_797e38a08c3376d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_797e38a08c3376d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_797e38a08c3376d8)]
    fn rust_797e38a08c3376d8(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_797e38a08c3376d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_797e38a08c3376d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_797E38A08C3376D8,
        GROUP_NAME,
        "count_rust_a_z_a_za_797e38a08c3376d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_797e38a08c3376d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_797e38a08c3376d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_797e38a08c3376d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_797e38a08c3376d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_797e38a08c3376d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_797e38a08c3376d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_797e38a08c3376d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_797e38a08c3376d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_797e38a08c3376d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_797e38a08c3376d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_797e38a08c3376d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_797e38a08c3376d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_797e38a08c3376d8)]
    fn reference_797e38a08c3376d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_797e38a08c3376d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d75d889bb9d8f0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D75D889BB9D8F0D,
        GROUP_NAME,
        "count_python_a_za_z0_9_1d75d889bb9d8f0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d75d889bb9d8f0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d75d889bb9d8f0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d75d889bb9d8f0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d75d889bb9d8f0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d75d889bb9d8f0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d75d889bb9d8f0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d75d889bb9d8f0d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d75d889bb9d8f0d)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d75d889bb9d8f0d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d75d889bb9d8f0d)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d75d889bb9d8f0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d75d889bb9d8f0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d75d889bb9d8f0d)]
    fn native_1d75d889bb9d8f0d(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d75d889bb9d8f0d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d75d889bb9d8f0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D75D889BB9D8F0D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1d75d889bb9d8f0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d75d889bb9d8f0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d75d889bb9d8f0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d75d889bb9d8f0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d75d889bb9d8f0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d75d889bb9d8f0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d75d889bb9d8f0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d75d889bb9d8f0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d75d889bb9d8f0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d75d889bb9d8f0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d75d889bb9d8f0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d75d889bb9d8f0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d75d889bb9d8f0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d75d889bb9d8f0d)]
    fn rust_1d75d889bb9d8f0d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d75d889bb9d8f0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d75d889bb9d8f0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D75D889BB9D8F0D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1d75d889bb9d8f0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d75d889bb9d8f0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d75d889bb9d8f0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d75d889bb9d8f0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d75d889bb9d8f0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d75d889bb9d8f0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d75d889bb9d8f0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d75d889bb9d8f0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d75d889bb9d8f0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d75d889bb9d8f0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d75d889bb9d8f0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d75d889bb9d8f0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d75d889bb9d8f0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d75d889bb9d8f0d)]
    fn reference_1d75d889bb9d8f0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d75d889bb9d8f0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4bfa873713507279(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BFA873713507279,
        GROUP_NAME,
        "count_python_a_za_z0_9_4bfa873713507279"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4bfa873713507279)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4bfa873713507279)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4bfa873713507279)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4bfa873713507279)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4bfa873713507279)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4bfa873713507279)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4bfa873713507279)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4bfa873713507279)]
    #[bench::space_run(args = (8usize), setup = setup_native_4bfa873713507279)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4bfa873713507279)]
    #[bench::alternating(args = (10usize), setup = setup_native_4bfa873713507279)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4bfa873713507279)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4bfa873713507279)]
    fn native_4bfa873713507279(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4bfa873713507279"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bfa873713507279(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BFA873713507279,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4bfa873713507279"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bfa873713507279)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bfa873713507279)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bfa873713507279)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bfa873713507279)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bfa873713507279)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bfa873713507279)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bfa873713507279)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bfa873713507279)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bfa873713507279)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bfa873713507279)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bfa873713507279)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bfa873713507279)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bfa873713507279)]
    fn rust_4bfa873713507279(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bfa873713507279"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bfa873713507279(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BFA873713507279,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4bfa873713507279"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bfa873713507279)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bfa873713507279)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bfa873713507279)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bfa873713507279)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bfa873713507279)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bfa873713507279)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bfa873713507279)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bfa873713507279)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bfa873713507279)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bfa873713507279)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bfa873713507279)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bfa873713507279)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bfa873713507279)]
    fn reference_4bfa873713507279(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bfa873713507279"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a85f06ab3bc28dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A85F06AB3BC28DD,
        GROUP_NAME,
        "count_python_0_9_0_9_4a85f06ab3bc28dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a85f06ab3bc28dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a85f06ab3bc28dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a85f06ab3bc28dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a85f06ab3bc28dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a85f06ab3bc28dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a85f06ab3bc28dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a85f06ab3bc28dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a85f06ab3bc28dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a85f06ab3bc28dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a85f06ab3bc28dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a85f06ab3bc28dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a85f06ab3bc28dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a85f06ab3bc28dd)]
    fn native_4a85f06ab3bc28dd(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a85f06ab3bc28dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a85f06ab3bc28dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A85F06AB3BC28DD,
        GROUP_NAME,
        "count_rust_0_9_0_9_4a85f06ab3bc28dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a85f06ab3bc28dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a85f06ab3bc28dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a85f06ab3bc28dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a85f06ab3bc28dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a85f06ab3bc28dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a85f06ab3bc28dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a85f06ab3bc28dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a85f06ab3bc28dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a85f06ab3bc28dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a85f06ab3bc28dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a85f06ab3bc28dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a85f06ab3bc28dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a85f06ab3bc28dd)]
    fn rust_4a85f06ab3bc28dd(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a85f06ab3bc28dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a85f06ab3bc28dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A85F06AB3BC28DD,
        GROUP_NAME,
        "count_rust_0_9_0_9_4a85f06ab3bc28dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a85f06ab3bc28dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a85f06ab3bc28dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a85f06ab3bc28dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a85f06ab3bc28dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a85f06ab3bc28dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a85f06ab3bc28dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a85f06ab3bc28dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a85f06ab3bc28dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a85f06ab3bc28dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a85f06ab3bc28dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a85f06ab3bc28dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a85f06ab3bc28dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a85f06ab3bc28dd)]
    fn reference_4a85f06ab3bc28dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a85f06ab3bc28dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1fa9557ae1cf55d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1FA9557AE1CF55D,
        GROUP_NAME,
        "count_python_a_za_z0_9_f1fa9557ae1cf55d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1fa9557ae1cf55d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1fa9557ae1cf55d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1fa9557ae1cf55d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1fa9557ae1cf55d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1fa9557ae1cf55d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1fa9557ae1cf55d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1fa9557ae1cf55d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1fa9557ae1cf55d)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1fa9557ae1cf55d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1fa9557ae1cf55d)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1fa9557ae1cf55d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1fa9557ae1cf55d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1fa9557ae1cf55d)]
    fn native_f1fa9557ae1cf55d(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1fa9557ae1cf55d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f1fa9557ae1cf55d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F1FA9557AE1CF55D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f1fa9557ae1cf55d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f1fa9557ae1cf55d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f1fa9557ae1cf55d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f1fa9557ae1cf55d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f1fa9557ae1cf55d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f1fa9557ae1cf55d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f1fa9557ae1cf55d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f1fa9557ae1cf55d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f1fa9557ae1cf55d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f1fa9557ae1cf55d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f1fa9557ae1cf55d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f1fa9557ae1cf55d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f1fa9557ae1cf55d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f1fa9557ae1cf55d)]
    fn rust_f1fa9557ae1cf55d(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f1fa9557ae1cf55d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1fa9557ae1cf55d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1FA9557AE1CF55D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f1fa9557ae1cf55d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1fa9557ae1cf55d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1fa9557ae1cf55d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1fa9557ae1cf55d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1fa9557ae1cf55d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1fa9557ae1cf55d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1fa9557ae1cf55d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1fa9557ae1cf55d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1fa9557ae1cf55d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1fa9557ae1cf55d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1fa9557ae1cf55d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1fa9557ae1cf55d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1fa9557ae1cf55d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1fa9557ae1cf55d)]
    fn reference_f1fa9557ae1cf55d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1fa9557ae1cf55d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0609eb9be70669a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0609EB9BE70669A0,
        GROUP_NAME,
        "count_python_a_za_z0_9_0609eb9be70669a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0609eb9be70669a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0609eb9be70669a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0609eb9be70669a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0609eb9be70669a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0609eb9be70669a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0609eb9be70669a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0609eb9be70669a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0609eb9be70669a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_0609eb9be70669a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0609eb9be70669a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_0609eb9be70669a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0609eb9be70669a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0609eb9be70669a0)]
    fn native_0609eb9be70669a0(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0609eb9be70669a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0609eb9be70669a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0609EB9BE70669A0,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0609eb9be70669a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0609eb9be70669a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0609eb9be70669a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0609eb9be70669a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0609eb9be70669a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0609eb9be70669a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0609eb9be70669a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0609eb9be70669a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0609eb9be70669a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0609eb9be70669a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0609eb9be70669a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0609eb9be70669a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0609eb9be70669a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0609eb9be70669a0)]
    fn rust_0609eb9be70669a0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0609eb9be70669a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0609eb9be70669a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0609EB9BE70669A0,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0609eb9be70669a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0609eb9be70669a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0609eb9be70669a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0609eb9be70669a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0609eb9be70669a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0609eb9be70669a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0609eb9be70669a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0609eb9be70669a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0609eb9be70669a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0609eb9be70669a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0609eb9be70669a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0609eb9be70669a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0609eb9be70669a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0609eb9be70669a0)]
    fn reference_0609eb9be70669a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0609eb9be70669a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22d754429adcfcf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22D754429ADCFCF9,
        GROUP_NAME,
        "count_python_a_za_z0_9_22d754429adcfcf9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22d754429adcfcf9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22d754429adcfcf9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22d754429adcfcf9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22d754429adcfcf9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22d754429adcfcf9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22d754429adcfcf9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22d754429adcfcf9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22d754429adcfcf9)]
    #[bench::space_run(args = (8usize), setup = setup_native_22d754429adcfcf9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22d754429adcfcf9)]
    #[bench::alternating(args = (10usize), setup = setup_native_22d754429adcfcf9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22d754429adcfcf9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22d754429adcfcf9)]
    fn native_22d754429adcfcf9(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22d754429adcfcf9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22d754429adcfcf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22D754429ADCFCF9,
        GROUP_NAME,
        "count_rust_a_za_z0_9_22d754429adcfcf9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22d754429adcfcf9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22d754429adcfcf9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22d754429adcfcf9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22d754429adcfcf9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22d754429adcfcf9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22d754429adcfcf9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22d754429adcfcf9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22d754429adcfcf9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22d754429adcfcf9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22d754429adcfcf9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22d754429adcfcf9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22d754429adcfcf9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22d754429adcfcf9)]
    fn rust_22d754429adcfcf9(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22d754429adcfcf9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22d754429adcfcf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22D754429ADCFCF9,
        GROUP_NAME,
        "count_rust_a_za_z0_9_22d754429adcfcf9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22d754429adcfcf9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22d754429adcfcf9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22d754429adcfcf9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22d754429adcfcf9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22d754429adcfcf9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22d754429adcfcf9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22d754429adcfcf9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22d754429adcfcf9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22d754429adcfcf9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22d754429adcfcf9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22d754429adcfcf9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22d754429adcfcf9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22d754429adcfcf9)]
    fn reference_22d754429adcfcf9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22d754429adcfcf9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32e768a200d2e434(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32E768A200D2E434,
        GROUP_NAME,
        "count_python_1_9a_hj_np_32e768a200d2e434"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32e768a200d2e434)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32e768a200d2e434)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32e768a200d2e434)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32e768a200d2e434)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32e768a200d2e434)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32e768a200d2e434)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32e768a200d2e434)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32e768a200d2e434)]
    #[bench::space_run(args = (8usize), setup = setup_native_32e768a200d2e434)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32e768a200d2e434)]
    #[bench::alternating(args = (10usize), setup = setup_native_32e768a200d2e434)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32e768a200d2e434)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32e768a200d2e434)]
    fn native_32e768a200d2e434(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32e768a200d2e434"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32e768a200d2e434(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32E768A200D2E434,
        GROUP_NAME,
        "count_rust_1_9a_hj_np_32e768a200d2e434"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32e768a200d2e434)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32e768a200d2e434)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32e768a200d2e434)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32e768a200d2e434)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32e768a200d2e434)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32e768a200d2e434)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32e768a200d2e434)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32e768a200d2e434)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32e768a200d2e434)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32e768a200d2e434)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32e768a200d2e434)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32e768a200d2e434)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32e768a200d2e434)]
    fn rust_32e768a200d2e434(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32e768a200d2e434"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32e768a200d2e434(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32E768A200D2E434,
        GROUP_NAME,
        "count_rust_1_9a_hj_np_32e768a200d2e434"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32e768a200d2e434)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32e768a200d2e434)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32e768a200d2e434)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32e768a200d2e434)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32e768a200d2e434)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32e768a200d2e434)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32e768a200d2e434)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32e768a200d2e434)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32e768a200d2e434)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32e768a200d2e434)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32e768a200d2e434)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32e768a200d2e434)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32e768a200d2e434)]
    fn reference_32e768a200d2e434(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32e768a200d2e434"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38fa6fb0f2bff566(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38FA6FB0F2BFF566,
        GROUP_NAME,
        "count_python_a_za_z0_9_38fa6fb0f2bff566"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38fa6fb0f2bff566)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38fa6fb0f2bff566)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38fa6fb0f2bff566)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38fa6fb0f2bff566)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38fa6fb0f2bff566)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38fa6fb0f2bff566)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38fa6fb0f2bff566)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38fa6fb0f2bff566)]
    #[bench::space_run(args = (8usize), setup = setup_native_38fa6fb0f2bff566)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38fa6fb0f2bff566)]
    #[bench::alternating(args = (10usize), setup = setup_native_38fa6fb0f2bff566)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38fa6fb0f2bff566)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38fa6fb0f2bff566)]
    fn native_38fa6fb0f2bff566(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38fa6fb0f2bff566"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38fa6fb0f2bff566(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38FA6FB0F2BFF566,
        GROUP_NAME,
        "count_rust_a_za_z0_9_38fa6fb0f2bff566"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38fa6fb0f2bff566)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38fa6fb0f2bff566)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38fa6fb0f2bff566)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38fa6fb0f2bff566)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38fa6fb0f2bff566)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38fa6fb0f2bff566)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38fa6fb0f2bff566)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38fa6fb0f2bff566)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38fa6fb0f2bff566)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38fa6fb0f2bff566)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38fa6fb0f2bff566)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38fa6fb0f2bff566)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38fa6fb0f2bff566)]
    fn rust_38fa6fb0f2bff566(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38fa6fb0f2bff566"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38fa6fb0f2bff566(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38FA6FB0F2BFF566,
        GROUP_NAME,
        "count_rust_a_za_z0_9_38fa6fb0f2bff566"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38fa6fb0f2bff566)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38fa6fb0f2bff566)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38fa6fb0f2bff566)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38fa6fb0f2bff566)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38fa6fb0f2bff566)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38fa6fb0f2bff566)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38fa6fb0f2bff566)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38fa6fb0f2bff566)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38fa6fb0f2bff566)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38fa6fb0f2bff566)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38fa6fb0f2bff566)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38fa6fb0f2bff566)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38fa6fb0f2bff566)]
    fn reference_38fa6fb0f2bff566(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38fa6fb0f2bff566"
        );
        std::hint::black_box(result)
    }
    fn setup_native_622324125a91a391(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_622324125A91A391,
        GROUP_NAME,
        "count_python_a_za_z0_9_622324125a91a391"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_622324125a91a391)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_622324125a91a391)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_622324125a91a391)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_622324125a91a391)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_622324125a91a391)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_622324125a91a391)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_622324125a91a391)]
    #[bench::zero_run(args = (7usize), setup = setup_native_622324125a91a391)]
    #[bench::space_run(args = (8usize), setup = setup_native_622324125a91a391)]
    #[bench::newline_run(args = (9usize), setup = setup_native_622324125a91a391)]
    #[bench::alternating(args = (10usize), setup = setup_native_622324125a91a391)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_622324125a91a391)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_622324125a91a391)]
    fn native_622324125a91a391(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_622324125a91a391"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_622324125a91a391(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_622324125A91A391,
        GROUP_NAME,
        "count_rust_a_za_z0_9_622324125a91a391"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_622324125a91a391)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_622324125a91a391)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_622324125a91a391)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_622324125a91a391)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_622324125a91a391)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_622324125a91a391)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_622324125a91a391)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_622324125a91a391)]
    #[bench::space_run(args = (8usize), setup = setup_rust_622324125a91a391)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_622324125a91a391)]
    #[bench::alternating(args = (10usize), setup = setup_rust_622324125a91a391)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_622324125a91a391)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_622324125a91a391)]
    fn rust_622324125a91a391(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_622324125a91a391"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_622324125a91a391(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_622324125A91A391,
        GROUP_NAME,
        "count_rust_a_za_z0_9_622324125a91a391"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_622324125a91a391)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_622324125a91a391)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_622324125a91a391)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_622324125a91a391)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_622324125a91a391)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_622324125a91a391)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_622324125a91a391)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_622324125a91a391)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_622324125a91a391)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_622324125a91a391)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_622324125a91a391)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_622324125a91a391)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_622324125a91a391)]
    fn reference_622324125a91a391(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_622324125a91a391"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62cf8f2332eb8c1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62CF8F2332EB8C1F,
        GROUP_NAME,
        "count_python_0_9a_f_64_62cf8f2332eb8c1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62cf8f2332eb8c1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62cf8f2332eb8c1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62cf8f2332eb8c1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62cf8f2332eb8c1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62cf8f2332eb8c1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62cf8f2332eb8c1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62cf8f2332eb8c1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62cf8f2332eb8c1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_62cf8f2332eb8c1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62cf8f2332eb8c1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_62cf8f2332eb8c1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62cf8f2332eb8c1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62cf8f2332eb8c1f)]
    fn native_62cf8f2332eb8c1f(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62cf8f2332eb8c1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62cf8f2332eb8c1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62CF8F2332EB8C1F,
        GROUP_NAME,
        "count_rust_0_9a_f_64_62cf8f2332eb8c1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62cf8f2332eb8c1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62cf8f2332eb8c1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62cf8f2332eb8c1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62cf8f2332eb8c1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62cf8f2332eb8c1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62cf8f2332eb8c1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62cf8f2332eb8c1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62cf8f2332eb8c1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62cf8f2332eb8c1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62cf8f2332eb8c1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62cf8f2332eb8c1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62cf8f2332eb8c1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62cf8f2332eb8c1f)]
    fn rust_62cf8f2332eb8c1f(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62cf8f2332eb8c1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62cf8f2332eb8c1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62CF8F2332EB8C1F,
        GROUP_NAME,
        "count_rust_0_9a_f_64_62cf8f2332eb8c1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62cf8f2332eb8c1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62cf8f2332eb8c1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62cf8f2332eb8c1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62cf8f2332eb8c1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62cf8f2332eb8c1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62cf8f2332eb8c1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62cf8f2332eb8c1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62cf8f2332eb8c1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62cf8f2332eb8c1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62cf8f2332eb8c1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62cf8f2332eb8c1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62cf8f2332eb8c1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62cf8f2332eb8c1f)]
    fn reference_62cf8f2332eb8c1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62cf8f2332eb8c1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_659b0cc90f346038(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_659B0CC90F346038,
        GROUP_NAME,
        "count_python_0_9a_fa_f_659b0cc90f346038"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_659b0cc90f346038)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_659b0cc90f346038)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_659b0cc90f346038)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_659b0cc90f346038)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_659b0cc90f346038)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_659b0cc90f346038)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_659b0cc90f346038)]
    #[bench::zero_run(args = (7usize), setup = setup_native_659b0cc90f346038)]
    #[bench::space_run(args = (8usize), setup = setup_native_659b0cc90f346038)]
    #[bench::newline_run(args = (9usize), setup = setup_native_659b0cc90f346038)]
    #[bench::alternating(args = (10usize), setup = setup_native_659b0cc90f346038)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_659b0cc90f346038)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_659b0cc90f346038)]
    fn native_659b0cc90f346038(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_659b0cc90f346038"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_659b0cc90f346038(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_659B0CC90F346038,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_659b0cc90f346038"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_659b0cc90f346038)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_659b0cc90f346038)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_659b0cc90f346038)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_659b0cc90f346038)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_659b0cc90f346038)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_659b0cc90f346038)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_659b0cc90f346038)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_659b0cc90f346038)]
    #[bench::space_run(args = (8usize), setup = setup_rust_659b0cc90f346038)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_659b0cc90f346038)]
    #[bench::alternating(args = (10usize), setup = setup_rust_659b0cc90f346038)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_659b0cc90f346038)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_659b0cc90f346038)]
    fn rust_659b0cc90f346038(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_659b0cc90f346038"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_659b0cc90f346038(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_659B0CC90F346038,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_659b0cc90f346038"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_659b0cc90f346038)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_659b0cc90f346038)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_659b0cc90f346038)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_659b0cc90f346038)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_659b0cc90f346038)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_659b0cc90f346038)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_659b0cc90f346038)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_659b0cc90f346038)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_659b0cc90f346038)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_659b0cc90f346038)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_659b0cc90f346038)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_659b0cc90f346038)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_659b0cc90f346038)]
    fn reference_659b0cc90f346038(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_659b0cc90f346038"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78ba419fd74a712d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78BA419FD74A712D,
        GROUP_NAME,
        "count_python_a_fa_f0_9_78ba419fd74a712d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78ba419fd74a712d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78ba419fd74a712d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78ba419fd74a712d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78ba419fd74a712d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78ba419fd74a712d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78ba419fd74a712d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78ba419fd74a712d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78ba419fd74a712d)]
    #[bench::space_run(args = (8usize), setup = setup_native_78ba419fd74a712d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78ba419fd74a712d)]
    #[bench::alternating(args = (10usize), setup = setup_native_78ba419fd74a712d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78ba419fd74a712d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78ba419fd74a712d)]
    fn native_78ba419fd74a712d(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78ba419fd74a712d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78ba419fd74a712d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78BA419FD74A712D,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_78ba419fd74a712d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78ba419fd74a712d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78ba419fd74a712d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78ba419fd74a712d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78ba419fd74a712d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78ba419fd74a712d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78ba419fd74a712d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78ba419fd74a712d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78ba419fd74a712d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78ba419fd74a712d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78ba419fd74a712d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78ba419fd74a712d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78ba419fd74a712d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78ba419fd74a712d)]
    fn rust_78ba419fd74a712d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78ba419fd74a712d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78ba419fd74a712d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78BA419FD74A712D,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_78ba419fd74a712d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78ba419fd74a712d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78ba419fd74a712d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78ba419fd74a712d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78ba419fd74a712d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78ba419fd74a712d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78ba419fd74a712d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78ba419fd74a712d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78ba419fd74a712d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78ba419fd74a712d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78ba419fd74a712d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78ba419fd74a712d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78ba419fd74a712d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78ba419fd74a712d)]
    fn reference_78ba419fd74a712d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78ba419fd74a712d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8ef3ebfa15c8e70c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8EF3EBFA15C8E70C,
        GROUP_NAME,
        "count_python_a_za_z0_9_8ef3ebfa15c8e70c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8ef3ebfa15c8e70c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8ef3ebfa15c8e70c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8ef3ebfa15c8e70c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8ef3ebfa15c8e70c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8ef3ebfa15c8e70c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8ef3ebfa15c8e70c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8ef3ebfa15c8e70c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8ef3ebfa15c8e70c)]
    #[bench::space_run(args = (8usize), setup = setup_native_8ef3ebfa15c8e70c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8ef3ebfa15c8e70c)]
    #[bench::alternating(args = (10usize), setup = setup_native_8ef3ebfa15c8e70c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8ef3ebfa15c8e70c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8ef3ebfa15c8e70c)]
    fn native_8ef3ebfa15c8e70c(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8ef3ebfa15c8e70c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ef3ebfa15c8e70c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8EF3EBFA15C8E70C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8ef3ebfa15c8e70c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8ef3ebfa15c8e70c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ef3ebfa15c8e70c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ef3ebfa15c8e70c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ef3ebfa15c8e70c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ef3ebfa15c8e70c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ef3ebfa15c8e70c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ef3ebfa15c8e70c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ef3ebfa15c8e70c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ef3ebfa15c8e70c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ef3ebfa15c8e70c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ef3ebfa15c8e70c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ef3ebfa15c8e70c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ef3ebfa15c8e70c)]
    fn rust_8ef3ebfa15c8e70c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ef3ebfa15c8e70c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ef3ebfa15c8e70c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8EF3EBFA15C8E70C,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8ef3ebfa15c8e70c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ef3ebfa15c8e70c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ef3ebfa15c8e70c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ef3ebfa15c8e70c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ef3ebfa15c8e70c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ef3ebfa15c8e70c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ef3ebfa15c8e70c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ef3ebfa15c8e70c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ef3ebfa15c8e70c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ef3ebfa15c8e70c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ef3ebfa15c8e70c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ef3ebfa15c8e70c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ef3ebfa15c8e70c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ef3ebfa15c8e70c)]
    fn reference_8ef3ebfa15c8e70c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ef3ebfa15c8e70c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9321cbfa264901c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9321CBFA264901C4,
        GROUP_NAME,
        "count_python_a_za_z0_9_9321cbfa264901c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9321cbfa264901c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9321cbfa264901c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9321cbfa264901c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9321cbfa264901c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9321cbfa264901c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9321cbfa264901c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9321cbfa264901c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9321cbfa264901c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_9321cbfa264901c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9321cbfa264901c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_9321cbfa264901c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9321cbfa264901c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9321cbfa264901c4)]
    fn native_9321cbfa264901c4(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9321cbfa264901c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9321cbfa264901c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9321CBFA264901C4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9321cbfa264901c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9321cbfa264901c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9321cbfa264901c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9321cbfa264901c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9321cbfa264901c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9321cbfa264901c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9321cbfa264901c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9321cbfa264901c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9321cbfa264901c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9321cbfa264901c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9321cbfa264901c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9321cbfa264901c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9321cbfa264901c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9321cbfa264901c4)]
    fn rust_9321cbfa264901c4(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9321cbfa264901c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9321cbfa264901c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9321CBFA264901C4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9321cbfa264901c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9321cbfa264901c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9321cbfa264901c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9321cbfa264901c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9321cbfa264901c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9321cbfa264901c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9321cbfa264901c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9321cbfa264901c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9321cbfa264901c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9321cbfa264901c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9321cbfa264901c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9321cbfa264901c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9321cbfa264901c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9321cbfa264901c4)]
    fn reference_9321cbfa264901c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9321cbfa264901c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c4f0b5a126b05b86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C4F0B5A126B05B86,
        GROUP_NAME,
        "count_python_a_za_z0_9_c4f0b5a126b05b86"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c4f0b5a126b05b86)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c4f0b5a126b05b86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c4f0b5a126b05b86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c4f0b5a126b05b86)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c4f0b5a126b05b86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c4f0b5a126b05b86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c4f0b5a126b05b86)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c4f0b5a126b05b86)]
    #[bench::space_run(args = (8usize), setup = setup_native_c4f0b5a126b05b86)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c4f0b5a126b05b86)]
    #[bench::alternating(args = (10usize), setup = setup_native_c4f0b5a126b05b86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c4f0b5a126b05b86)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c4f0b5a126b05b86)]
    fn native_c4f0b5a126b05b86(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c4f0b5a126b05b86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4f0b5a126b05b86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4F0B5A126B05B86,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c4f0b5a126b05b86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4f0b5a126b05b86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4f0b5a126b05b86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4f0b5a126b05b86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4f0b5a126b05b86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4f0b5a126b05b86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4f0b5a126b05b86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4f0b5a126b05b86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4f0b5a126b05b86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4f0b5a126b05b86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4f0b5a126b05b86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4f0b5a126b05b86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4f0b5a126b05b86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4f0b5a126b05b86)]
    fn rust_c4f0b5a126b05b86(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4f0b5a126b05b86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4f0b5a126b05b86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4F0B5A126B05B86,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c4f0b5a126b05b86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4f0b5a126b05b86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4f0b5a126b05b86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4f0b5a126b05b86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4f0b5a126b05b86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4f0b5a126b05b86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4f0b5a126b05b86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4f0b5a126b05b86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4f0b5a126b05b86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4f0b5a126b05b86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4f0b5a126b05b86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4f0b5a126b05b86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4f0b5a126b05b86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4f0b5a126b05b86)]
    fn reference_c4f0b5a126b05b86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4f0b5a126b05b86"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d770b4d6f006446(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2D770B4D6F006446,
        GROUP_NAME,
        "count_python_0_9_8_0_2d770b4d6f006446"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2d770b4d6f006446)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d770b4d6f006446)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d770b4d6f006446)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d770b4d6f006446)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d770b4d6f006446)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d770b4d6f006446)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d770b4d6f006446)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d770b4d6f006446)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d770b4d6f006446)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d770b4d6f006446)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d770b4d6f006446)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d770b4d6f006446)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d770b4d6f006446)]
    fn native_2d770b4d6f006446(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d770b4d6f006446"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d770b4d6f006446(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D770B4D6F006446,
        GROUP_NAME,
        "count_rust_0_9_8_0_2d770b4d6f006446"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d770b4d6f006446)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d770b4d6f006446)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d770b4d6f006446)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d770b4d6f006446)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d770b4d6f006446)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d770b4d6f006446)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d770b4d6f006446)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d770b4d6f006446)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d770b4d6f006446)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d770b4d6f006446)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d770b4d6f006446)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d770b4d6f006446)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d770b4d6f006446)]
    fn rust_2d770b4d6f006446(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d770b4d6f006446"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d770b4d6f006446(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D770B4D6F006446,
        GROUP_NAME,
        "count_rust_0_9_8_0_2d770b4d6f006446"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d770b4d6f006446)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d770b4d6f006446)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d770b4d6f006446)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d770b4d6f006446)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d770b4d6f006446)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d770b4d6f006446)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d770b4d6f006446)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d770b4d6f006446)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d770b4d6f006446)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d770b4d6f006446)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d770b4d6f006446)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d770b4d6f006446)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d770b4d6f006446)]
    fn reference_2d770b4d6f006446(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d770b4d6f006446"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_565b9c313d2d4bad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_565B9C313D2D4BAD, GROUP_NAME, "count_rust_1_2_565b9c313d2d4bad")]
    #[bench::empty(args = (0usize), setup = setup_rust_565b9c313d2d4bad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_565b9c313d2d4bad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_565b9c313d2d4bad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_565b9c313d2d4bad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_565b9c313d2d4bad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_565b9c313d2d4bad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_565b9c313d2d4bad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_565b9c313d2d4bad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_565b9c313d2d4bad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_565b9c313d2d4bad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_565b9c313d2d4bad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_565b9c313d2d4bad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_565b9c313d2d4bad)]
    fn rust_565b9c313d2d4bad(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_565b9c313d2d4bad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_565b9c313d2d4bad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_565B9C313D2D4BAD,
        GROUP_NAME,
        "count_rust_1_2_565b9c313d2d4bad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_565b9c313d2d4bad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_565b9c313d2d4bad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_565b9c313d2d4bad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_565b9c313d2d4bad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_565b9c313d2d4bad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_565b9c313d2d4bad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_565b9c313d2d4bad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_565b9c313d2d4bad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_565b9c313d2d4bad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_565b9c313d2d4bad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_565b9c313d2d4bad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_565b9c313d2d4bad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_565b9c313d2d4bad)]
    fn reference_565b9c313d2d4bad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_565b9c313d2d4bad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7bd82d006beede3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BD82D006BEEDE3D,
        GROUP_NAME,
        "count_python_i_rubf_7bd82d006beede3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bd82d006beede3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bd82d006beede3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bd82d006beede3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bd82d006beede3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bd82d006beede3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bd82d006beede3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bd82d006beede3d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bd82d006beede3d)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bd82d006beede3d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bd82d006beede3d)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bd82d006beede3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bd82d006beede3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bd82d006beede3d)]
    fn native_7bd82d006beede3d(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bd82d006beede3d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bd82d006beede3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BD82D006BEEDE3D,
        GROUP_NAME,
        "count_rust_i_rubf_7bd82d006beede3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bd82d006beede3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bd82d006beede3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bd82d006beede3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bd82d006beede3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bd82d006beede3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bd82d006beede3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bd82d006beede3d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bd82d006beede3d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bd82d006beede3d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bd82d006beede3d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bd82d006beede3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bd82d006beede3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bd82d006beede3d)]
    fn rust_7bd82d006beede3d(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bd82d006beede3d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bd82d006beede3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BD82D006BEEDE3D,
        GROUP_NAME,
        "count_rust_i_rubf_7bd82d006beede3d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bd82d006beede3d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bd82d006beede3d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bd82d006beede3d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bd82d006beede3d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bd82d006beede3d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bd82d006beede3d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bd82d006beede3d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bd82d006beede3d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bd82d006beede3d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bd82d006beede3d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bd82d006beede3d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bd82d006beede3d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bd82d006beede3d)]
    fn reference_7bd82d006beede3d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bd82d006beede3d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7d4c89326570d99a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7D4C89326570D99A,
        GROUP_NAME,
        "count_python_a_za_z0_9_7d4c89326570d99a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7d4c89326570d99a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7d4c89326570d99a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7d4c89326570d99a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7d4c89326570d99a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7d4c89326570d99a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7d4c89326570d99a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7d4c89326570d99a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7d4c89326570d99a)]
    #[bench::space_run(args = (8usize), setup = setup_native_7d4c89326570d99a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7d4c89326570d99a)]
    #[bench::alternating(args = (10usize), setup = setup_native_7d4c89326570d99a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7d4c89326570d99a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7d4c89326570d99a)]
    fn native_7d4c89326570d99a(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7d4c89326570d99a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d4c89326570d99a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D4C89326570D99A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7d4c89326570d99a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d4c89326570d99a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d4c89326570d99a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d4c89326570d99a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d4c89326570d99a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d4c89326570d99a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d4c89326570d99a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d4c89326570d99a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d4c89326570d99a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d4c89326570d99a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d4c89326570d99a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d4c89326570d99a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d4c89326570d99a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d4c89326570d99a)]
    fn rust_7d4c89326570d99a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d4c89326570d99a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d4c89326570d99a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D4C89326570D99A,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7d4c89326570d99a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d4c89326570d99a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d4c89326570d99a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d4c89326570d99a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d4c89326570d99a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d4c89326570d99a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d4c89326570d99a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d4c89326570d99a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d4c89326570d99a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d4c89326570d99a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d4c89326570d99a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d4c89326570d99a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d4c89326570d99a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d4c89326570d99a)]
    fn reference_7d4c89326570d99a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d4c89326570d99a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eccab24a76ab6230(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECCAB24A76AB6230,
        GROUP_NAME,
        "count_python_rwxxstugo_eccab24a76ab6230"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eccab24a76ab6230)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eccab24a76ab6230)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eccab24a76ab6230)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eccab24a76ab6230)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eccab24a76ab6230)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eccab24a76ab6230)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eccab24a76ab6230)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eccab24a76ab6230)]
    #[bench::space_run(args = (8usize), setup = setup_native_eccab24a76ab6230)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eccab24a76ab6230)]
    #[bench::alternating(args = (10usize), setup = setup_native_eccab24a76ab6230)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eccab24a76ab6230)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eccab24a76ab6230)]
    fn native_eccab24a76ab6230(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eccab24a76ab6230"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eccab24a76ab6230(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECCAB24A76AB6230,
        GROUP_NAME,
        "count_rust_rwxxstugo_eccab24a76ab6230"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eccab24a76ab6230)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eccab24a76ab6230)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eccab24a76ab6230)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eccab24a76ab6230)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eccab24a76ab6230)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eccab24a76ab6230)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eccab24a76ab6230)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eccab24a76ab6230)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eccab24a76ab6230)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eccab24a76ab6230)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eccab24a76ab6230)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eccab24a76ab6230)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eccab24a76ab6230)]
    fn rust_eccab24a76ab6230(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eccab24a76ab6230"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eccab24a76ab6230(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECCAB24A76AB6230,
        GROUP_NAME,
        "count_rust_rwxxstugo_eccab24a76ab6230"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eccab24a76ab6230)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eccab24a76ab6230)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eccab24a76ab6230)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eccab24a76ab6230)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eccab24a76ab6230)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eccab24a76ab6230)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eccab24a76ab6230)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eccab24a76ab6230)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eccab24a76ab6230)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eccab24a76ab6230)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eccab24a76ab6230)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eccab24a76ab6230)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eccab24a76ab6230)]
    fn reference_eccab24a76ab6230(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eccab24a76ab6230"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ae16ad224c40a7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6AE16AD224C40A7F, GROUP_NAME, "count_rust_t_n_6ae16ad224c40a7f")]
    #[bench::empty(args = (0usize), setup = setup_rust_6ae16ad224c40a7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ae16ad224c40a7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ae16ad224c40a7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ae16ad224c40a7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ae16ad224c40a7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ae16ad224c40a7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ae16ad224c40a7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ae16ad224c40a7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ae16ad224c40a7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ae16ad224c40a7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ae16ad224c40a7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ae16ad224c40a7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ae16ad224c40a7f)]
    fn rust_6ae16ad224c40a7f(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ae16ad224c40a7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ae16ad224c40a7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6AE16AD224C40A7F,
        GROUP_NAME,
        "count_rust_t_n_6ae16ad224c40a7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ae16ad224c40a7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ae16ad224c40a7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ae16ad224c40a7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ae16ad224c40a7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ae16ad224c40a7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ae16ad224c40a7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ae16ad224c40a7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ae16ad224c40a7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ae16ad224c40a7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ae16ad224c40a7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ae16ad224c40a7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ae16ad224c40a7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ae16ad224c40a7f)]
    fn reference_6ae16ad224c40a7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ae16ad224c40a7f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_369a56d6118a22e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_369A56D6118A22E2,
        GROUP_NAME,
        "count_python_www_dzen_ru_369a56d6118a22e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_369a56d6118a22e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_369a56d6118a22e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_369a56d6118a22e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_369a56d6118a22e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_369a56d6118a22e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_369a56d6118a22e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_369a56d6118a22e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_369a56d6118a22e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_369a56d6118a22e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_369a56d6118a22e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_369a56d6118a22e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_369a56d6118a22e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_369a56d6118a22e2)]
    fn native_369a56d6118a22e2(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_369a56d6118a22e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_369a56d6118a22e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_369A56D6118A22E2,
        GROUP_NAME,
        "count_rust_www_dzen_ru_369a56d6118a22e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_369a56d6118a22e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_369a56d6118a22e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_369a56d6118a22e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_369a56d6118a22e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_369a56d6118a22e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_369a56d6118a22e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_369a56d6118a22e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_369a56d6118a22e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_369a56d6118a22e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_369a56d6118a22e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_369a56d6118a22e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_369a56d6118a22e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_369a56d6118a22e2)]
    fn rust_369a56d6118a22e2(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_369a56d6118a22e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_369a56d6118a22e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_369A56D6118A22E2,
        GROUP_NAME,
        "count_rust_www_dzen_ru_369a56d6118a22e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_369a56d6118a22e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_369a56d6118a22e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_369a56d6118a22e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_369a56d6118a22e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_369a56d6118a22e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_369a56d6118a22e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_369a56d6118a22e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_369a56d6118a22e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_369a56d6118a22e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_369a56d6118a22e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_369a56d6118a22e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_369a56d6118a22e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_369a56d6118a22e2)]
    fn reference_369a56d6118a22e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_369a56d6118a22e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e2df902381e1915(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E2DF902381E1915,
        GROUP_NAME,
        "count_python_www_instagram_com_8e2df902381e1915"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e2df902381e1915)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e2df902381e1915)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e2df902381e1915)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e2df902381e1915)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e2df902381e1915)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e2df902381e1915)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e2df902381e1915)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e2df902381e1915)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e2df902381e1915)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e2df902381e1915)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e2df902381e1915)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e2df902381e1915)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e2df902381e1915)]
    fn native_8e2df902381e1915(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e2df902381e1915"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e2df902381e1915(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E2DF902381E1915,
        GROUP_NAME,
        "count_rust_www_instagram_com_8e2df902381e1915"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e2df902381e1915)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e2df902381e1915)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e2df902381e1915)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e2df902381e1915)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e2df902381e1915)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e2df902381e1915)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e2df902381e1915)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e2df902381e1915)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e2df902381e1915)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e2df902381e1915)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e2df902381e1915)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e2df902381e1915)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e2df902381e1915)]
    fn rust_8e2df902381e1915(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e2df902381e1915"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e2df902381e1915(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E2DF902381E1915,
        GROUP_NAME,
        "count_rust_www_instagram_com_8e2df902381e1915"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e2df902381e1915)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e2df902381e1915)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e2df902381e1915)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e2df902381e1915)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e2df902381e1915)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e2df902381e1915)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e2df902381e1915)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e2df902381e1915)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e2df902381e1915)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e2df902381e1915)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e2df902381e1915)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e2df902381e1915)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e2df902381e1915)]
    fn reference_8e2df902381e1915(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e2df902381e1915"
        );
        std::hint::black_box(result)
    }
    fn setup_native_971b05e78114d8d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_971B05E78114D8D5,
        GROUP_NAME,
        "count_python_www_telegram_me_971b05e78114d8d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_971b05e78114d8d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_971b05e78114d8d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_971b05e78114d8d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_971b05e78114d8d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_971b05e78114d8d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_971b05e78114d8d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_971b05e78114d8d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_971b05e78114d8d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_971b05e78114d8d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_971b05e78114d8d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_971b05e78114d8d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_971b05e78114d8d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_971b05e78114d8d5)]
    fn native_971b05e78114d8d5(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_971b05e78114d8d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_971b05e78114d8d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_971B05E78114D8D5,
        GROUP_NAME,
        "count_rust_www_telegram_me_971b05e78114d8d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_971b05e78114d8d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_971b05e78114d8d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_971b05e78114d8d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_971b05e78114d8d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_971b05e78114d8d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_971b05e78114d8d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_971b05e78114d8d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_971b05e78114d8d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_971b05e78114d8d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_971b05e78114d8d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_971b05e78114d8d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_971b05e78114d8d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_971b05e78114d8d5)]
    fn rust_971b05e78114d8d5(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_971b05e78114d8d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_971b05e78114d8d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_971B05E78114D8D5,
        GROUP_NAME,
        "count_rust_www_telegram_me_971b05e78114d8d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_971b05e78114d8d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_971b05e78114d8d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_971b05e78114d8d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_971b05e78114d8d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_971b05e78114d8d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_971b05e78114d8d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_971b05e78114d8d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_971b05e78114d8d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_971b05e78114d8d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_971b05e78114d8d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_971b05e78114d8d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_971b05e78114d8d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_971b05e78114d8d5)]
    fn reference_971b05e78114d8d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_971b05e78114d8d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b624184787bd54f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B624184787BD54F4,
        GROUP_NAME,
        "count_python_www_t_me_b624184787bd54f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b624184787bd54f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b624184787bd54f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b624184787bd54f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b624184787bd54f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b624184787bd54f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b624184787bd54f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b624184787bd54f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b624184787bd54f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_b624184787bd54f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b624184787bd54f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_b624184787bd54f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b624184787bd54f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b624184787bd54f4)]
    fn native_b624184787bd54f4(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b624184787bd54f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b624184787bd54f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B624184787BD54F4,
        GROUP_NAME,
        "count_rust_www_t_me_b624184787bd54f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b624184787bd54f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b624184787bd54f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b624184787bd54f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b624184787bd54f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b624184787bd54f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b624184787bd54f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b624184787bd54f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b624184787bd54f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b624184787bd54f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b624184787bd54f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b624184787bd54f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b624184787bd54f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b624184787bd54f4)]
    fn rust_b624184787bd54f4(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b624184787bd54f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b624184787bd54f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B624184787BD54F4,
        GROUP_NAME,
        "count_rust_www_t_me_b624184787bd54f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b624184787bd54f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b624184787bd54f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b624184787bd54f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b624184787bd54f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b624184787bd54f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b624184787bd54f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b624184787bd54f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b624184787bd54f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b624184787bd54f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b624184787bd54f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b624184787bd54f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b624184787bd54f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b624184787bd54f4)]
    fn reference_b624184787bd54f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b624184787bd54f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d4521ed34a8dcd5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D4521ED34A8DCD5F,
        GROUP_NAME,
        "count_python_www_vkvideo_ru_d4521ed34a8dcd5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d4521ed34a8dcd5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d4521ed34a8dcd5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d4521ed34a8dcd5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d4521ed34a8dcd5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d4521ed34a8dcd5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d4521ed34a8dcd5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d4521ed34a8dcd5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d4521ed34a8dcd5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d4521ed34a8dcd5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d4521ed34a8dcd5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d4521ed34a8dcd5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d4521ed34a8dcd5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d4521ed34a8dcd5f)]
    fn native_d4521ed34a8dcd5f(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d4521ed34a8dcd5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4521ed34a8dcd5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D4521ED34A8DCD5F,
        GROUP_NAME,
        "count_rust_www_vkvideo_ru_d4521ed34a8dcd5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d4521ed34a8dcd5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4521ed34a8dcd5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4521ed34a8dcd5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4521ed34a8dcd5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4521ed34a8dcd5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4521ed34a8dcd5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4521ed34a8dcd5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4521ed34a8dcd5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4521ed34a8dcd5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4521ed34a8dcd5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4521ed34a8dcd5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4521ed34a8dcd5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4521ed34a8dcd5f)]
    fn rust_d4521ed34a8dcd5f(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4521ed34a8dcd5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4521ed34a8dcd5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4521ED34A8DCD5F,
        GROUP_NAME,
        "count_rust_www_vkvideo_ru_d4521ed34a8dcd5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4521ed34a8dcd5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4521ed34a8dcd5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4521ed34a8dcd5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4521ed34a8dcd5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4521ed34a8dcd5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4521ed34a8dcd5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4521ed34a8dcd5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4521ed34a8dcd5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4521ed34a8dcd5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4521ed34a8dcd5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4521ed34a8dcd5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4521ed34a8dcd5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4521ed34a8dcd5f)]
    fn reference_d4521ed34a8dcd5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4521ed34a8dcd5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e1d566a24c6d0ed7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E1D566A24C6D0ED7,
        GROUP_NAME,
        "count_python_www_max_ru_e1d566a24c6d0ed7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e1d566a24c6d0ed7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1d566a24c6d0ed7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1d566a24c6d0ed7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1d566a24c6d0ed7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1d566a24c6d0ed7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1d566a24c6d0ed7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1d566a24c6d0ed7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1d566a24c6d0ed7)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1d566a24c6d0ed7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1d566a24c6d0ed7)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1d566a24c6d0ed7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1d566a24c6d0ed7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1d566a24c6d0ed7)]
    fn native_e1d566a24c6d0ed7(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1d566a24c6d0ed7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1d566a24c6d0ed7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1D566A24C6D0ED7,
        GROUP_NAME,
        "count_rust_www_max_ru_e1d566a24c6d0ed7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1d566a24c6d0ed7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1d566a24c6d0ed7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1d566a24c6d0ed7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1d566a24c6d0ed7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1d566a24c6d0ed7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1d566a24c6d0ed7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1d566a24c6d0ed7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1d566a24c6d0ed7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1d566a24c6d0ed7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1d566a24c6d0ed7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1d566a24c6d0ed7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1d566a24c6d0ed7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1d566a24c6d0ed7)]
    fn rust_e1d566a24c6d0ed7(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1d566a24c6d0ed7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1d566a24c6d0ed7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1D566A24C6D0ED7,
        GROUP_NAME,
        "count_rust_www_max_ru_e1d566a24c6d0ed7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1d566a24c6d0ed7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1d566a24c6d0ed7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1d566a24c6d0ed7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1d566a24c6d0ed7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1d566a24c6d0ed7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1d566a24c6d0ed7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1d566a24c6d0ed7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1d566a24c6d0ed7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1d566a24c6d0ed7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1d566a24c6d0ed7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1d566a24c6d0ed7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1d566a24c6d0ed7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1d566a24c6d0ed7)]
    fn reference_e1d566a24c6d0ed7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1d566a24c6d0ed7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe6cb2ac54c62faf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE6CB2AC54C62FAF,
        GROUP_NAME,
        "count_python_www_tiktok_com_fe6cb2ac54c62faf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe6cb2ac54c62faf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe6cb2ac54c62faf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe6cb2ac54c62faf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe6cb2ac54c62faf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe6cb2ac54c62faf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe6cb2ac54c62faf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe6cb2ac54c62faf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe6cb2ac54c62faf)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe6cb2ac54c62faf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe6cb2ac54c62faf)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe6cb2ac54c62faf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe6cb2ac54c62faf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe6cb2ac54c62faf)]
    fn native_fe6cb2ac54c62faf(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe6cb2ac54c62faf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe6cb2ac54c62faf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE6CB2AC54C62FAF,
        GROUP_NAME,
        "count_rust_www_tiktok_com_fe6cb2ac54c62faf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe6cb2ac54c62faf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe6cb2ac54c62faf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe6cb2ac54c62faf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe6cb2ac54c62faf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe6cb2ac54c62faf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe6cb2ac54c62faf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe6cb2ac54c62faf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe6cb2ac54c62faf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe6cb2ac54c62faf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe6cb2ac54c62faf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe6cb2ac54c62faf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe6cb2ac54c62faf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe6cb2ac54c62faf)]
    fn rust_fe6cb2ac54c62faf(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe6cb2ac54c62faf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe6cb2ac54c62faf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE6CB2AC54C62FAF,
        GROUP_NAME,
        "count_rust_www_tiktok_com_fe6cb2ac54c62faf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe6cb2ac54c62faf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe6cb2ac54c62faf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe6cb2ac54c62faf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe6cb2ac54c62faf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe6cb2ac54c62faf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe6cb2ac54c62faf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe6cb2ac54c62faf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe6cb2ac54c62faf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe6cb2ac54c62faf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe6cb2ac54c62faf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe6cb2ac54c62faf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe6cb2ac54c62faf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe6cb2ac54c62faf)]
    fn reference_fe6cb2ac54c62faf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe6cb2ac54c62faf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0f3fec1220fba3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0F3FEC1220FBA3B,
        GROUP_NAME,
        "count_rust_n_varchar2_b0f3fec1220fba3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0f3fec1220fba3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0f3fec1220fba3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0f3fec1220fba3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0f3fec1220fba3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0f3fec1220fba3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0f3fec1220fba3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0f3fec1220fba3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0f3fec1220fba3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0f3fec1220fba3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0f3fec1220fba3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0f3fec1220fba3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0f3fec1220fba3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0f3fec1220fba3b)]
    fn rust_b0f3fec1220fba3b(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0f3fec1220fba3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0f3fec1220fba3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0F3FEC1220FBA3B,
        GROUP_NAME,
        "count_rust_n_varchar2_b0f3fec1220fba3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0f3fec1220fba3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0f3fec1220fba3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0f3fec1220fba3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0f3fec1220fba3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0f3fec1220fba3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0f3fec1220fba3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0f3fec1220fba3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0f3fec1220fba3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0f3fec1220fba3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0f3fec1220fba3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0f3fec1220fba3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0f3fec1220fba3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0f3fec1220fba3b)]
    fn reference_b0f3fec1220fba3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0f3fec1220fba3b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7140db299592fe97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7140DB299592FE97,
        GROUP_NAME,
        "count_python_egg_a_za_z0_7140db299592fe97"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7140db299592fe97)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7140db299592fe97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7140db299592fe97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7140db299592fe97)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7140db299592fe97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7140db299592fe97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7140db299592fe97)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7140db299592fe97)]
    #[bench::space_run(args = (8usize), setup = setup_native_7140db299592fe97)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7140db299592fe97)]
    #[bench::alternating(args = (10usize), setup = setup_native_7140db299592fe97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7140db299592fe97)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7140db299592fe97)]
    fn native_7140db299592fe97(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7140db299592fe97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7140db299592fe97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7140DB299592FE97,
        GROUP_NAME,
        "count_rust_egg_a_za_z0_7140db299592fe97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7140db299592fe97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7140db299592fe97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7140db299592fe97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7140db299592fe97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7140db299592fe97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7140db299592fe97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7140db299592fe97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7140db299592fe97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7140db299592fe97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7140db299592fe97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7140db299592fe97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7140db299592fe97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7140db299592fe97)]
    fn rust_7140db299592fe97(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7140db299592fe97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7140db299592fe97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7140DB299592FE97,
        GROUP_NAME,
        "count_rust_egg_a_za_z0_7140db299592fe97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7140db299592fe97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7140db299592fe97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7140db299592fe97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7140db299592fe97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7140db299592fe97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7140db299592fe97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7140db299592fe97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7140db299592fe97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7140db299592fe97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7140db299592fe97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7140db299592fe97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7140db299592fe97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7140db299592fe97)]
    fn reference_7140db299592fe97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7140db299592fe97"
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
                criterion::BenchmarkId::new(NATIVE_D12920C88B64B5C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d12920c88b64b5c7(regime);
                    bencher.iter(|| native_d12920c88b64b5c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D12920C88B64B5C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d12920c88b64b5c7(regime);
                    bencher.iter(|| rust_d12920c88b64b5c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D12920C88B64B5C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d12920c88b64b5c7(regime);
                    bencher.iter(|| reference_d12920c88b64b5c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_797E38A08C3376D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_797e38a08c3376d8(regime);
                    bencher.iter(|| native_797e38a08c3376d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_797E38A08C3376D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_797e38a08c3376d8(regime);
                    bencher.iter(|| rust_797e38a08c3376d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_797E38A08C3376D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_797e38a08c3376d8(regime);
                    bencher.iter(|| reference_797e38a08c3376d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D75D889BB9D8F0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d75d889bb9d8f0d(regime);
                    bencher.iter(|| native_1d75d889bb9d8f0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D75D889BB9D8F0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d75d889bb9d8f0d(regime);
                    bencher.iter(|| rust_1d75d889bb9d8f0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D75D889BB9D8F0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d75d889bb9d8f0d(regime);
                    bencher.iter(|| reference_1d75d889bb9d8f0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BFA873713507279.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4bfa873713507279(regime);
                    bencher.iter(|| native_4bfa873713507279(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BFA873713507279.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bfa873713507279(regime);
                    bencher.iter(|| rust_4bfa873713507279(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BFA873713507279.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bfa873713507279(regime);
                    bencher.iter(|| reference_4bfa873713507279(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A85F06AB3BC28DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a85f06ab3bc28dd(regime);
                    bencher.iter(|| native_4a85f06ab3bc28dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A85F06AB3BC28DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a85f06ab3bc28dd(regime);
                    bencher.iter(|| rust_4a85f06ab3bc28dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A85F06AB3BC28DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a85f06ab3bc28dd(regime);
                    bencher.iter(|| reference_4a85f06ab3bc28dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1FA9557AE1CF55D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1fa9557ae1cf55d(regime);
                    bencher.iter(|| native_f1fa9557ae1cf55d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F1FA9557AE1CF55D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f1fa9557ae1cf55d(regime);
                    bencher.iter(|| rust_f1fa9557ae1cf55d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1FA9557AE1CF55D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1fa9557ae1cf55d(regime);
                    bencher.iter(|| reference_f1fa9557ae1cf55d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0609EB9BE70669A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0609eb9be70669a0(regime);
                    bencher.iter(|| native_0609eb9be70669a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0609EB9BE70669A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0609eb9be70669a0(regime);
                    bencher.iter(|| rust_0609eb9be70669a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0609EB9BE70669A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0609eb9be70669a0(regime);
                    bencher.iter(|| reference_0609eb9be70669a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22D754429ADCFCF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22d754429adcfcf9(regime);
                    bencher.iter(|| native_22d754429adcfcf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22D754429ADCFCF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22d754429adcfcf9(regime);
                    bencher.iter(|| rust_22d754429adcfcf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22D754429ADCFCF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22d754429adcfcf9(regime);
                    bencher.iter(|| reference_22d754429adcfcf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32E768A200D2E434.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32e768a200d2e434(regime);
                    bencher.iter(|| native_32e768a200d2e434(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32E768A200D2E434.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32e768a200d2e434(regime);
                    bencher.iter(|| rust_32e768a200d2e434(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32E768A200D2E434.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32e768a200d2e434(regime);
                    bencher.iter(|| reference_32e768a200d2e434(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38FA6FB0F2BFF566.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38fa6fb0f2bff566(regime);
                    bencher.iter(|| native_38fa6fb0f2bff566(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38FA6FB0F2BFF566.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38fa6fb0f2bff566(regime);
                    bencher.iter(|| rust_38fa6fb0f2bff566(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38FA6FB0F2BFF566.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38fa6fb0f2bff566(regime);
                    bencher.iter(|| reference_38fa6fb0f2bff566(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_622324125A91A391.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_622324125a91a391(regime);
                    bencher.iter(|| native_622324125a91a391(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_622324125A91A391.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_622324125a91a391(regime);
                    bencher.iter(|| rust_622324125a91a391(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_622324125A91A391.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_622324125a91a391(regime);
                    bencher.iter(|| reference_622324125a91a391(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62CF8F2332EB8C1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62cf8f2332eb8c1f(regime);
                    bencher.iter(|| native_62cf8f2332eb8c1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62CF8F2332EB8C1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62cf8f2332eb8c1f(regime);
                    bencher.iter(|| rust_62cf8f2332eb8c1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62CF8F2332EB8C1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62cf8f2332eb8c1f(regime);
                    bencher.iter(|| reference_62cf8f2332eb8c1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_659B0CC90F346038.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_659b0cc90f346038(regime);
                    bencher.iter(|| native_659b0cc90f346038(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_659B0CC90F346038.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_659b0cc90f346038(regime);
                    bencher.iter(|| rust_659b0cc90f346038(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_659B0CC90F346038.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_659b0cc90f346038(regime);
                    bencher.iter(|| reference_659b0cc90f346038(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78BA419FD74A712D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78ba419fd74a712d(regime);
                    bencher.iter(|| native_78ba419fd74a712d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78BA419FD74A712D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78ba419fd74a712d(regime);
                    bencher.iter(|| rust_78ba419fd74a712d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78BA419FD74A712D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78ba419fd74a712d(regime);
                    bencher.iter(|| reference_78ba419fd74a712d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8EF3EBFA15C8E70C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8ef3ebfa15c8e70c(regime);
                    bencher.iter(|| native_8ef3ebfa15c8e70c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8EF3EBFA15C8E70C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ef3ebfa15c8e70c(regime);
                    bencher.iter(|| rust_8ef3ebfa15c8e70c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8EF3EBFA15C8E70C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ef3ebfa15c8e70c(regime);
                    bencher.iter(|| reference_8ef3ebfa15c8e70c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9321CBFA264901C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9321cbfa264901c4(regime);
                    bencher.iter(|| native_9321cbfa264901c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9321CBFA264901C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9321cbfa264901c4(regime);
                    bencher.iter(|| rust_9321cbfa264901c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9321CBFA264901C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9321cbfa264901c4(regime);
                    bencher.iter(|| reference_9321cbfa264901c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C4F0B5A126B05B86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c4f0b5a126b05b86(regime);
                    bencher.iter(|| native_c4f0b5a126b05b86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4F0B5A126B05B86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4f0b5a126b05b86(regime);
                    bencher.iter(|| rust_c4f0b5a126b05b86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4F0B5A126B05B86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4f0b5a126b05b86(regime);
                    bencher.iter(|| reference_c4f0b5a126b05b86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D770B4D6F006446.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d770b4d6f006446(regime);
                    bencher.iter(|| native_2d770b4d6f006446(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D770B4D6F006446.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d770b4d6f006446(regime);
                    bencher.iter(|| rust_2d770b4d6f006446(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D770B4D6F006446.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d770b4d6f006446(regime);
                    bencher.iter(|| reference_2d770b4d6f006446(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_565B9C313D2D4BAD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_565b9c313d2d4bad(regime);
                    bencher.iter(|| rust_565b9c313d2d4bad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_565B9C313D2D4BAD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_565b9c313d2d4bad(regime);
                    bencher.iter(|| reference_565b9c313d2d4bad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7BD82D006BEEDE3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bd82d006beede3d(regime);
                    bencher.iter(|| native_7bd82d006beede3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BD82D006BEEDE3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bd82d006beede3d(regime);
                    bencher.iter(|| rust_7bd82d006beede3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BD82D006BEEDE3D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bd82d006beede3d(regime);
                    bencher.iter(|| reference_7bd82d006beede3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7D4C89326570D99A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7d4c89326570d99a(regime);
                    bencher.iter(|| native_7d4c89326570d99a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D4C89326570D99A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d4c89326570d99a(regime);
                    bencher.iter(|| rust_7d4c89326570d99a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D4C89326570D99A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d4c89326570d99a(regime);
                    bencher.iter(|| reference_7d4c89326570d99a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECCAB24A76AB6230.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eccab24a76ab6230(regime);
                    bencher.iter(|| native_eccab24a76ab6230(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECCAB24A76AB6230.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eccab24a76ab6230(regime);
                    bencher.iter(|| rust_eccab24a76ab6230(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECCAB24A76AB6230.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eccab24a76ab6230(regime);
                    bencher.iter(|| reference_eccab24a76ab6230(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6AE16AD224C40A7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ae16ad224c40a7f(regime);
                    bencher.iter(|| rust_6ae16ad224c40a7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6AE16AD224C40A7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ae16ad224c40a7f(regime);
                    bencher.iter(|| reference_6ae16ad224c40a7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_369A56D6118A22E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_369a56d6118a22e2(regime);
                    bencher.iter(|| native_369a56d6118a22e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_369A56D6118A22E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_369a56d6118a22e2(regime);
                    bencher.iter(|| rust_369a56d6118a22e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_369A56D6118A22E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_369a56d6118a22e2(regime);
                    bencher.iter(|| reference_369a56d6118a22e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E2DF902381E1915.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e2df902381e1915(regime);
                    bencher.iter(|| native_8e2df902381e1915(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E2DF902381E1915.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e2df902381e1915(regime);
                    bencher.iter(|| rust_8e2df902381e1915(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E2DF902381E1915.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e2df902381e1915(regime);
                    bencher.iter(|| reference_8e2df902381e1915(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_971B05E78114D8D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_971b05e78114d8d5(regime);
                    bencher.iter(|| native_971b05e78114d8d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_971B05E78114D8D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_971b05e78114d8d5(regime);
                    bencher.iter(|| rust_971b05e78114d8d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_971B05E78114D8D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_971b05e78114d8d5(regime);
                    bencher.iter(|| reference_971b05e78114d8d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B624184787BD54F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b624184787bd54f4(regime);
                    bencher.iter(|| native_b624184787bd54f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B624184787BD54F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b624184787bd54f4(regime);
                    bencher.iter(|| rust_b624184787bd54f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B624184787BD54F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b624184787bd54f4(regime);
                    bencher.iter(|| reference_b624184787bd54f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D4521ED34A8DCD5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d4521ed34a8dcd5f(regime);
                    bencher.iter(|| native_d4521ed34a8dcd5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4521ED34A8DCD5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4521ed34a8dcd5f(regime);
                    bencher.iter(|| rust_d4521ed34a8dcd5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4521ED34A8DCD5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4521ed34a8dcd5f(regime);
                    bencher.iter(|| reference_d4521ed34a8dcd5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E1D566A24C6D0ED7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1d566a24c6d0ed7(regime);
                    bencher.iter(|| native_e1d566a24c6d0ed7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1D566A24C6D0ED7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1d566a24c6d0ed7(regime);
                    bencher.iter(|| rust_e1d566a24c6d0ed7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1D566A24C6D0ED7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1d566a24c6d0ed7(regime);
                    bencher.iter(|| reference_e1d566a24c6d0ed7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE6CB2AC54C62FAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe6cb2ac54c62faf(regime);
                    bencher.iter(|| native_fe6cb2ac54c62faf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE6CB2AC54C62FAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe6cb2ac54c62faf(regime);
                    bencher.iter(|| rust_fe6cb2ac54c62faf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE6CB2AC54C62FAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe6cb2ac54c62faf(regime);
                    bencher.iter(|| reference_fe6cb2ac54c62faf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0F3FEC1220FBA3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0f3fec1220fba3b(regime);
                    bencher.iter(|| rust_b0f3fec1220fba3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0F3FEC1220FBA3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0f3fec1220fba3b(regime);
                    bencher.iter(|| reference_b0f3fec1220fba3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7140DB299592FE97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7140db299592fe97(regime);
                    bencher.iter(|| native_7140db299592fe97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7140DB299592FE97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7140db299592fe97(regime);
                    bencher.iter(|| rust_7140db299592fe97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7140DB299592FE97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7140db299592fe97(regime);
                    bencher.iter(|| reference_7140db299592fe97(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_D12920C88B64B5C7 , RUST_D12920C88B64B5C7 , REFERENCE_D12920C88B64B5C7 , NATIVE_797E38A08C3376D8 , RUST_797E38A08C3376D8 , REFERENCE_797E38A08C3376D8 , NATIVE_1D75D889BB9D8F0D , RUST_1D75D889BB9D8F0D , REFERENCE_1D75D889BB9D8F0D , NATIVE_4BFA873713507279 , RUST_4BFA873713507279 , REFERENCE_4BFA873713507279 , NATIVE_4A85F06AB3BC28DD , RUST_4A85F06AB3BC28DD , REFERENCE_4A85F06AB3BC28DD , NATIVE_F1FA9557AE1CF55D , RUST_F1FA9557AE1CF55D , REFERENCE_F1FA9557AE1CF55D , NATIVE_0609EB9BE70669A0 , RUST_0609EB9BE70669A0 , REFERENCE_0609EB9BE70669A0 , NATIVE_22D754429ADCFCF9 , RUST_22D754429ADCFCF9 , REFERENCE_22D754429ADCFCF9 , NATIVE_32E768A200D2E434 , RUST_32E768A200D2E434 , REFERENCE_32E768A200D2E434 , NATIVE_38FA6FB0F2BFF566 , RUST_38FA6FB0F2BFF566 , REFERENCE_38FA6FB0F2BFF566 , NATIVE_622324125A91A391 , RUST_622324125A91A391 , REFERENCE_622324125A91A391 , NATIVE_62CF8F2332EB8C1F , RUST_62CF8F2332EB8C1F , REFERENCE_62CF8F2332EB8C1F , NATIVE_659B0CC90F346038 , RUST_659B0CC90F346038 , REFERENCE_659B0CC90F346038 , NATIVE_78BA419FD74A712D , RUST_78BA419FD74A712D , REFERENCE_78BA419FD74A712D , NATIVE_8EF3EBFA15C8E70C , RUST_8EF3EBFA15C8E70C , REFERENCE_8EF3EBFA15C8E70C , NATIVE_9321CBFA264901C4 , RUST_9321CBFA264901C4 , REFERENCE_9321CBFA264901C4 , NATIVE_C4F0B5A126B05B86 , RUST_C4F0B5A126B05B86 , REFERENCE_C4F0B5A126B05B86 , NATIVE_2D770B4D6F006446 , RUST_2D770B4D6F006446 , REFERENCE_2D770B4D6F006446 , RUST_565B9C313D2D4BAD , REFERENCE_565B9C313D2D4BAD , NATIVE_7BD82D006BEEDE3D , RUST_7BD82D006BEEDE3D , REFERENCE_7BD82D006BEEDE3D , NATIVE_7D4C89326570D99A , RUST_7D4C89326570D99A , REFERENCE_7D4C89326570D99A , NATIVE_ECCAB24A76AB6230 , RUST_ECCAB24A76AB6230 , REFERENCE_ECCAB24A76AB6230 , RUST_6AE16AD224C40A7F , REFERENCE_6AE16AD224C40A7F , NATIVE_369A56D6118A22E2 , RUST_369A56D6118A22E2 , REFERENCE_369A56D6118A22E2 , NATIVE_8E2DF902381E1915 , RUST_8E2DF902381E1915 , REFERENCE_8E2DF902381E1915 , NATIVE_971B05E78114D8D5 , RUST_971B05E78114D8D5 , REFERENCE_971B05E78114D8D5 , NATIVE_B624184787BD54F4 , RUST_B624184787BD54F4 , REFERENCE_B624184787BD54F4 , NATIVE_D4521ED34A8DCD5F , RUST_D4521ED34A8DCD5F , REFERENCE_D4521ED34A8DCD5F , NATIVE_E1D566A24C6D0ED7 , RUST_E1D566A24C6D0ED7 , REFERENCE_E1D566A24C6D0ED7 , NATIVE_FE6CB2AC54C62FAF , RUST_FE6CB2AC54C62FAF , REFERENCE_FE6CB2AC54C62FAF , RUST_B0F3FEC1220FBA3B , REFERENCE_B0F3FEC1220FBA3B , NATIVE_7140DB299592FE97 , RUST_7140DB299592FE97 , REFERENCE_7140DB299592FE97] , } , } ,);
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
