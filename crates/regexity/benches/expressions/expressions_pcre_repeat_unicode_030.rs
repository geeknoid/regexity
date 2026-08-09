//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_030";
regexity::regex!(Native0, "\\(.*Windows.*NT.*\\)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\(.*Windows.*NT.*\\)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "<br[^>]*>\\s*<br[^>]*>", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "<br[^>]*>\\s*<br[^>]*>", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\(.*SunOS.*sun4u.*\\)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\(.*SunOS.*sun4u.*\\)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\(.*Mac.*68k.*\\)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\(.*Mac.*68k.*\\)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "Content-Disposition: form-data\\; name=\\x22filename\\x22\\r\\n\\r\\n[^\\r\\n]*\\x60[^\\r\\n]*\\x60.*\\r\\n",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "Content-Disposition: form-data\\; name=\\x22filename\\x22\\r\\n\\r\\n[^\\r\\n]*\\x60[^\\r\\n]*\\x60.*\\r\\n",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "class=\"[^\"]*version[^\"]*\"[^>]*>\\s*Latest version is (.+)\\s*</",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "class=\"[^\"]*version[^\"]*\"[^>]*>\\s*Latest version is (.+)\\s*</",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "SQLSTATE\\[23000\\]:.*1062 Duplicate.*shipping_method_price.uniq.shipping_method_quantity_start'",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "SQLSTATE\\[23000\\]:.*1062 Duplicate.*shipping_method_price.uniq.shipping_method_quantity_start'",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "SQLSTATE\\[23000\\]:.*1062 Duplicate.*uniq.product_sorting.url_key'",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "SQLSTATE\\[23000\\]:.*1062 Duplicate.*uniq.product_sorting.url_key'",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "SQLSTATE\\[23000\\]:.*1062 Duplicate.*uniq.search_config_field.field__config_id'",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "SQLSTATE\\[23000\\]:.*1062 Duplicate.*uniq.search_config_field.field__config_id'",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "SQLSTATE\\[23000\\]:.*1062 Duplicate.*uniq.product.product_number__version_id'",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "SQLSTATE\\[23000\\]:.*1062 Duplicate.*uniq.product.product_number__version_id'",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "SQLSTATE\\[23000\\]:.*1062 Duplicate.*uniq.customer_wishlist.sales_channel_id__customer_id'",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "SQLSTATE\\[23000\\]:.*1062 Duplicate.*uniq.customer_wishlist.sales_channel_id__customer_id'",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "SQLSTATE\\[23000\\]:.*1062 Duplicate.*uniq.product_search_config.language_id'",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "SQLSTATE\\[23000\\]:.*1062 Duplicate.*uniq.product_search_config.language_id'",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\(.*HP-?UX.*\\)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\(.*HP-?UX.*\\)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\(.*Mac OS 8[^.].*\\)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\(.*Mac OS 8[^.].*\\)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "Linux.*CrKey/1.36", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "Linux.*CrKey/1.36", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\(.*SunOS 5.9.*\\)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\(.*SunOS 5.9.*\\)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\(.*SunOS 5.6.*\\)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\(.*SunOS 5.6.*\\)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\(.*SunOS 5.7.*\\)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\(.*SunOS 5.7.*\\)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\(.*SunOS 5.10.*\\)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\(.*SunOS 5.10.*\\)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\(.*SunOS 5.11.*\\)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\(.*SunOS 5.11.*\\)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\(.*SunOS 5.8.*\\)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\(.*SunOS 5.8.*\\)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\(.*SunOS 5.5.*\\)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\(.*SunOS 5.5.*\\)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "BODY\\[HEADER\\.FIELDS \\(\"*DATE\"*\\)\\] (.*)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "BODY\\[HEADER\\.FIELDS \\(\"*DATE\"*\\)\\] (.*)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "-msse4(\\.\\d)?", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "-msse4(\\.\\d)?", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\{(!)?([\\w\\x80-\\xFF]+)\\}", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\{(!)?([\\w\\x80-\\xFF]+)\\}", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "ida(q)?(64)?.exe", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "ida(q)?(64)?.exe", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "LOG_API(_VERBOSE)?.DLL", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "LOG_API(_VERBOSE)?.DLL", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "regedit(32)?.exe", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "regedit(32)?.exe", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "Ubuntu(-Server)? (\\d+\\.\\d+).\\d ?(LTS)?",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "Ubuntu(-Server)? (\\d+\\.\\d+).\\d ?(LTS)?",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\} of (a )?ticket #\\{\\s", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\} of (a )?ticket #\\{\\s", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, " src=[\"']?([^\"']*)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, " src=[\"']?([^\"']*)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "url\\([\"']?([^)^\"']*)[\"']?\\)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "url\\([\"']?([^)^\"']*)[\"']?\\)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6487usize,
        id: "51d19d043bada1cf",
        pattern: "\\(.*Windows.*NT.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 4376usize,
        id: "6ed8614844555550",
        pattern: "<br[^>]*>\\s*<br[^>]*>",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/View/Helper/TextHelper.php",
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
        index: 6463usize,
        id: "c9ea80a4d017d613",
        pattern: "\\(.*SunOS.*sun4u.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6444usize,
        id: "df37456f05667db4",
        pattern: "\\(.*Mac.*68k.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 4779usize,
        id: "fad832e00643dae5",
        pattern: "Content-Disposition: form-data\\; name=\\x22filename\\x22\\r\\n\\r\\n[^\\r\\n]*\\x60[^\\r\\n]*\\x60.*\\r\\n",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/FreePBX_13_14_rce/FreePBX_13_14_rce.rules",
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
        index: 13149usize,
        id: "3324b0c4597d5c7a",
        pattern: "class=\"[^\"]*version[^\"]*\"[^>]*>\\s*Latest version is (.+)\\s*</",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/livecheck/strategy/launchpad.rb",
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
        index: 5138usize,
        id: "4cf38fa8aecf581e",
        pattern: "SQLSTATE\\[23000\\]:.*1062 Duplicate.*shipping_method_price.uniq.shipping_method_quantity_start'",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Checkout/Shipping/Aggregate/ShippingMethodPrice/ShippingMethodPriceExceptionHandler.php",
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
        index: 5142usize,
        id: "b3b728e29ad45d9e",
        pattern: "SQLSTATE\\[23000\\]:.*1062 Duplicate.*uniq.product_sorting.url_key'",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Content/Product/SalesChannel/Sorting/ProductSortingExceptionHandler.php",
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
        index: 5143usize,
        id: "b4b43fc485a30121",
        pattern: "SQLSTATE\\[23000\\]:.*1062 Duplicate.*uniq.search_config_field.field__config_id'",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Content/Product/Aggregate/ProductSearchConfigField/ProductSearchConfigFieldExceptionHandler.php",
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
        index: 5140usize,
        id: "c4babf676bbf6057",
        pattern: "SQLSTATE\\[23000\\]:.*1062 Duplicate.*uniq.product.product_number__version_id'",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Content/Product/DataAbstractionLayer/ProductExceptionHandler.php",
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
        index: 5139usize,
        id: "e0818a4a3ef2a649",
        pattern: "SQLSTATE\\[23000\\]:.*1062 Duplicate.*uniq.customer_wishlist.sales_channel_id__customer_id'",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Checkout/Customer/DataAbstractionLayer/CustomerWishlistProductExceptionHandler.php",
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
        index: 5141usize,
        id: "f5237b613e6dfc5a",
        pattern: "SQLSTATE\\[23000\\]:.*1062 Duplicate.*uniq.product_search_config.language_id'",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Content/Product/Aggregate/ProductSearchConfig/ProductSearchConfigExceptionHandler.php",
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
        index: 6420usize,
        id: "26efd6d47e9311f7",
        pattern: "\\(.*HP-?UX.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6428usize,
        id: "e3aaac2168609519",
        pattern: "\\(.*Mac OS 8[^.].*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 4940usize,
        id: "8e6cf4d6dbe93552",
        pattern: "Linux.*CrKey/1.36",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 6460usize,
        id: "3e35bdff2655770a",
        pattern: "\\(.*SunOS 5.9.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6457usize,
        id: "50cfe8fda53b21bf",
        pattern: "\\(.*SunOS 5.6.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6458usize,
        id: "534e3a067b796460",
        pattern: "\\(.*SunOS 5.7.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6454usize,
        id: "78ccf3505225e7cc",
        pattern: "\\(.*SunOS 5.10.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6455usize,
        id: "c3f3c030670ea2cb",
        pattern: "\\(.*SunOS 5.11.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6459usize,
        id: "d97a2cf739e080e1",
        pattern: "\\(.*SunOS 5.8.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 6456usize,
        id: "e460faeb7d38be36",
        pattern: "\\(.*SunOS 5.5.*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/UserAgent.pm",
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
        index: 4655usize,
        id: "65027a4c5c2fd545",
        pattern: "BODY\\[HEADER\\.FIELDS \\(\"*DATE\"*\\)\\] (.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 3401usize,
        id: "a916c0188a3dc41a",
        pattern: "-msse4(\\.\\d)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/extend/ENV/std.rb",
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
        index: 8436usize,
        id: "2da074cb6f0787f2",
        pattern: "\\{(!)?([\\w\\x80-\\xFF]+)\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Routing/RouteCompiler.php",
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
        index: 13455usize,
        id: "16a1186fdd3ee2c0",
        pattern: "ida(q)?(64)?.exe",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 4932usize,
        id: "191d3b2b51c2e5b5",
        pattern: "LOG_API(_VERBOSE)?.DLL",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 13692usize,
        id: "ac3b271d5f07c320",
        pattern: "regedit(32)?.exe",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/utils/suspicious_strings.yar",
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
        index: 5211usize,
        id: "96ad6c51d64d14d5",
        pattern: "Ubuntu(-Server)? (\\d+\\.\\d+).\\d ?(LTS)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/dev-cmd/formula-analytics.rb",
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
        index: 8557usize,
        id: "7ddbf6782e30e1e7",
        pattern: "\\} of (a )?ticket #\\{\\s",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Migrate/Incremental.pm",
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
        index: 244usize,
        id: "cb200d6c9a505d44",
        pattern: " src=[\"']?([^\"']*)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/media.php",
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
        index: 13851usize,
        id: "85828469c4bcb2ee",
        pattern: "url\\([\"']?([^)^\"']*)[\"']?\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/controllers/AssetController.php",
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
    fn setup_rust_51d19d043bada1cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51D19D043BADA1CF,
        GROUP_NAME,
        "count_rust_windows_nt_51d19d043bada1cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51d19d043bada1cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51d19d043bada1cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51d19d043bada1cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51d19d043bada1cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51d19d043bada1cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51d19d043bada1cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51d19d043bada1cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51d19d043bada1cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51d19d043bada1cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51d19d043bada1cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51d19d043bada1cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51d19d043bada1cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51d19d043bada1cf)]
    fn rust_51d19d043bada1cf(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51d19d043bada1cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51d19d043bada1cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51D19D043BADA1CF,
        GROUP_NAME,
        "count_rust_windows_nt_51d19d043bada1cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51d19d043bada1cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51d19d043bada1cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51d19d043bada1cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51d19d043bada1cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51d19d043bada1cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51d19d043bada1cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51d19d043bada1cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51d19d043bada1cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51d19d043bada1cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51d19d043bada1cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51d19d043bada1cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51d19d043bada1cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51d19d043bada1cf)]
    fn reference_51d19d043bada1cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51d19d043bada1cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ed8614844555550(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6ED8614844555550,
        GROUP_NAME,
        "count_rust_br_s_br_6ed8614844555550"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ed8614844555550)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ed8614844555550)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ed8614844555550)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ed8614844555550)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ed8614844555550)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ed8614844555550)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ed8614844555550)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ed8614844555550)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ed8614844555550)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ed8614844555550)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ed8614844555550)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ed8614844555550)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ed8614844555550)]
    fn rust_6ed8614844555550(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ed8614844555550"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ed8614844555550(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6ED8614844555550,
        GROUP_NAME,
        "count_rust_br_s_br_6ed8614844555550"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ed8614844555550)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ed8614844555550)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ed8614844555550)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ed8614844555550)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ed8614844555550)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ed8614844555550)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ed8614844555550)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ed8614844555550)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ed8614844555550)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ed8614844555550)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ed8614844555550)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ed8614844555550)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ed8614844555550)]
    fn reference_6ed8614844555550(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ed8614844555550"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9ea80a4d017d613(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9EA80A4D017D613,
        GROUP_NAME,
        "count_rust_sunos_sun4u_c9ea80a4d017d613"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9ea80a4d017d613)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9ea80a4d017d613)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9ea80a4d017d613)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9ea80a4d017d613)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9ea80a4d017d613)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9ea80a4d017d613)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9ea80a4d017d613)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9ea80a4d017d613)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9ea80a4d017d613)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9ea80a4d017d613)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9ea80a4d017d613)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9ea80a4d017d613)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9ea80a4d017d613)]
    fn rust_c9ea80a4d017d613(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9ea80a4d017d613"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9ea80a4d017d613(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9EA80A4D017D613,
        GROUP_NAME,
        "count_rust_sunos_sun4u_c9ea80a4d017d613"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9ea80a4d017d613)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9ea80a4d017d613)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9ea80a4d017d613)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9ea80a4d017d613)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9ea80a4d017d613)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9ea80a4d017d613)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9ea80a4d017d613)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9ea80a4d017d613)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9ea80a4d017d613)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9ea80a4d017d613)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9ea80a4d017d613)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9ea80a4d017d613)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9ea80a4d017d613)]
    fn reference_c9ea80a4d017d613(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9ea80a4d017d613"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df37456f05667db4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF37456F05667DB4,
        GROUP_NAME,
        "count_rust_mac_68k_df37456f05667db4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df37456f05667db4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df37456f05667db4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df37456f05667db4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df37456f05667db4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df37456f05667db4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df37456f05667db4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df37456f05667db4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df37456f05667db4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df37456f05667db4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df37456f05667db4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df37456f05667db4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df37456f05667db4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df37456f05667db4)]
    fn rust_df37456f05667db4(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df37456f05667db4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df37456f05667db4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF37456F05667DB4,
        GROUP_NAME,
        "count_rust_mac_68k_df37456f05667db4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df37456f05667db4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df37456f05667db4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df37456f05667db4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df37456f05667db4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df37456f05667db4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df37456f05667db4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df37456f05667db4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df37456f05667db4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df37456f05667db4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df37456f05667db4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df37456f05667db4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df37456f05667db4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df37456f05667db4)]
    fn reference_df37456f05667db4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df37456f05667db4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fad832e00643dae5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FAD832E00643DAE5,
        GROUP_NAME,
        "count_rust_content_disposition_form_dat_fad832e00643dae5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fad832e00643dae5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fad832e00643dae5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fad832e00643dae5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fad832e00643dae5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fad832e00643dae5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fad832e00643dae5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fad832e00643dae5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fad832e00643dae5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fad832e00643dae5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fad832e00643dae5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fad832e00643dae5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fad832e00643dae5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fad832e00643dae5)]
    fn rust_fad832e00643dae5(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fad832e00643dae5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fad832e00643dae5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAD832E00643DAE5,
        GROUP_NAME,
        "count_rust_content_disposition_form_dat_fad832e00643dae5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fad832e00643dae5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fad832e00643dae5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fad832e00643dae5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fad832e00643dae5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fad832e00643dae5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fad832e00643dae5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fad832e00643dae5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fad832e00643dae5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fad832e00643dae5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fad832e00643dae5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fad832e00643dae5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fad832e00643dae5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fad832e00643dae5)]
    fn reference_fad832e00643dae5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fad832e00643dae5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3324b0c4597d5c7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3324B0C4597D5C7A,
        GROUP_NAME,
        "count_rust_class_version_s_latest_3324b0c4597d5c7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3324b0c4597d5c7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3324b0c4597d5c7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3324b0c4597d5c7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3324b0c4597d5c7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3324b0c4597d5c7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3324b0c4597d5c7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3324b0c4597d5c7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3324b0c4597d5c7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3324b0c4597d5c7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3324b0c4597d5c7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3324b0c4597d5c7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3324b0c4597d5c7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3324b0c4597d5c7a)]
    fn rust_3324b0c4597d5c7a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3324b0c4597d5c7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3324b0c4597d5c7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3324B0C4597D5C7A,
        GROUP_NAME,
        "count_rust_class_version_s_latest_3324b0c4597d5c7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3324b0c4597d5c7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3324b0c4597d5c7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3324b0c4597d5c7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3324b0c4597d5c7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3324b0c4597d5c7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3324b0c4597d5c7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3324b0c4597d5c7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3324b0c4597d5c7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3324b0c4597d5c7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3324b0c4597d5c7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3324b0c4597d5c7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3324b0c4597d5c7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3324b0c4597d5c7a)]
    fn reference_3324b0c4597d5c7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3324b0c4597d5c7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4cf38fa8aecf581e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4CF38FA8AECF581E,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1062_duplicat_4cf38fa8aecf581e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4cf38fa8aecf581e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4cf38fa8aecf581e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4cf38fa8aecf581e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4cf38fa8aecf581e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4cf38fa8aecf581e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4cf38fa8aecf581e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4cf38fa8aecf581e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4cf38fa8aecf581e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4cf38fa8aecf581e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4cf38fa8aecf581e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4cf38fa8aecf581e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4cf38fa8aecf581e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4cf38fa8aecf581e)]
    fn rust_4cf38fa8aecf581e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4cf38fa8aecf581e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4cf38fa8aecf581e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CF38FA8AECF581E,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1062_duplicat_4cf38fa8aecf581e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4cf38fa8aecf581e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4cf38fa8aecf581e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4cf38fa8aecf581e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4cf38fa8aecf581e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4cf38fa8aecf581e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4cf38fa8aecf581e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4cf38fa8aecf581e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4cf38fa8aecf581e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4cf38fa8aecf581e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4cf38fa8aecf581e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4cf38fa8aecf581e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4cf38fa8aecf581e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4cf38fa8aecf581e)]
    fn reference_4cf38fa8aecf581e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4cf38fa8aecf581e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3b728e29ad45d9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3B728E29AD45D9E,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1062_duplicat_b3b728e29ad45d9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3b728e29ad45d9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3b728e29ad45d9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3b728e29ad45d9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3b728e29ad45d9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3b728e29ad45d9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3b728e29ad45d9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3b728e29ad45d9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3b728e29ad45d9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3b728e29ad45d9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3b728e29ad45d9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3b728e29ad45d9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3b728e29ad45d9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3b728e29ad45d9e)]
    fn rust_b3b728e29ad45d9e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3b728e29ad45d9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3b728e29ad45d9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3B728E29AD45D9E,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1062_duplicat_b3b728e29ad45d9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3b728e29ad45d9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3b728e29ad45d9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3b728e29ad45d9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3b728e29ad45d9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3b728e29ad45d9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3b728e29ad45d9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3b728e29ad45d9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3b728e29ad45d9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3b728e29ad45d9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3b728e29ad45d9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3b728e29ad45d9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3b728e29ad45d9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3b728e29ad45d9e)]
    fn reference_b3b728e29ad45d9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3b728e29ad45d9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4b43fc485a30121(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4B43FC485A30121,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1062_duplicat_b4b43fc485a30121"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4b43fc485a30121)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4b43fc485a30121)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4b43fc485a30121)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4b43fc485a30121)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4b43fc485a30121)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4b43fc485a30121)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4b43fc485a30121)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4b43fc485a30121)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4b43fc485a30121)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4b43fc485a30121)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4b43fc485a30121)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4b43fc485a30121)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4b43fc485a30121)]
    fn rust_b4b43fc485a30121(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4b43fc485a30121"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4b43fc485a30121(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4B43FC485A30121,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1062_duplicat_b4b43fc485a30121"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4b43fc485a30121)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4b43fc485a30121)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4b43fc485a30121)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4b43fc485a30121)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4b43fc485a30121)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4b43fc485a30121)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4b43fc485a30121)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4b43fc485a30121)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4b43fc485a30121)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4b43fc485a30121)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4b43fc485a30121)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4b43fc485a30121)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4b43fc485a30121)]
    fn reference_b4b43fc485a30121(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4b43fc485a30121"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4babf676bbf6057(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4BABF676BBF6057,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1062_duplicat_c4babf676bbf6057"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4babf676bbf6057)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4babf676bbf6057)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4babf676bbf6057)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4babf676bbf6057)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4babf676bbf6057)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4babf676bbf6057)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4babf676bbf6057)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4babf676bbf6057)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4babf676bbf6057)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4babf676bbf6057)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4babf676bbf6057)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4babf676bbf6057)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4babf676bbf6057)]
    fn rust_c4babf676bbf6057(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4babf676bbf6057"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4babf676bbf6057(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4BABF676BBF6057,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1062_duplicat_c4babf676bbf6057"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4babf676bbf6057)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4babf676bbf6057)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4babf676bbf6057)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4babf676bbf6057)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4babf676bbf6057)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4babf676bbf6057)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4babf676bbf6057)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4babf676bbf6057)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4babf676bbf6057)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4babf676bbf6057)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4babf676bbf6057)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4babf676bbf6057)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4babf676bbf6057)]
    fn reference_c4babf676bbf6057(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4babf676bbf6057"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0818a4a3ef2a649(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0818A4A3EF2A649,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1062_duplicat_e0818a4a3ef2a649"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0818a4a3ef2a649)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0818a4a3ef2a649)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0818a4a3ef2a649)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0818a4a3ef2a649)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0818a4a3ef2a649)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0818a4a3ef2a649)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0818a4a3ef2a649)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0818a4a3ef2a649)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0818a4a3ef2a649)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0818a4a3ef2a649)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0818a4a3ef2a649)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0818a4a3ef2a649)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0818a4a3ef2a649)]
    fn rust_e0818a4a3ef2a649(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0818a4a3ef2a649"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0818a4a3ef2a649(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0818A4A3EF2A649,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1062_duplicat_e0818a4a3ef2a649"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0818a4a3ef2a649)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0818a4a3ef2a649)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0818a4a3ef2a649)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0818a4a3ef2a649)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0818a4a3ef2a649)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0818a4a3ef2a649)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0818a4a3ef2a649)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0818a4a3ef2a649)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0818a4a3ef2a649)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0818a4a3ef2a649)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0818a4a3ef2a649)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0818a4a3ef2a649)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0818a4a3ef2a649)]
    fn reference_e0818a4a3ef2a649(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0818a4a3ef2a649"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5237b613e6dfc5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5237B613E6DFC5A,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1062_duplicat_f5237b613e6dfc5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5237b613e6dfc5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5237b613e6dfc5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5237b613e6dfc5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5237b613e6dfc5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5237b613e6dfc5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5237b613e6dfc5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5237b613e6dfc5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5237b613e6dfc5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5237b613e6dfc5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5237b613e6dfc5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5237b613e6dfc5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5237b613e6dfc5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5237b613e6dfc5a)]
    fn rust_f5237b613e6dfc5a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5237b613e6dfc5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5237b613e6dfc5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5237B613E6DFC5A,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1062_duplicat_f5237b613e6dfc5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5237b613e6dfc5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5237b613e6dfc5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5237b613e6dfc5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5237b613e6dfc5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5237b613e6dfc5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5237b613e6dfc5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5237b613e6dfc5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5237b613e6dfc5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5237b613e6dfc5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5237b613e6dfc5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5237b613e6dfc5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5237b613e6dfc5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5237b613e6dfc5a)]
    fn reference_f5237b613e6dfc5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5237b613e6dfc5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26efd6d47e9311f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_26EFD6D47E9311F7, GROUP_NAME, "count_rust_hp_ux_26efd6d47e9311f7")]
    #[bench::empty(args = (0usize), setup = setup_rust_26efd6d47e9311f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26efd6d47e9311f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26efd6d47e9311f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26efd6d47e9311f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26efd6d47e9311f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26efd6d47e9311f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26efd6d47e9311f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26efd6d47e9311f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26efd6d47e9311f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26efd6d47e9311f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26efd6d47e9311f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26efd6d47e9311f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26efd6d47e9311f7)]
    fn rust_26efd6d47e9311f7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26efd6d47e9311f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26efd6d47e9311f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26EFD6D47E9311F7,
        GROUP_NAME,
        "count_rust_hp_ux_26efd6d47e9311f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26efd6d47e9311f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26efd6d47e9311f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26efd6d47e9311f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26efd6d47e9311f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26efd6d47e9311f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26efd6d47e9311f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26efd6d47e9311f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26efd6d47e9311f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26efd6d47e9311f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26efd6d47e9311f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26efd6d47e9311f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26efd6d47e9311f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26efd6d47e9311f7)]
    fn reference_26efd6d47e9311f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26efd6d47e9311f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3aaac2168609519(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3AAAC2168609519,
        GROUP_NAME,
        "count_rust_mac_os_8_e3aaac2168609519"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3aaac2168609519)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3aaac2168609519)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3aaac2168609519)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3aaac2168609519)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3aaac2168609519)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3aaac2168609519)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3aaac2168609519)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3aaac2168609519)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3aaac2168609519)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3aaac2168609519)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3aaac2168609519)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3aaac2168609519)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3aaac2168609519)]
    fn rust_e3aaac2168609519(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3aaac2168609519"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3aaac2168609519(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3AAAC2168609519,
        GROUP_NAME,
        "count_rust_mac_os_8_e3aaac2168609519"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3aaac2168609519)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3aaac2168609519)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3aaac2168609519)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3aaac2168609519)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3aaac2168609519)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3aaac2168609519)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3aaac2168609519)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3aaac2168609519)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3aaac2168609519)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3aaac2168609519)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3aaac2168609519)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3aaac2168609519)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3aaac2168609519)]
    fn reference_e3aaac2168609519(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3aaac2168609519"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e6cf4d6dbe93552(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E6CF4D6DBE93552,
        GROUP_NAME,
        "count_rust_linux_crkey_1_36_8e6cf4d6dbe93552"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e6cf4d6dbe93552)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e6cf4d6dbe93552)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e6cf4d6dbe93552)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e6cf4d6dbe93552)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e6cf4d6dbe93552)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e6cf4d6dbe93552)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e6cf4d6dbe93552)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e6cf4d6dbe93552)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e6cf4d6dbe93552)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e6cf4d6dbe93552)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e6cf4d6dbe93552)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e6cf4d6dbe93552)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e6cf4d6dbe93552)]
    fn rust_8e6cf4d6dbe93552(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e6cf4d6dbe93552"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e6cf4d6dbe93552(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E6CF4D6DBE93552,
        GROUP_NAME,
        "count_rust_linux_crkey_1_36_8e6cf4d6dbe93552"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e6cf4d6dbe93552)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e6cf4d6dbe93552)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e6cf4d6dbe93552)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e6cf4d6dbe93552)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e6cf4d6dbe93552)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e6cf4d6dbe93552)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e6cf4d6dbe93552)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e6cf4d6dbe93552)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e6cf4d6dbe93552)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e6cf4d6dbe93552)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e6cf4d6dbe93552)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e6cf4d6dbe93552)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e6cf4d6dbe93552)]
    fn reference_8e6cf4d6dbe93552(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e6cf4d6dbe93552"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e35bdff2655770a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E35BDFF2655770A,
        GROUP_NAME,
        "count_rust_sunos_5_9_3e35bdff2655770a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e35bdff2655770a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e35bdff2655770a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e35bdff2655770a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e35bdff2655770a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e35bdff2655770a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e35bdff2655770a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e35bdff2655770a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e35bdff2655770a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e35bdff2655770a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e35bdff2655770a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e35bdff2655770a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e35bdff2655770a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e35bdff2655770a)]
    fn rust_3e35bdff2655770a(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e35bdff2655770a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e35bdff2655770a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E35BDFF2655770A,
        GROUP_NAME,
        "count_rust_sunos_5_9_3e35bdff2655770a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e35bdff2655770a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e35bdff2655770a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e35bdff2655770a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e35bdff2655770a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e35bdff2655770a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e35bdff2655770a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e35bdff2655770a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e35bdff2655770a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e35bdff2655770a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e35bdff2655770a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e35bdff2655770a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e35bdff2655770a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e35bdff2655770a)]
    fn reference_3e35bdff2655770a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e35bdff2655770a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50cfe8fda53b21bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50CFE8FDA53B21BF,
        GROUP_NAME,
        "count_rust_sunos_5_6_50cfe8fda53b21bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50cfe8fda53b21bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50cfe8fda53b21bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50cfe8fda53b21bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50cfe8fda53b21bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50cfe8fda53b21bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50cfe8fda53b21bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50cfe8fda53b21bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50cfe8fda53b21bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50cfe8fda53b21bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50cfe8fda53b21bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50cfe8fda53b21bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50cfe8fda53b21bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50cfe8fda53b21bf)]
    fn rust_50cfe8fda53b21bf(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50cfe8fda53b21bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50cfe8fda53b21bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50CFE8FDA53B21BF,
        GROUP_NAME,
        "count_rust_sunos_5_6_50cfe8fda53b21bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50cfe8fda53b21bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50cfe8fda53b21bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50cfe8fda53b21bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50cfe8fda53b21bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50cfe8fda53b21bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50cfe8fda53b21bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50cfe8fda53b21bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50cfe8fda53b21bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50cfe8fda53b21bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50cfe8fda53b21bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50cfe8fda53b21bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50cfe8fda53b21bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50cfe8fda53b21bf)]
    fn reference_50cfe8fda53b21bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50cfe8fda53b21bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_534e3a067b796460(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_534E3A067B796460,
        GROUP_NAME,
        "count_rust_sunos_5_7_534e3a067b796460"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_534e3a067b796460)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_534e3a067b796460)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_534e3a067b796460)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_534e3a067b796460)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_534e3a067b796460)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_534e3a067b796460)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_534e3a067b796460)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_534e3a067b796460)]
    #[bench::space_run(args = (8usize), setup = setup_rust_534e3a067b796460)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_534e3a067b796460)]
    #[bench::alternating(args = (10usize), setup = setup_rust_534e3a067b796460)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_534e3a067b796460)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_534e3a067b796460)]
    fn rust_534e3a067b796460(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_534e3a067b796460"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_534e3a067b796460(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_534E3A067B796460,
        GROUP_NAME,
        "count_rust_sunos_5_7_534e3a067b796460"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_534e3a067b796460)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_534e3a067b796460)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_534e3a067b796460)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_534e3a067b796460)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_534e3a067b796460)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_534e3a067b796460)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_534e3a067b796460)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_534e3a067b796460)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_534e3a067b796460)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_534e3a067b796460)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_534e3a067b796460)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_534e3a067b796460)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_534e3a067b796460)]
    fn reference_534e3a067b796460(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_534e3a067b796460"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78ccf3505225e7cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78CCF3505225E7CC,
        GROUP_NAME,
        "count_rust_sunos_5_10_78ccf3505225e7cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78ccf3505225e7cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78ccf3505225e7cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78ccf3505225e7cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78ccf3505225e7cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78ccf3505225e7cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78ccf3505225e7cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78ccf3505225e7cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78ccf3505225e7cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78ccf3505225e7cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78ccf3505225e7cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78ccf3505225e7cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78ccf3505225e7cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78ccf3505225e7cc)]
    fn rust_78ccf3505225e7cc(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78ccf3505225e7cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78ccf3505225e7cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78CCF3505225E7CC,
        GROUP_NAME,
        "count_rust_sunos_5_10_78ccf3505225e7cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78ccf3505225e7cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78ccf3505225e7cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78ccf3505225e7cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78ccf3505225e7cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78ccf3505225e7cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78ccf3505225e7cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78ccf3505225e7cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78ccf3505225e7cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78ccf3505225e7cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78ccf3505225e7cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78ccf3505225e7cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78ccf3505225e7cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78ccf3505225e7cc)]
    fn reference_78ccf3505225e7cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78ccf3505225e7cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c3f3c030670ea2cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C3F3C030670EA2CB,
        GROUP_NAME,
        "count_rust_sunos_5_11_c3f3c030670ea2cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c3f3c030670ea2cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c3f3c030670ea2cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c3f3c030670ea2cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c3f3c030670ea2cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c3f3c030670ea2cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c3f3c030670ea2cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c3f3c030670ea2cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c3f3c030670ea2cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c3f3c030670ea2cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c3f3c030670ea2cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c3f3c030670ea2cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c3f3c030670ea2cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c3f3c030670ea2cb)]
    fn rust_c3f3c030670ea2cb(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c3f3c030670ea2cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c3f3c030670ea2cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C3F3C030670EA2CB,
        GROUP_NAME,
        "count_rust_sunos_5_11_c3f3c030670ea2cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c3f3c030670ea2cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c3f3c030670ea2cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c3f3c030670ea2cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c3f3c030670ea2cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c3f3c030670ea2cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c3f3c030670ea2cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c3f3c030670ea2cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c3f3c030670ea2cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c3f3c030670ea2cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c3f3c030670ea2cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c3f3c030670ea2cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c3f3c030670ea2cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c3f3c030670ea2cb)]
    fn reference_c3f3c030670ea2cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c3f3c030670ea2cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d97a2cf739e080e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D97A2CF739E080E1,
        GROUP_NAME,
        "count_rust_sunos_5_8_d97a2cf739e080e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d97a2cf739e080e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d97a2cf739e080e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d97a2cf739e080e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d97a2cf739e080e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d97a2cf739e080e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d97a2cf739e080e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d97a2cf739e080e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d97a2cf739e080e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d97a2cf739e080e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d97a2cf739e080e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d97a2cf739e080e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d97a2cf739e080e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d97a2cf739e080e1)]
    fn rust_d97a2cf739e080e1(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d97a2cf739e080e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d97a2cf739e080e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D97A2CF739E080E1,
        GROUP_NAME,
        "count_rust_sunos_5_8_d97a2cf739e080e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d97a2cf739e080e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d97a2cf739e080e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d97a2cf739e080e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d97a2cf739e080e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d97a2cf739e080e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d97a2cf739e080e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d97a2cf739e080e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d97a2cf739e080e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d97a2cf739e080e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d97a2cf739e080e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d97a2cf739e080e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d97a2cf739e080e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d97a2cf739e080e1)]
    fn reference_d97a2cf739e080e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d97a2cf739e080e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e460faeb7d38be36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E460FAEB7D38BE36,
        GROUP_NAME,
        "count_rust_sunos_5_5_e460faeb7d38be36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e460faeb7d38be36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e460faeb7d38be36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e460faeb7d38be36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e460faeb7d38be36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e460faeb7d38be36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e460faeb7d38be36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e460faeb7d38be36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e460faeb7d38be36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e460faeb7d38be36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e460faeb7d38be36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e460faeb7d38be36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e460faeb7d38be36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e460faeb7d38be36)]
    fn rust_e460faeb7d38be36(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e460faeb7d38be36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e460faeb7d38be36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E460FAEB7D38BE36,
        GROUP_NAME,
        "count_rust_sunos_5_5_e460faeb7d38be36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e460faeb7d38be36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e460faeb7d38be36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e460faeb7d38be36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e460faeb7d38be36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e460faeb7d38be36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e460faeb7d38be36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e460faeb7d38be36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e460faeb7d38be36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e460faeb7d38be36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e460faeb7d38be36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e460faeb7d38be36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e460faeb7d38be36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e460faeb7d38be36)]
    fn reference_e460faeb7d38be36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e460faeb7d38be36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65027a4c5c2fd545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_65027A4C5C2FD545,
        GROUP_NAME,
        "count_rust_body_header_fields_date_65027a4c5c2fd545"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_65027a4c5c2fd545)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65027a4c5c2fd545)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65027a4c5c2fd545)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65027a4c5c2fd545)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65027a4c5c2fd545)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65027a4c5c2fd545)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65027a4c5c2fd545)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65027a4c5c2fd545)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65027a4c5c2fd545)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65027a4c5c2fd545)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65027a4c5c2fd545)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65027a4c5c2fd545)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65027a4c5c2fd545)]
    fn rust_65027a4c5c2fd545(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65027a4c5c2fd545"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65027a4c5c2fd545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65027A4C5C2FD545,
        GROUP_NAME,
        "count_rust_body_header_fields_date_65027a4c5c2fd545"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65027a4c5c2fd545)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65027a4c5c2fd545)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65027a4c5c2fd545)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65027a4c5c2fd545)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65027a4c5c2fd545)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65027a4c5c2fd545)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65027a4c5c2fd545)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65027a4c5c2fd545)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65027a4c5c2fd545)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65027a4c5c2fd545)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65027a4c5c2fd545)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65027a4c5c2fd545)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65027a4c5c2fd545)]
    fn reference_65027a4c5c2fd545(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65027a4c5c2fd545"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a916c0188a3dc41a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A916C0188A3DC41A,
        GROUP_NAME,
        "count_pcre_msse4_d_a916c0188a3dc41a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a916c0188a3dc41a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a916c0188a3dc41a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a916c0188a3dc41a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a916c0188a3dc41a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a916c0188a3dc41a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a916c0188a3dc41a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a916c0188a3dc41a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a916c0188a3dc41a)]
    #[bench::space_run(args = (8usize), setup = setup_native_a916c0188a3dc41a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a916c0188a3dc41a)]
    #[bench::alternating(args = (10usize), setup = setup_native_a916c0188a3dc41a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a916c0188a3dc41a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a916c0188a3dc41a)]
    fn native_a916c0188a3dc41a(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a916c0188a3dc41a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a916c0188a3dc41a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A916C0188A3DC41A,
        GROUP_NAME,
        "count_rust_msse4_d_a916c0188a3dc41a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a916c0188a3dc41a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a916c0188a3dc41a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a916c0188a3dc41a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a916c0188a3dc41a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a916c0188a3dc41a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a916c0188a3dc41a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a916c0188a3dc41a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a916c0188a3dc41a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a916c0188a3dc41a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a916c0188a3dc41a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a916c0188a3dc41a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a916c0188a3dc41a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a916c0188a3dc41a)]
    fn rust_a916c0188a3dc41a(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a916c0188a3dc41a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a916c0188a3dc41a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A916C0188A3DC41A,
        GROUP_NAME,
        "count_rust_msse4_d_a916c0188a3dc41a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a916c0188a3dc41a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a916c0188a3dc41a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a916c0188a3dc41a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a916c0188a3dc41a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a916c0188a3dc41a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a916c0188a3dc41a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a916c0188a3dc41a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a916c0188a3dc41a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a916c0188a3dc41a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a916c0188a3dc41a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a916c0188a3dc41a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a916c0188a3dc41a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a916c0188a3dc41a)]
    fn reference_a916c0188a3dc41a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a916c0188a3dc41a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2da074cb6f0787f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DA074CB6F0787F2,
        GROUP_NAME,
        "count_pcre_w_x80_xff_2da074cb6f0787f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2da074cb6f0787f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2da074cb6f0787f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2da074cb6f0787f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2da074cb6f0787f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2da074cb6f0787f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2da074cb6f0787f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2da074cb6f0787f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2da074cb6f0787f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_2da074cb6f0787f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2da074cb6f0787f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_2da074cb6f0787f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2da074cb6f0787f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2da074cb6f0787f2)]
    fn native_2da074cb6f0787f2(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2da074cb6f0787f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2da074cb6f0787f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DA074CB6F0787F2,
        GROUP_NAME,
        "count_rust_w_x80_xff_2da074cb6f0787f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2da074cb6f0787f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2da074cb6f0787f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2da074cb6f0787f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2da074cb6f0787f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2da074cb6f0787f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2da074cb6f0787f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2da074cb6f0787f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2da074cb6f0787f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2da074cb6f0787f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2da074cb6f0787f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2da074cb6f0787f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2da074cb6f0787f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2da074cb6f0787f2)]
    fn rust_2da074cb6f0787f2(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2da074cb6f0787f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2da074cb6f0787f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DA074CB6F0787F2,
        GROUP_NAME,
        "count_rust_w_x80_xff_2da074cb6f0787f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2da074cb6f0787f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2da074cb6f0787f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2da074cb6f0787f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2da074cb6f0787f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2da074cb6f0787f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2da074cb6f0787f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2da074cb6f0787f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2da074cb6f0787f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2da074cb6f0787f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2da074cb6f0787f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2da074cb6f0787f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2da074cb6f0787f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2da074cb6f0787f2)]
    fn reference_2da074cb6f0787f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2da074cb6f0787f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16a1186fdd3ee2c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16A1186FDD3EE2C0,
        GROUP_NAME,
        "count_rust_ida_q_64_exe_16a1186fdd3ee2c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16a1186fdd3ee2c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16a1186fdd3ee2c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16a1186fdd3ee2c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16a1186fdd3ee2c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16a1186fdd3ee2c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16a1186fdd3ee2c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16a1186fdd3ee2c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16a1186fdd3ee2c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16a1186fdd3ee2c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16a1186fdd3ee2c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16a1186fdd3ee2c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16a1186fdd3ee2c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16a1186fdd3ee2c0)]
    fn rust_16a1186fdd3ee2c0(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16a1186fdd3ee2c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16a1186fdd3ee2c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16A1186FDD3EE2C0,
        GROUP_NAME,
        "count_rust_ida_q_64_exe_16a1186fdd3ee2c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16a1186fdd3ee2c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16a1186fdd3ee2c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16a1186fdd3ee2c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16a1186fdd3ee2c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16a1186fdd3ee2c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16a1186fdd3ee2c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16a1186fdd3ee2c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16a1186fdd3ee2c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16a1186fdd3ee2c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16a1186fdd3ee2c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16a1186fdd3ee2c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16a1186fdd3ee2c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16a1186fdd3ee2c0)]
    fn reference_16a1186fdd3ee2c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16a1186fdd3ee2c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_191d3b2b51c2e5b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_191D3B2B51C2E5B5,
        GROUP_NAME,
        "count_rust_log_api_verbose_dll_191d3b2b51c2e5b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_191d3b2b51c2e5b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_191d3b2b51c2e5b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_191d3b2b51c2e5b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_191d3b2b51c2e5b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_191d3b2b51c2e5b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_191d3b2b51c2e5b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_191d3b2b51c2e5b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_191d3b2b51c2e5b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_191d3b2b51c2e5b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_191d3b2b51c2e5b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_191d3b2b51c2e5b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_191d3b2b51c2e5b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_191d3b2b51c2e5b5)]
    fn rust_191d3b2b51c2e5b5(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_191d3b2b51c2e5b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_191d3b2b51c2e5b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_191D3B2B51C2E5B5,
        GROUP_NAME,
        "count_rust_log_api_verbose_dll_191d3b2b51c2e5b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_191d3b2b51c2e5b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_191d3b2b51c2e5b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_191d3b2b51c2e5b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_191d3b2b51c2e5b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_191d3b2b51c2e5b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_191d3b2b51c2e5b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_191d3b2b51c2e5b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_191d3b2b51c2e5b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_191d3b2b51c2e5b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_191d3b2b51c2e5b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_191d3b2b51c2e5b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_191d3b2b51c2e5b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_191d3b2b51c2e5b5)]
    fn reference_191d3b2b51c2e5b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_191d3b2b51c2e5b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac3b271d5f07c320(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC3B271D5F07C320,
        GROUP_NAME,
        "count_rust_regedit_32_exe_ac3b271d5f07c320"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac3b271d5f07c320)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac3b271d5f07c320)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac3b271d5f07c320)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac3b271d5f07c320)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac3b271d5f07c320)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac3b271d5f07c320)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac3b271d5f07c320)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac3b271d5f07c320)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac3b271d5f07c320)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac3b271d5f07c320)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac3b271d5f07c320)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac3b271d5f07c320)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac3b271d5f07c320)]
    fn rust_ac3b271d5f07c320(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac3b271d5f07c320"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac3b271d5f07c320(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC3B271D5F07C320,
        GROUP_NAME,
        "count_rust_regedit_32_exe_ac3b271d5f07c320"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac3b271d5f07c320)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac3b271d5f07c320)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac3b271d5f07c320)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac3b271d5f07c320)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac3b271d5f07c320)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac3b271d5f07c320)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac3b271d5f07c320)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac3b271d5f07c320)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac3b271d5f07c320)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac3b271d5f07c320)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac3b271d5f07c320)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac3b271d5f07c320)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac3b271d5f07c320)]
    fn reference_ac3b271d5f07c320(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac3b271d5f07c320"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96ad6c51d64d14d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96AD6C51D64D14D5,
        GROUP_NAME,
        "count_pcre_ubuntu_server_d_d_96ad6c51d64d14d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96ad6c51d64d14d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96ad6c51d64d14d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96ad6c51d64d14d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96ad6c51d64d14d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96ad6c51d64d14d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96ad6c51d64d14d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96ad6c51d64d14d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96ad6c51d64d14d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_96ad6c51d64d14d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96ad6c51d64d14d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_96ad6c51d64d14d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96ad6c51d64d14d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96ad6c51d64d14d5)]
    fn native_96ad6c51d64d14d5(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96ad6c51d64d14d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96ad6c51d64d14d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96AD6C51D64D14D5,
        GROUP_NAME,
        "count_rust_ubuntu_server_d_d_96ad6c51d64d14d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96ad6c51d64d14d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96ad6c51d64d14d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96ad6c51d64d14d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96ad6c51d64d14d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96ad6c51d64d14d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96ad6c51d64d14d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96ad6c51d64d14d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96ad6c51d64d14d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96ad6c51d64d14d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96ad6c51d64d14d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96ad6c51d64d14d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96ad6c51d64d14d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96ad6c51d64d14d5)]
    fn rust_96ad6c51d64d14d5(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96ad6c51d64d14d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96ad6c51d64d14d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96AD6C51D64D14D5,
        GROUP_NAME,
        "count_rust_ubuntu_server_d_d_96ad6c51d64d14d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96ad6c51d64d14d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96ad6c51d64d14d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96ad6c51d64d14d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96ad6c51d64d14d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96ad6c51d64d14d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96ad6c51d64d14d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96ad6c51d64d14d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96ad6c51d64d14d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96ad6c51d64d14d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96ad6c51d64d14d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96ad6c51d64d14d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96ad6c51d64d14d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96ad6c51d64d14d5)]
    fn reference_96ad6c51d64d14d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96ad6c51d64d14d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7ddbf6782e30e1e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DDBF6782E30E1E7,
        GROUP_NAME,
        "count_rust_of_a_ticket_s_7ddbf6782e30e1e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7ddbf6782e30e1e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7ddbf6782e30e1e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7ddbf6782e30e1e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7ddbf6782e30e1e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7ddbf6782e30e1e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7ddbf6782e30e1e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7ddbf6782e30e1e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7ddbf6782e30e1e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7ddbf6782e30e1e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7ddbf6782e30e1e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7ddbf6782e30e1e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7ddbf6782e30e1e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7ddbf6782e30e1e7)]
    fn rust_7ddbf6782e30e1e7(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7ddbf6782e30e1e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7ddbf6782e30e1e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DDBF6782E30E1E7,
        GROUP_NAME,
        "count_rust_of_a_ticket_s_7ddbf6782e30e1e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7ddbf6782e30e1e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7ddbf6782e30e1e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7ddbf6782e30e1e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7ddbf6782e30e1e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7ddbf6782e30e1e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7ddbf6782e30e1e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7ddbf6782e30e1e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7ddbf6782e30e1e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7ddbf6782e30e1e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7ddbf6782e30e1e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7ddbf6782e30e1e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7ddbf6782e30e1e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7ddbf6782e30e1e7)]
    fn reference_7ddbf6782e30e1e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7ddbf6782e30e1e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb200d6c9a505d44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CB200D6C9A505D44, GROUP_NAME, "count_rust_src_cb200d6c9a505d44")]
    #[bench::empty(args = (0usize), setup = setup_rust_cb200d6c9a505d44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb200d6c9a505d44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb200d6c9a505d44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb200d6c9a505d44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb200d6c9a505d44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb200d6c9a505d44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb200d6c9a505d44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb200d6c9a505d44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb200d6c9a505d44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb200d6c9a505d44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb200d6c9a505d44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb200d6c9a505d44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb200d6c9a505d44)]
    fn rust_cb200d6c9a505d44(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb200d6c9a505d44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb200d6c9a505d44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB200D6C9A505D44,
        GROUP_NAME,
        "count_rust_src_cb200d6c9a505d44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb200d6c9a505d44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb200d6c9a505d44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb200d6c9a505d44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb200d6c9a505d44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb200d6c9a505d44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb200d6c9a505d44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb200d6c9a505d44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb200d6c9a505d44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb200d6c9a505d44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb200d6c9a505d44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb200d6c9a505d44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb200d6c9a505d44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb200d6c9a505d44)]
    fn reference_cb200d6c9a505d44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb200d6c9a505d44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85828469c4bcb2ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_85828469C4BCB2EE, GROUP_NAME, "count_rust_url_85828469c4bcb2ee")]
    #[bench::empty(args = (0usize), setup = setup_rust_85828469c4bcb2ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85828469c4bcb2ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85828469c4bcb2ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85828469c4bcb2ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85828469c4bcb2ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85828469c4bcb2ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85828469c4bcb2ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85828469c4bcb2ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85828469c4bcb2ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85828469c4bcb2ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85828469c4bcb2ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85828469c4bcb2ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85828469c4bcb2ee)]
    fn rust_85828469c4bcb2ee(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85828469c4bcb2ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85828469c4bcb2ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85828469C4BCB2EE,
        GROUP_NAME,
        "count_rust_url_85828469c4bcb2ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85828469c4bcb2ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85828469c4bcb2ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85828469c4bcb2ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85828469c4bcb2ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85828469c4bcb2ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85828469c4bcb2ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85828469c4bcb2ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85828469c4bcb2ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85828469c4bcb2ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85828469c4bcb2ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85828469c4bcb2ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85828469c4bcb2ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85828469c4bcb2ee)]
    fn reference_85828469c4bcb2ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85828469c4bcb2ee"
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
                criterion::BenchmarkId::new(RUST_51D19D043BADA1CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51d19d043bada1cf(regime);
                    bencher.iter(|| rust_51d19d043bada1cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51D19D043BADA1CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51d19d043bada1cf(regime);
                    bencher.iter(|| reference_51d19d043bada1cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6ED8614844555550.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ed8614844555550(regime);
                    bencher.iter(|| rust_6ed8614844555550(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6ED8614844555550.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ed8614844555550(regime);
                    bencher.iter(|| reference_6ed8614844555550(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9EA80A4D017D613.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9ea80a4d017d613(regime);
                    bencher.iter(|| rust_c9ea80a4d017d613(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9EA80A4D017D613.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9ea80a4d017d613(regime);
                    bencher.iter(|| reference_c9ea80a4d017d613(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF37456F05667DB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df37456f05667db4(regime);
                    bencher.iter(|| rust_df37456f05667db4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF37456F05667DB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df37456f05667db4(regime);
                    bencher.iter(|| reference_df37456f05667db4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAD832E00643DAE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fad832e00643dae5(regime);
                    bencher.iter(|| rust_fad832e00643dae5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAD832E00643DAE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fad832e00643dae5(regime);
                    bencher.iter(|| reference_fad832e00643dae5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3324B0C4597D5C7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3324b0c4597d5c7a(regime);
                    bencher.iter(|| rust_3324b0c4597d5c7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3324B0C4597D5C7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3324b0c4597d5c7a(regime);
                    bencher.iter(|| reference_3324b0c4597d5c7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CF38FA8AECF581E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4cf38fa8aecf581e(regime);
                    bencher.iter(|| rust_4cf38fa8aecf581e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CF38FA8AECF581E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4cf38fa8aecf581e(regime);
                    bencher.iter(|| reference_4cf38fa8aecf581e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3B728E29AD45D9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3b728e29ad45d9e(regime);
                    bencher.iter(|| rust_b3b728e29ad45d9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3B728E29AD45D9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3b728e29ad45d9e(regime);
                    bencher.iter(|| reference_b3b728e29ad45d9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4B43FC485A30121.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4b43fc485a30121(regime);
                    bencher.iter(|| rust_b4b43fc485a30121(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4B43FC485A30121.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4b43fc485a30121(regime);
                    bencher.iter(|| reference_b4b43fc485a30121(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4BABF676BBF6057.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4babf676bbf6057(regime);
                    bencher.iter(|| rust_c4babf676bbf6057(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4BABF676BBF6057.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4babf676bbf6057(regime);
                    bencher.iter(|| reference_c4babf676bbf6057(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0818A4A3EF2A649.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0818a4a3ef2a649(regime);
                    bencher.iter(|| rust_e0818a4a3ef2a649(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0818A4A3EF2A649.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0818a4a3ef2a649(regime);
                    bencher.iter(|| reference_e0818a4a3ef2a649(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5237B613E6DFC5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5237b613e6dfc5a(regime);
                    bencher.iter(|| rust_f5237b613e6dfc5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5237B613E6DFC5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5237b613e6dfc5a(regime);
                    bencher.iter(|| reference_f5237b613e6dfc5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26EFD6D47E9311F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26efd6d47e9311f7(regime);
                    bencher.iter(|| rust_26efd6d47e9311f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26EFD6D47E9311F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26efd6d47e9311f7(regime);
                    bencher.iter(|| reference_26efd6d47e9311f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3AAAC2168609519.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3aaac2168609519(regime);
                    bencher.iter(|| rust_e3aaac2168609519(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3AAAC2168609519.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3aaac2168609519(regime);
                    bencher.iter(|| reference_e3aaac2168609519(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E6CF4D6DBE93552.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e6cf4d6dbe93552(regime);
                    bencher.iter(|| rust_8e6cf4d6dbe93552(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E6CF4D6DBE93552.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e6cf4d6dbe93552(regime);
                    bencher.iter(|| reference_8e6cf4d6dbe93552(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E35BDFF2655770A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e35bdff2655770a(regime);
                    bencher.iter(|| rust_3e35bdff2655770a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E35BDFF2655770A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e35bdff2655770a(regime);
                    bencher.iter(|| reference_3e35bdff2655770a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50CFE8FDA53B21BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50cfe8fda53b21bf(regime);
                    bencher.iter(|| rust_50cfe8fda53b21bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50CFE8FDA53B21BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50cfe8fda53b21bf(regime);
                    bencher.iter(|| reference_50cfe8fda53b21bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_534E3A067B796460.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_534e3a067b796460(regime);
                    bencher.iter(|| rust_534e3a067b796460(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_534E3A067B796460.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_534e3a067b796460(regime);
                    bencher.iter(|| reference_534e3a067b796460(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78CCF3505225E7CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78ccf3505225e7cc(regime);
                    bencher.iter(|| rust_78ccf3505225e7cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78CCF3505225E7CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78ccf3505225e7cc(regime);
                    bencher.iter(|| reference_78ccf3505225e7cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C3F3C030670EA2CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c3f3c030670ea2cb(regime);
                    bencher.iter(|| rust_c3f3c030670ea2cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C3F3C030670EA2CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c3f3c030670ea2cb(regime);
                    bencher.iter(|| reference_c3f3c030670ea2cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D97A2CF739E080E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d97a2cf739e080e1(regime);
                    bencher.iter(|| rust_d97a2cf739e080e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D97A2CF739E080E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d97a2cf739e080e1(regime);
                    bencher.iter(|| reference_d97a2cf739e080e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E460FAEB7D38BE36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e460faeb7d38be36(regime);
                    bencher.iter(|| rust_e460faeb7d38be36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E460FAEB7D38BE36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e460faeb7d38be36(regime);
                    bencher.iter(|| reference_e460faeb7d38be36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65027A4C5C2FD545.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65027a4c5c2fd545(regime);
                    bencher.iter(|| rust_65027a4c5c2fd545(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65027A4C5C2FD545.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65027a4c5c2fd545(regime);
                    bencher.iter(|| reference_65027a4c5c2fd545(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A916C0188A3DC41A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a916c0188a3dc41a(regime);
                    bencher.iter(|| native_a916c0188a3dc41a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A916C0188A3DC41A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a916c0188a3dc41a(regime);
                    bencher.iter(|| rust_a916c0188a3dc41a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A916C0188A3DC41A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a916c0188a3dc41a(regime);
                    bencher.iter(|| reference_a916c0188a3dc41a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DA074CB6F0787F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2da074cb6f0787f2(regime);
                    bencher.iter(|| native_2da074cb6f0787f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DA074CB6F0787F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2da074cb6f0787f2(regime);
                    bencher.iter(|| rust_2da074cb6f0787f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DA074CB6F0787F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2da074cb6f0787f2(regime);
                    bencher.iter(|| reference_2da074cb6f0787f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16A1186FDD3EE2C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16a1186fdd3ee2c0(regime);
                    bencher.iter(|| rust_16a1186fdd3ee2c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16A1186FDD3EE2C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16a1186fdd3ee2c0(regime);
                    bencher.iter(|| reference_16a1186fdd3ee2c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_191D3B2B51C2E5B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_191d3b2b51c2e5b5(regime);
                    bencher.iter(|| rust_191d3b2b51c2e5b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_191D3B2B51C2E5B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_191d3b2b51c2e5b5(regime);
                    bencher.iter(|| reference_191d3b2b51c2e5b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC3B271D5F07C320.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac3b271d5f07c320(regime);
                    bencher.iter(|| rust_ac3b271d5f07c320(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC3B271D5F07C320.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac3b271d5f07c320(regime);
                    bencher.iter(|| reference_ac3b271d5f07c320(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96AD6C51D64D14D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96ad6c51d64d14d5(regime);
                    bencher.iter(|| native_96ad6c51d64d14d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96AD6C51D64D14D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96ad6c51d64d14d5(regime);
                    bencher.iter(|| rust_96ad6c51d64d14d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96AD6C51D64D14D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96ad6c51d64d14d5(regime);
                    bencher.iter(|| reference_96ad6c51d64d14d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DDBF6782E30E1E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7ddbf6782e30e1e7(regime);
                    bencher.iter(|| rust_7ddbf6782e30e1e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DDBF6782E30E1E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7ddbf6782e30e1e7(regime);
                    bencher.iter(|| reference_7ddbf6782e30e1e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB200D6C9A505D44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb200d6c9a505d44(regime);
                    bencher.iter(|| rust_cb200d6c9a505d44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB200D6C9A505D44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb200d6c9a505d44(regime);
                    bencher.iter(|| reference_cb200d6c9a505d44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85828469C4BCB2EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85828469c4bcb2ee(regime);
                    bencher.iter(|| rust_85828469c4bcb2ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85828469C4BCB2EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85828469c4bcb2ee(regime);
                    bencher.iter(|| reference_85828469c4bcb2ee(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_51D19D043BADA1CF , REFERENCE_51D19D043BADA1CF , RUST_6ED8614844555550 , REFERENCE_6ED8614844555550 , RUST_C9EA80A4D017D613 , REFERENCE_C9EA80A4D017D613 , RUST_DF37456F05667DB4 , REFERENCE_DF37456F05667DB4 , RUST_FAD832E00643DAE5 , REFERENCE_FAD832E00643DAE5 , RUST_3324B0C4597D5C7A , REFERENCE_3324B0C4597D5C7A , RUST_4CF38FA8AECF581E , REFERENCE_4CF38FA8AECF581E , RUST_B3B728E29AD45D9E , REFERENCE_B3B728E29AD45D9E , RUST_B4B43FC485A30121 , REFERENCE_B4B43FC485A30121 , RUST_C4BABF676BBF6057 , REFERENCE_C4BABF676BBF6057 , RUST_E0818A4A3EF2A649 , REFERENCE_E0818A4A3EF2A649 , RUST_F5237B613E6DFC5A , REFERENCE_F5237B613E6DFC5A , RUST_26EFD6D47E9311F7 , REFERENCE_26EFD6D47E9311F7 , RUST_E3AAAC2168609519 , REFERENCE_E3AAAC2168609519 , RUST_8E6CF4D6DBE93552 , REFERENCE_8E6CF4D6DBE93552 , RUST_3E35BDFF2655770A , REFERENCE_3E35BDFF2655770A , RUST_50CFE8FDA53B21BF , REFERENCE_50CFE8FDA53B21BF , RUST_534E3A067B796460 , REFERENCE_534E3A067B796460 , RUST_78CCF3505225E7CC , REFERENCE_78CCF3505225E7CC , RUST_C3F3C030670EA2CB , REFERENCE_C3F3C030670EA2CB , RUST_D97A2CF739E080E1 , REFERENCE_D97A2CF739E080E1 , RUST_E460FAEB7D38BE36 , REFERENCE_E460FAEB7D38BE36 , RUST_65027A4C5C2FD545 , REFERENCE_65027A4C5C2FD545 , NATIVE_A916C0188A3DC41A , RUST_A916C0188A3DC41A , REFERENCE_A916C0188A3DC41A , NATIVE_2DA074CB6F0787F2 , RUST_2DA074CB6F0787F2 , REFERENCE_2DA074CB6F0787F2 , RUST_16A1186FDD3EE2C0 , REFERENCE_16A1186FDD3EE2C0 , RUST_191D3B2B51C2E5B5 , REFERENCE_191D3B2B51C2E5B5 , RUST_AC3B271D5F07C320 , REFERENCE_AC3B271D5F07C320 , NATIVE_96AD6C51D64D14D5 , RUST_96AD6C51D64D14D5 , REFERENCE_96AD6C51D64D14D5 , RUST_7DDBF6782E30E1E7 , REFERENCE_7DDBF6782E30E1E7 , RUST_CB200D6C9A505D44 , REFERENCE_CB200D6C9A505D44 , RUST_85828469C4BCB2EE , REFERENCE_85828469C4BCB2EE] , } , } ,);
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
